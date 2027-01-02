// SPDX-License-Identifier: GPL-3.0-or-later
// Original work Copyright (C) larpcity/larp contributors (GNU GPL v3.0).
// Modifications Copyright (C) 2026 Moriz Brasco (AMER — https://github.com/MorizBrasco/amer).
// mvfg.hlsl - larp's own frame generation from the title's motion vectors and depth (crate::mvfg). Ported from the
// PS5 frame generator of the same title (ps5-mvfg fork, native/m3b3/mvfg.comp); the rules and their numbers were tuned
// there against real frames. One source, compiled once per pass with PASS defined.
//
// Convention: motion vectors in render pixels after the title's scale, pointing from frame B (the newer, t = 1) to
// frame A (the older, t = 0): A(p + m(p)) = B(p). Depth is kept as rz, 1 at the near plane and 0 at the far one
// (the title's own depth where it is inverted, else 1 - depth), so "farther" is "smaller" in every comparison.
//
// passes: 1 prep (B's motion dilated by nearest depth), 0 clear (keys and level 0, before each generated frame),
// 2 scatter keys (B's texels to time t, 2x2 footprint, the nearest wins), 3 scatter motion (the winners),
// 4 pyramid down (farthest valid child), 5 pyramid up (holes take the parent), 6 resolve at the picture's size;
// 7 the title's interface put back over a frame generated from pictures without it (crate::mvfg::interface).

cbuffer Constants : register(b0)
{
    uint2 rsz;      // the size of B's motion and depth in use (render pixels)
    uint2 rszA;     // A's
    uint2 osz;      // the picture's size
    float2 vscale;  // B's motion vectors to render pixels
    float2 vscaleA; // A's
    float t;        // this generated frame's time, 0 (A) to 1 (B)
    uint level;     // passes 4 and 5: the finer level of the two
    uint flags;
    float nearp;    // the near and far plane distances
    float farp;
    uint pad0;
};

// flags
#define F_DEPTH_INVERTED 1u
#define F_HDR 2u       // the picture is linear scRGB (half float), not display-encoded
#define F_SHOW_B 4u    // no history (first frame, reset): the generated frame is B
#define F_NOGAP 8u
#define F_NOEDGE 16u
#define F_NOSHADE 32u
#define F_NOCORE 64u
#define F_NOBOTH 128u
#define F_MVFLIP 256u  // the title's vectors point the other way
#define F_NOPIN 512u
#define F_NONONE 1024u
#define F_NOGHOST 2048u
#define F_NOFRINGE 0x80000000u

Texture2D<float4> frameA : register(t0);
Texture2D<float4> frameB : register(t1);
Texture2D<float4> depthB : register(t2);
Texture2D<float4> mvB : register(t3);
Texture2D<float4> depthA : register(t4);
Texture2D<float4> mvA : register(t5);
RWTexture2D<float4> dil : register(u0);
RWBuffer<uint> keys : register(u1);
RWTexture2D<float4> lvl[7] : register(u2);
RWTexture2D<float4> outImg : register(u9);
SamplerState linearClamp : register(s0);

float rz_of(float d) { return (flags & F_DEPTH_INVERTED) != 0u ? d : 1.0 - d; }
float meters(float rz)
{
    const float n = min(nearp, farp), f = max(nearp, farp);
    const float far_inf = n / max(rz, 1e-9);
    const float finite = n * f / (n + max(rz, 0.0) * (f - n));
    return rz <= 0.0 ? 1e5 : ((f > 1e6 || f <= n) ? far_inf : finite);
}
float2 mv_of(Texture2D<float4> tex, int2 q, float2 s)
{
    const float2 m = tex.Load(int3(q, 0)).xy * s;
    return (flags & F_MVFLIP) != 0u ? -m : m;
}
float rzB(int2 q) { return rz_of(depthB.Load(int3(clamp(q, int2(0, 0), int2(rsz) - 1), 0)).x); }
float rzA(int2 q) { return rz_of(depthA.Load(int3(clamp(q, int2(0, 0), int2(rszA) - 1), 0)).x); }
float2 mB(int2 q) { return mv_of(mvB, clamp(q, int2(0, 0), int2(rsz) - 1), vscale); }
// #1423: express A's motion in B's active render-pixel coordinates so comparisons
// against B's motion remain valid across dynamic resolution changes.
float2 mA(int2 q) { return mv_of(mvA, clamp(q, int2(0, 0), int2(rszA) - 1), vscaleA) * (float2(rsz) / float2(rszA)); }
// #1423/#3611: active mip dimensions for dynamic-resolution pyramid passes.
uint2 mip_size(uint2 base, uint l) { return max(uint2(1u, 1u), (base + ((1u << l) - 1u)) >> l); }

