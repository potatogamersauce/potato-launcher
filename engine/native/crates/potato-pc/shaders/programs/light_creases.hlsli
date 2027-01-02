#ifndef DARNER_LIGHT_CREASES_INCLUDED
#define DARNER_LIGHT_CREASES_INCLUDED

// For the program that gathers the indirect light over the frames (34fb51b8a0312e82), whose views these name as it does. AURA's own.
//
// Without rays nothing says that a sofa keeps the light of a room from the floor before it, or a body from the road it lies on: the light of the
// engine's probes comes everywhere alike, rooms look flat and hair in the shade is grey. The estimate that is put over the picture has a shade for
// creases (`raise` in estimate.hlsl), but with the rays of the probes answered it does not run. So the shade is taken here, of this frame's light before it goes into that of
// the frames before: taken of what was mixed, it would be taken again each frame.

/// How far what stands in the light may be off (metres), how much it takes, and the least that stays.
// (With a metre a person left his outline on the wall behind him, which the frames before kept for a while: a shadow that followed him.)
static const float CREASE_REACH = 0.4f;
static const float CREASE_TAKES = 3.0f;
static const float CREASE_LEAVES = 0.25f;
static const uint CREASE_LOOKS = 12u;

/// The share of the indirect light that comes to a point past what stands before it on the screen. Named as in `light_round`.
float light_open(int2 pix, int2 last, float3 N, float3 pos, float z, float3 ray, float3 right, float3 down, float2 toDepth)
{
    const float texels = min(CREASE_REACH / max(length(right) * z, 1e-6f), 96.0f);
    if (texels < 1.5f || z > 200.0f)
    {
        return 1.0f;
    }
    const float turn = 6.2831853f * frac(52.9829189f * frac(dot(float2(pix), float2(0.06711056f, 0.00583715f))));
    // (Out of the surface, towards the eye.)
    N = dot(N, pos) > 0.0f ? -N : N;
    float taken = 0.0f;
    [loop]
    for (uint i = 0u; i < CREASE_LOOKS; ++i)
    {
        float2 to;
        sincos((float)i * 2.399963f + turn, to.y, to.x);
        const int2 at = clamp(pix + int2(round(to * (sqrt(((float)i + 0.5f) / (float)CREASE_LOOKS) * texels))), int2(0, 0), last);
        const float depth = depthTex.Load(int3(at, 0)).x;
        // (The sky keeps nothing.)
        const float away = toDepth.x / ((toDepth.y + 1.0f) - depth);
        const float2 off = float2(at - pix);
        const float3 there = away * (ray + off.x * right + off.y * down) - pos;
        const float far = dot(there, there);
        // (What lies less than some eight degrees over the surface is the surface: its normal is that of its bumps.)
        const float over = dot(there, N) / sqrt(far + 1e-6f) - 0.15f - 0.002f * z / sqrt(far + 1e-6f);
        taken += depth == 0.0f ? 0.0f : max(over, 0.0f) * saturate(1.0f - far / (CREASE_REACH * CREASE_REACH));
    }
    return max(1.0f - CREASE_TAKES * taken / (float)CREASE_LOOKS, CREASE_LEAVES);
}

/// How far the light of the frames before may be off this frame's round the point: a share of it, and so many times what its mean may be off by chance.
static const float FOLLOWS_SHARE = 0.15f;
static const float FOLLOWS_CHANCE = 1.5f;

/// The light of the frames before (`was`, pressed), brought near this frame's on the same surface (nine points of its plane; `open`: what creases leave).
///
/// Without rays the light of a room comes from what the screen shows, and changes when the view turns. What a person hid a moment ago has this frame's light
/// at once, and the wall beside it kept that of up to 32 frames before: at 17 frames a second his outline stood there for two seconds and went with the view.
float3 light_follows(int2 pix, int2 last, uint kind, float3 N, float3 pos, float z, float3 ray, float3 right, float3 down, float2 toDepth, float3 own,
    float exposure, float open, float3 was)
{
    float4 sum = float4(own, 1.0f);
    float3 squares = own * own;
    [loop]
    for (int i = 0; i < 9; ++i)
    {
        const int2 off = 4 * (int2(i % 3, i / 3) - 1);
        const int2 at = pix + off;
        if (all(off == 0) || any(at < 0) || any(at > last))
        {
            continue;
        }
        const float depth = depthTex.Load(int3(at, 0)).x;
        const uint flags = gbufMatTex.Load(int3(at, 0)).y;
        const uint low = flags & 7u;
        const uint its = (low & 3u) == 1u ? 1u : low == 2u ? 2u : (low == 3u || (flags & 64u) != 0u) ? 3u : 0u;
        if (depth == 0.0f || its != kind)
        {
            continue;
        }
        const float3 there = (toDepth.x / ((toDepth.y + 1.0f) - depth)) * (ray + (float)off.x * right + (float)off.y * down);
        const uint3 n8 = uint3(255.0f * gbufNormTex.Load(int3(at, 0)).xyz);
        const uint n24 = n8.x | (n8.y << 8u) | (n8.z << 16u);
        const float alike = dot(N, decode_oct(mad(0.000488400517f, float2(n24 & 4095u, (n24 >> 12u) & 4095u), -1.0f)));
        // (As `light_round` has it.)
        const float w = (1.0f - saturate(50.0f / max(z, 1e-5f) * abs(dot(N, there - pos)))) * saturate(4.0f * alike - 2.0f);
        if (w > 0.0f)
        {
            const float3 light = light_pressed(max(curDiffTex.Load(int3(at, 0)).xyz * exposure, 0.0f));
            sum += w * float4(light, 1.0f);
            squares += w * light * light;
        }
    }
    // (Of fewer the mean says little: a thing of a few pixels keeps what it has.)
    if (sum.w < 5.0f)
    {
        return was;
    }
    float3 mean = sum.xyz / sum.w;
    const float3 chance = sqrt(max(squares / sum.w - mean * mean, 0.0f) / sum.w);
    const float3 room = FOLLOWS_CHANCE * chance + FOLLOWS_SHARE * mean + 1e-4f;
    return clamp(was, light_pressed(light_released(max(mean - room, 0.0f)) * open), light_pressed(light_released(mean + room) * open));
}

#endif