#if PASS == 1 // ---------------- prep: dilate B's motion by nearest depth ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    float bd = -1.0;
    float2 bm = float2(0.0, 0.0);
    for (int dy = -1; dy <= 1; ++dy)
        for (int dx = -1; dx <= 1; ++dx)
        {
            const int2 q = o + int2(dx, dy);
            const float d = rzB(q);
            if (d > bd)
            {
                bd = d;
                bm = mB(q);
            }
        }
    // An object's edge texels carry a mix of its motion and the background's; they scattered half-way into the gap
    // beside it as a streak in the object's color. Where something clearly farther is within 2 texels, take, of the
    // texels about as near as the nearest, the one whose motion differs most from that farther thing's.
    if (bd > 0.0 && (flags & F_NOEDGE) == 0u)
    {
        const int2 DIRS[8] = { int2(1, 0), int2(1, 1), int2(0, 1), int2(-1, 1), int2(-1, 0), int2(-1, -1), int2(0, -1), int2(1, -1) };
        float2 ms[17];
        float ds[17];
        float fd = 1e30;
        float2 fm = float2(0.0, 0.0);
        for (int i = 0; i < 17; ++i)
        {
            const int2 q = o + (i == 0 ? int2(0, 0) : DIRS[(i - 1) & 7] * (1 + ((i - 1) >> 3)));
            ms[i] = mB(q);
            ds[i] = rzB(q);
            if (i > 0 && max(ds[i], 0.0) < fd)
            {
                fd = max(ds[i], 0.0);
                fm = ms[i];
            }
        }
        const float zn = meters(bd), zf = meters(fd);
        if (zf > zn * 1.2 + 0.1)
        {
            float best = -1.0;
            for (int j = 0; j < 17; ++j)
                if (ds[j] > bd * 0.9)
                {
                    const float e = length(ms[j] - fm);
                    if (e > best)
                    {
                        best = e;
                        bm = ms[j];
                    }
                }
        }
    }
    dil[o] = float4(bm, max(bd, 0.0), 1.0);
}
#elif PASS == 0 // ---------------- clear: keys and level 0 ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    keys[uint(o.y) * rsz.x + uint(o.x)] = 0u;
    lvl[0][o] = float4(0.0, 0.0, 0.0, 0.0);
}
#elif PASS == 2 || PASS == 3 // ---------------- scatter: B's texels to their place at time t ----------------
void splat(float2 pos, uint key, float4 v)
{
    const int2 f = int2(floor(pos));
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = f + int2(j & 1, j >> 1);
        if (q.x < 0 || q.y < 0 || q.x >= int(rsz.x) || q.y >= int(rsz.y))
            continue;
        const uint i = uint(q.y) * rsz.x + uint(q.x);
#if PASS == 2
        uint was;
        InterlockedMax(keys[i], key, was);
#else
        if (keys[i] == key)
            lvl[0][q] = v;
#endif
    }
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    const float4 v = dil[o];
    if (v.w < 0.5)
        return;
    // The nearest texel wins a place, but depth is B's, and the road just behind a car has come nearer since the time
    // being generated: depths within 20 % tie (log steps), and of those the slower texel wins - what stands still on
    // screen is what was in front. A deterministic 16-bit spatial tie-breaker in the low bits removes PASS 3 write
    // races (anti-shimmer) with zero extra VRAM.
    const uint tie = ((uint(o.y) & 0xFFu) << 8) | (uint(o.x) & 0xFFu);
    uint key = (1u << 16) | tie; // the sky (depth 0) still counts (> 0, strictly below non-sky)
    if (v.z > 0.0)
    {
        const uint q = uint(clamp(int(floor((log2(v.z) + 40.0) * 3.8018)), 0, 254)) + 1u; // 1 / log2(1.2), 1..255
        const uint slow = uint(255 - min(int(length(v.xy)), 255));
        key = (q << 24) | (slow << 16) | tie;
    }
    splat(float2(o) + (1.0 - t) * v.xy, key, float4(v.xy, v.z, 1.0));
}
#elif PASS == 4 // ---------------- pyramid down: each cell = its farthest valid child ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const uint2 ssz = mip_size(rsz, level);
    const uint2 dsz = mip_size(rsz, level + 1u);
    const int2 o = int2(id.xy);
    if (o.x >= int(dsz.x) || o.y >= int(dsz.y))
        return;
    float4 best = float4(0.0, 0.0, 0.0, 0.0);
    float bd = 1e30;
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = o * 2 + int2(j & 1, j >> 1);
        if (q.x >= int(ssz.x) || q.y >= int(ssz.y))
            continue;
        const float4 v = lvl[level][q];
        if (v.w > 0.5 && v.z < bd)
        {
            bd = v.z;
            best = v;
        }
    }
    lvl[level + 1][o] = best;
}
#elif PASS == 5 // ---------------- pyramid up: a hole takes its parent ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const uint2 fsz = mip_size(rsz, level);
    const uint2 psz = mip_size(rsz, level + 1u);
    const int2 o = int2(id.xy);
    if (o.x >= int(fsz.x) || o.y >= int(fsz.y))
        return;
    if (lvl[level][o].w > 0.5)
        return;
    const float4 p = lvl[level + 1][min(o / 2, int2(psz) - 1)];
    if (p.w > 0.5)
        lvl[level][o] = float4(p.xyz, 1.0);
}
#elif PASS == 6 // ---------------- resolve: the generated frame at time t ----------------
// Colors are worked on in "8-bit units", 0..255 of a display encoding (as stored for the title's 8-bit pictures, PQ
// for a linear HDR one), so every threshold means what it meant on the PS5.
float3 pq_encode(float3 lin)
{
    const float3 y = pow(max(lin * (80.0 / 10000.0), 0.0), 0.1593017578);
    return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), 78.84375);
}
float3 pq_decode(float3 e)
{
    const float3 p = pow(max(e, 0.0), 1.0 / 78.84375);
    return pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), 1.0 / 0.1593017578) * (10000.0 / 80.0);
}
float4 enc(float4 c) { return (flags & F_HDR) != 0u ? float4(pq_encode(c.rgb) * 255.0, c.a) : c * 255.0; }
float luma(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }
float4 fetch(Texture2D<float4> s, int2 q) { return enc(s.Load(int3(clamp(q, int2(0, 0), int2(osz) - 1), 0))); }
float4 bilinear(Texture2D<float4> s, float2 q) { return enc(s.SampleLevel(linearClamp, q / float2(osz), 0.0)); }
float3 lp5(Texture2D<float4> s, float2 q)
{
    const int2 c = int2(q);
    float3 a = float3(0.0, 0.0, 0.0);
    for (int k = 0; k < 5; ++k)
    {
        const int2 off = k == 0 ? int2(0, 0) : int2((k & 1) != 0 ? 8 : -8, k > 2 ? 8 : -8);
        a += fetch(s, c + off).rgb;
    }
    return a / 5.0;
}
float3 lp9(Texture2D<float4> s, float2 q)
{
    float3 a = float3(0.0, 0.0, 0.0);
    for (int k = 0; k < 9; ++k)
        a += bilinear(s, clamp(q + float2(k % 3 - 1, k / 3 - 1) * 3.0, 0.5, float2(osz) - 0.5)).rgb;
    return a / 9.0;
}
float4 out_of(float3 c, float a)
{
    if ((flags & F_HDR) != 0u)
        return float4(pq_decode(c / 255.0), a);
    return float4(saturate(c / 255.0), a / 255.0);
}
// is a texel next to this one clearly nearer than zP? (a background sample taken right beside something nearer
// carries its color: soft edges)
bool near_edge(bool inA_, int2 q, float zP)
{
    for (int k = 0; k < 8; ++k)
    {
        const int2 n = q + (k == 0 ? int2(1, 0) : k == 1 ? int2(-1, 0) : k == 2 ? int2(0, 1) : k == 3 ? int2(0, -1) : k == 4 ? int2(2, 0) : k == 5 ? int2(-2, 0) : k == 6 ? int2(0, 2) : int2(0, -2));
        if (meters(inA_ ? rzA(n) : rzB(n)) < zP * 0.8 - 0.1)
            return true;
    }
    return false;
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 p = int2(id.xy);
    if (p.x >= int(osz.x) || p.y >= int(osz.y))
        return;
    if ((flags & F_SHOW_B) != 0u)
    {
        outImg[p] = frameB.Load(int3(p, 0));
        return;
    }
    const float2 sc = float2(osz) / float2(rsz);
    const float2 scA = float2(osz) / float2(rszA);
    const float2 pr0 = (float2(p) + 0.5) / sc;
    const int2 r = clamp(int2(pr0), int2(0, 0), int2(rsz) - 1);
    bool hole = keys[uint(r.y) * rsz.x + uint(r.x)] == 0u;
    float4 v = lvl[0][r];
    // A place no texel landed on although the same surface landed all around it (a surface that grows between the
    // frames leaves such pinholes): not a gap, it moves as its neighbors do. Taken from A alone they were specks in
    // everything A shows elsewhere, such as the shadow under a moving car.
    if (hole && (flags & F_NOPIN) == 0u)
    {
        float4 sum = float4(0.0, 0.0, 0.0, 0.0);
        float zn = 1e9, zf = 0.0;
        for (int dy = -1; dy <= 1; ++dy)
            for (int dx = -1; dx <= 1; ++dx)
            {
                const int2 q = r + int2(dx, dy);
                if (any(q < int2(0, 0)) || any(q >= int2(rsz)) || keys[uint(q.y) * rsz.x + uint(q.x)] == 0u)
                    continue;
                const float4 n = lvl[0][q];
                sum += float4(n.xyz, 1.0);
                zn = min(zn, meters(n.z));
                zf = max(zf, meters(n.z));
            }
        if (sum.w >= 4.0 && zf < zn * 1.25 + 0.3)
        {
            hole = false;
            v = float4(sum.xyz / sum.w, 1.0);
        }
    }
    // Depth-consistent 2x2 tap from lvl[0] eliminates 1.875 px blocky ghost halos
    // on upscaled render grids without smearing motion vectors across depth edges.
    if (!hole && v.w > 0.5)
    {
        const float2 fpos = pr0 - 0.5;
        const int2 r0 = int2(floor(fpos));
        const float2 fr = saturate(fpos - float2(r0));
        const float zRef = meters(v.z);
        const float zTol = max(0.15 * zRef, 0.2);
        float3 vSum = float3(0.0, 0.0, 0.0);
        float wSum = 0.0;
        for (int j = 0; j < 4; ++j)
        {
            const int2 q = clamp(r0 + int2(j & 1, j >> 1), int2(0, 0), int2(rsz) - 1);
            if (keys[uint(q.y) * rsz.x + uint(q.x)] == 0u)
                continue;
            const float4 vt = lvl[0][q];
            if (vt.w > 0.5 && abs(meters(vt.z) - zRef) <= zTol)
            {
                const float wx = (j & 1) != 0 ? fr.x : (1.0 - fr.x);
                const float wy = (j >> 1) != 0 ? fr.y : (1.0 - fr.y);
                const float w = wx * wy;
                vSum += vt.xyz * w;
                wSum += w;
            }
        }
        if (wSum > 1e-4)
            v = float4(vSum / wSum, 1.0);
    }
    // no motion found at any pyramid level (a band wider than the coarsest cell where the scene enters the frame while
    // turning): B's own motion here
    if (v.w < 0.5)
        v = float4(mB(r), rzB(r), 1.0);
    // A gap because B's part has left the frame, not because something covers it (at speed: a line and a box along the
    // bottom and right): B's own motion continued past the frame edge, followed back to the last place inside the frame.
    bool offB = false;
    if (hole && (flags & F_NOCORE) == 0u)
    {
        float2 M = v.xy;
        const float2 pr = (float2(p) + 0.5) / sc, rlim = float2(rsz);
        for (int it = 0; it < 4 && !offB; ++it)
        {
            const float2 d = (1.0 - t) * M;
            float2 q = pr - d;
            const bool out_ = !(all(q >= float2(0.0, 0.0)) && all(q < rlim));
            if (out_)
            {
                float s = 1.0;
                if (q.x < 0.5)
                    s = min(s, (pr.x - 0.5) / max(d.x, 1e-3));
                if (q.x > rlim.x - 0.5)
                    s = min(s, (pr.x - (rlim.x - 0.5)) / min(d.x, -1e-3));
                if (q.y < 0.5)
                    s = min(s, (pr.y - 0.5) / max(d.y, 1e-3));
                if (q.y > rlim.y - 0.5)
                    s = min(s, (pr.y - (rlim.y - 0.5)) / min(d.y, -1e-3));
                q = pr - max(s, 0.0) * d;
            }
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rsz) - 1);
            const float2 n = mB(iq);
            if (out_ && length(n - M) < 0.25 * length(M) + 2.0)
            {
                offB = true;
                v.xyz = float3(n, rzB(iq));
            }
            M = n;
        }
    }
    // A gap (nothing of B lands here: it was hidden in B, so it is background). The pyramid's fill often hands it the
    // motion of the object that left, a block-shaped ghost beside the character on camera turns. Candidates: that fill,
    // then A's own motion followed to this place; a candidate is valid when A, where it lands, moves the way it
    // assumes; of the valid ones the farthest wins.
    if (hole && !offB && (flags & F_NOGAP) == 0u)
    {
        float2 cm = v.xy;
        float3 best = v.xyz, near_ = v.xyz;
        float best_z = -1.0, near_r = 1e30;
        for (int it = 0; it < 5; ++it)
        {
            const float2 q = ((float2(p) + 0.5) / sc + t * cm) * (sc / scA);
            const bool in_ = all(q >= float2(0.0, 0.0)) && all(q < float2(rszA));
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rszA) - 1);
            const float2 am = mA(iq);
            const float ad = rzA(iq);
            const float rr = length(am - cm);
            if (in_ && rr < near_r)
            {
                near_r = rr;
                near_ = float3(cm, ad);
            }
            if (in_ && rr < max(2.0, 0.25 * length(cm)) && meters(ad) > best_z)
            {
                best_z = meters(ad);
                best = float3(cm, ad);
            }
            cm = am;
        }
        v.xyz = best_z >= 0.0 ? best : near_;
    }
    const float2 m = v.xy * sc;
    const float2 c = float2(p) + 0.5;
    const float2 qA = c + t * m;
    const float2 qB = c - (1.0 - t) * m;
    const float4 cA = bilinear(frameA, qA);
    const float4 cB = bilinear(frameB, qB);
    const float2 lim = float2(osz);
    const bool inA = all(qA >= float2(0.0, 0.0)) && all(qA < lim);
    const bool inB = all(qB >= float2(0.0, 0.0)) && all(qB < lim);
    bool visA = inA;
    float softA = 1.0; // A's share, lowered step by step as A's own motion disagrees (a hard switch showed as outlines)
    float2 mA_land = float2(1e4, 1e4); // A's own motion where the A sample lands (unknown: huge)
    float zA = 0.0;
    const bool visB0 = !hole && inB;
    if (visA)
    {
        // is the point hidden in A by something nearer, or did A show something much farther there?
        const int2 ra = clamp(int2(qA / scA), int2(0, 0), int2(rszA) - 1);
        mA_land = mA(ra);
        zA = meters(rzA(ra));
        const float zP = meters(v.z);
        // the far limit grows with the motion: a road rushing at the camera is 2-3 m farther in A than in B
        const float far_k = (flags & F_NOCORE) == 0u ? length(m) / 150.0 : 0.0;
        // Nearer in A is something in front of it, unless it moves just the same there: the same surface seen by a camera
        // that backs away or turns, whose depths change by more than a few percent between two frames.
        const bool same = length(mA_land - v.xy) < max(1.5, 0.12 * length(v.xy)) && length(v.xy) > 2.0;
        visA = zA > zP * (same ? 0.7 : 0.97) - 0.05 && zA < zP * (1.3 + far_k) + 1.0;
        // a car's bumper and the road under it are almost equally far: compare A's own motion there too
        if (visA && visB0)
        {
            const float lim_m = max(2.0, 0.25 * length(v.xy));
            softA = 1.0 - saturate((length(mA_land - v.xy) - lim_m) / (0.5 * lim_m));
        }
    }
    const float dA0 = rzA(int2(float2(p) / scA));
    bool visB = visB0;
    // the character's outline as a hairline in the sky on both sides on camera turns: one sample lands right beside
    // the character in its frame and carries the soft edge; the other frame has a clean sample: use that one alone
    if (visA && visB && (flags & F_NOFRINGE) == 0u)
    {
        const float zE = meters(v.z);
        const bool eA = near_edge(true, int2(qA / scA), zE);
        const bool eB = near_edge(false, int2(qB / sc), zE);
        if (eA && !eB)
            visA = false;
        else if (eB && !eA)
            visB = false;
    }
    // Photometric moving-shadow rejection: when both samples land on the same flat
    // surface (road/sand) yet frame A's luma deviates strongly outside frame B's
    // local 3x3 neighborhood span, a moving shadow has slid across static ground;
    // smoothly attenuate A toward B instead of 50/50 double-shadow ghosting.
    if (visA && visB && softA > 0.0 && (flags & F_NOSHADE) == 0u)
    {
        const int2 rb = clamp(int2(qB / sc), int2(0, 0), int2(rsz) - 1);
        const float zB = meters(rzB(rb));
        if (abs(zA - zB) <= max(0.05 * min(zA, zB), 0.15))
        {
            const int2 qb_i = int2(qB);
            float lmin = luma(cB.rgb);
            float lmax = lmin;
            for (int dy = -1; dy <= 1; ++dy)
                for (int dx = -1; dx <= 1; ++dx)
                {
                    const float lb = luma(fetch(frameB, qb_i + int2(dx, dy)).rgb);
                    lmin = min(lmin, lb);
                    lmax = max(lmax, lb);
                }
            const float lA = luma(cA.rgb);
            const float out_dist = max(lmin - lA, lA - lmax);
            const float thresh = max(10.0, 0.28 * (lmax - lmin));
            const float reject = saturate((out_dist - thresh) / 14.0);
            softA *= (1.0 - reject);
        }
    }
    // near the edge of the frame a sample fades out, so the line where one frame stops having the scene does not show
    const float few = (flags & F_NOCORE) == 0u ? 200.0 : 48.0;
    const float fA = saturate(min(min(qA.x, lim.x - qA.x), min(qA.y, lim.y - qA.y)) / few);
    const float fB = saturate(min(min(qB.x, lim.x - qB.x), min(qB.y, lim.y - qB.y)) / few);
    const float shA = visA ? (1.0 - t) * softA * max(fA, 0.02) : 0.0;
    const float shB = visB ? t * max(fB, 0.02) : 0.0;
    // neither usable: if only one of the two samples is inside the frame, take that one
    const float wNone = inA != inB ? (inA ? 1.0 : 0.0) : 1.0 - t;
    const float wA = (shA + shB) > 0.0 ? shA / (shA + shB) : wNone;
    float4 o = cA * wA + cB * (1.0 - wA);
    // High-disagreement anti-ghosting snap: prevents 50/50 double-image ghosting
    // across 2x-6x generated frames (cars, signs, poles, people) when warped A
    // and B disagree sharply along moving edges or thin silhouettes.
    if (visA && visB && (flags & F_NOGHOST) == 0u && length(m) > 1.5)
    {
        const float3 dwv_g = abs(cA.rgb - cB.rgb);
        const float dw_g = max(dwv_g.r, max(dwv_g.g, dwv_g.b));
        const float ghost_k = saturate((dw_g - 28.0) / 24.0);
        if (ghost_k > 0.0)
        {
            const float4 snap = (t < 0.5 && softA >= 0.5) ? cA : cB;
            o = lerp(o, snap, ghost_k);
        }
    }
    const float4 a0 = fetch(frameA, p), b0 = fetch(frameB, p);
    const float3 dd = abs(a0.rgb - b0.rgb);
    const float du = max(dd.r, max(dd.g, dd.b));
    // Shading that stays in place on screen while the ground under it moves (the shadow of the car the camera follows, a
    // reflection in its windows): the title's motion is the ground's, so the warp carries lit road into the shadow. Where
    // the same place is about equally bright in both real frames, and the warped picture is not, the brightness is taken
    // from the place itself and the texture stays the ground's. Decided on averages: a choice made per pixel was noise.
    const float zV = meters(v.z);
    const float zA0 = meters(dA0), zB0 = meters(rzB(r));
    // (not where the place shows something else than the surface the picture is made for: a tree passing in front)
    const bool ground = max(abs(zA0 - zV), abs(zB0 - zV)) < 0.3 * zV + 0.3;
    if ((flags & F_NOSHADE) == 0u && length(m) > 2.0 && ground && (visA || visB))
    {
        const float3 A0 = lp9(frameA, c), B0 = lp9(frameB, c);
        const float3 still = A0 * (1.0 - t) + B0 * t;
        const float3 wa9 = lp9(frameA, qA), wb9 = lp9(frameB, qB);
        const float3 warped = wa9 * wA + wb9 * (1.0 - wA);
        // (nor where both frames show the same after the warp: then the motion is right, whatever the place shows)
        const float3 dab = abs(wa9 - wb9);
        const float agree = visA && visB ? 1.0 - saturate((max(dab.r, max(dab.g, dab.b)) - 6.0) / 8.0) : 0.0;
        const float3 d0 = abs(A0 - B0), dw = abs(still - warped);
        const float e0 = max(d0.r, max(d0.g, d0.b)), ew = max(dw.r, max(dw.g, dw.b));
        const float k = saturate((ew - 8.0) / 8.0) * saturate(2.0 - 4.0 * max(e0 - 3.0, 0.0) / max(ew, 1.0)) * (1.0 - agree);
        if (k > 0.0)
        {
            // brighter or darker by its own measure; much brighter than what was sampled would only bring out noise there,
            // so the place's own picture takes over
            const float by = (luma(still) + 4.0) / (luma(warped) + 4.0);
            const float3 own = t < 0.5 ? a0.rgb : b0.rgb;
            o.rgb = lerp(o.rgb, lerp(min(o.rgb * by, 255.0), own, saturate((by - 1.3) / 0.5)), k);
        }
    }
    // Hidden in both frames, or past the edge of one and hidden in the other (road beside a car while the camera turns
    // with it): what was sampled is the thing in front, a second bumper or wheel beside the car. The same place in a
    // frame that shows no such thing there is the same road or wall, a little further on.
    if (!visA && !visB && (flags & F_NONONE) == 0u)
    {
        const float zP = meters(v.z);
        const float za = meters(dA0), zb = meters(rzB(r));
        const float wa = saturate((za / zP - 0.6) / 0.2) * (1.0 - t), wb = saturate((zb / zP - 0.6) / 0.2) * t;
        if (wa + wb > 0.0)
            o = du < 24.0 ? (a0 * wa + b0 * wb) / (wa + wb) : (wa >= wb ? a0 : b0);
    }
    // B's part is past the frame edge and A, where the sample lands, shows something that stands still on screen (the
    // car): neither frame has this place, so the same place in both
    if (offB && inA && length(mA_land) * sc.x < 24.0 && length(mA_land - v.xy) > 0.6 * length(v.xy))
        o = a0 * (1.0 - t) + b0 * t;
    // a thin near thing (a pole, a wire) passing between its places in A and B: both frames show the far background
    const float z0 = min(meters(dA0), meters(rzB(r)));
    const bool thin = visA && visB && z0 > 15.0 && meters(v.z) < z0 * 0.9;
    // Stationary foreground vehicle / player lock while driving: the car stays nearly
    // fixed on screen (|mA0|, |mB0| < 2.5 px) while the asphalt behind rushes past.
    // Prevent dilated/splatted road MVs or glass/edge depth bleed from creating double-image
    // ghosts around the car body, spoiler, mirrors, tires, and rear window.
    if (!thin && (flags & F_NOSHADE) == 0u)
    {
        const int2 rA0 = clamp(int2(float2(p) / scA), int2(0, 0), int2(rszA) - 1);
        const float2 mA0 = mA(rA0) * scA;
        const float2 mB0 = mB(r) * sc;
        const float4 still_col = a0 * (1.0 - t) + b0 * t;
        const float3 d_ws = abs(o.rgb - still_col.rgb);
        const float dw_still = max(d_ws.r, max(d_ws.g, d_ws.b));
        const float mv_len = length(m);
        if (z0 < 18.0 && length(mA0) < 2.5 && length(mB0) < 2.5 && (mv_len > 2.5 || dw_still > 8.0))
        {
            const float k_move = saturate(max((mv_len - 2.0) / 3.5, (dw_still - 6.0) / 12.0));
            const float k_same = 1.0 - saturate((du - 16.0) / 14.0);
            o = lerp(o, still_col, k_move * k_same);
        }
    }
    // text that is not in the title's interface plane (subtitles): the place and at least three of its four neighbors
    // 2 px away unchanged between A and B
    bool text_here = false;
    if (du < 2.5 && length(m) > 2.0 && !thin)
    {
        int ns = 0;
        for (int k = 0; k < 4; ++k)
        {
            const int2 n = p + (k == 0 ? int2(2, 0) : k == 1 ? int2(-2, 0) : k == 2 ? int2(0, 2) : int2(0, -2));
            const float3 dn = abs(fetch(frameA, n).rgb - fetch(frameB, n).rgb);
            ns += max(dn.r, max(dn.g, dn.b)) < 2.5 ? 1 : 0;
        }
        text_here = ns >= 3;
    }
    if (text_here)
        o = (a0 + b0) * 0.5;
    // overlays the vectors do not describe: both warped samples valid but clearly disagreeing while the same place
    // barely changed -> the same place
    else if (visA && visB && !thin)
    {
        const float3 dwv = abs(cA.rgb - cB.rgb);
        const float dw = max(dwv.r, max(dwv.g, dwv.b));
        if (du < 0.25 * dw && du < 24.0 && dw > 48.0)
            o = a0 * (1.0 - t) + b0 * t;
    }
    outImg[p] = out_of(o.rgb, b0.a);
}
#elif PASS == 7 // ---------------- interface: the title's interface over a generated frame ----------------
// (crate::mvfg::interface) frameA the title's picture, frameB the same without its interface (crate::hudless): the
// generated frame was made from pictures without it, so where the two differ the interface is put back from the
// picture, unmoved, in proportion to the difference (its edges and translucent parts partly).
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 p = int2(id.xy);
    if (p.x >= int(osz.x) || p.y >= int(osz.y))
        return;
    const float4 shown = frameA.Load(int3(p, 0));
    const float3 bare = frameB.Load(int3(p, 0)).rgb;
    const float3 d = abs(shown.rgb - bare);
    float w = max(d.r, max(d.g, d.b));
    if ((flags & F_HDR) != 0u)
        w /= max(1.0, max(max(shown.r, max(shown.g, shown.b)), max(bare.r, max(bare.g, bare.b))));
    w = saturate(w * 64.0);
    if (w > 0.0)
        outImg[p] = lerp(outImg[p], shown, w);
}
#endif
