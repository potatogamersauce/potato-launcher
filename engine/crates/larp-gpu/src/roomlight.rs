//! Light in rooms on a card without ray tracing (`LARP_RT_OFF`; never with rays).
//!
//! Without rays every probe the title sends out misses and answers with the open sky, indoors too: the air,
//! the glass, the smoke and the glossy floors of a room are lit as if it had no roof, a white haze. From the
//! picture the title has already lit, this gathers what light a place on the screen can receive from what is
//! seen around it, and
//! - bounds the light in the air (`CS_AccumulateLocalLightInscatteringVolume`), in glass and smoke
//!   (`CS_SpatialFilterAlpha`) and in missed reflections (`CS_RayMiss_de6b91a6`) to a multiple of it;
//! - can add it as bounced light to the screen probes' (`CS_ScreenProbes_TemporalResolve`).
//!
//! From AURA (nogueiraaaabb/aura, GPL-3.0) `ambient_rdna1.rs`, itself from Larp-Fall (Fall3D2/Larp-Fall,
//! GPL-3.0) and Victory's `ambient.rs`; the alpha volume's bound after Androtim/MiniXS and
//! lobomfz/VIctory-xmem.
//!
//! `LARP_ROOM_LIGHT=bounce,air,alpha,reflect,dark`: the bounced light's share, the three bounds, each 0 for
//! none, and the mean light under which the bounced light fades; `off` for none of it.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{OnceLock, RwLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};

/// The programs of the title's this follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    Radiance,
    Resolve,
    Air,
    Alpha,
    Reflect,
}

/// Root parameter and table offset (in dwords) of the image each writes.
impl Role {
    pub(crate) fn image(self) -> (usize, u64) {
        match self {
            Role::Resolve => (1, 176),
            Role::Radiance => (1, 16),
            Role::Air => (1, 32),
            Role::Alpha => (1, 24),
            Role::Reflect => (1, 104),
        }
    }
}

/// The depth the screen probes' resolve reads.
pub(crate) const DEPTH: (usize, u64) = (0, 464);

fn role_of(hash: &str) -> Option<Role> {
    Some(match hash {
        "e6d8226a6870f577" => Role::Radiance,
        "2bed88a03a2f5558" | "2fc5d11ece80c884" | "34fb51b8a0312e82" | "3b4f6eb5edb79848" | "5053352ac4370ca1"
        | "cf76630573822d04" => Role::Resolve,
        "b7de1a805fbbac3c" => Role::Air,
        "0b922bb75dab88ed" => Role::Alpha,
        "06bb6e728c7c99bf" => Role::Reflect,
        _ => return None,
    })
}

/// What a program is to this, if anything: nothing on a card with rays.
pub(crate) fn role(hash: &str) -> Option<Role> {
    if on() { role_of(hash) } else { None }
}

/// The bounced light's share, the bounds of air, alpha and reflections, and the scene's mean light from which
/// the bounced light is whole (0 for always). Tuned conservatively for Non-RT interiors so bright sky leaks
/// and hair highlights do not blow out walls or faces.
const USUAL: [f32; 5] = [0.65, 0.35, 0.65, 0.5, 0.25];

fn parse(set: &str) -> Option<[f32; 5]> {
    if set.trim().eq_ignore_ascii_case("off") {
        return None;
    }
    let mut to = USUAL;
    for (to, v) in to.iter_mut().zip(set.split(',')) {
        if let Some(v) = v.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0) {
            *to = v;
        }
    }
    to[..4].iter().any(|v| *v > 0.0).then_some(to)
}

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("LARP_RT_OFF").is_some_and(|v| v == "1")
            && parse(&std::env::var("LARP_ROOM_LIGHT").unwrap_or_default()).is_some()
    })
}

fn set() -> [f32; 5] {
    static SET: RwLock<Option<[f32; 5]>> = RwLock::new(None);
    if let Some(set) = *SET.read().unwrap_or_else(|e| e.into_inner()) {
        return set;
    }
    let set = parse(&std::env::var("LARP_ROOM_LIGHT").unwrap_or_default()).unwrap_or(USUAL);
    *SET.write().unwrap_or_else(|e| e.into_inner()) = Some(set);
    set
}

/// The time since the last frame, in milliseconds, by the pass that runs first in one.
fn frame_ms(role: Role) -> f32 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    static DT: AtomicU32 = AtomicU32::new(33f32.to_bits());
    if role != Role::Radiance {
        return f32::from_bits(DT.load(Ordering::Relaxed));
    }
    let now = EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64;
    let last = LAST.swap(now, Ordering::Relaxed);
    let dt = match now.saturating_sub(last) {
        0 => 1.0,
        dt if last == 0 || dt > 1000 => 33.0,
        dt => dt as f32,
    };
    DT.store(dt.to_bits(), Ordering::Relaxed);
    dt
}

const SOURCE: &str = r#"
// The depth table is volatile: only the passes that read it set it.
#define RS "RootConstants(num32BitConstants=14, b0), DescriptorTable(SRV(t0, flags=DESCRIPTORS_VOLATILE)), DescriptorTable(UAV(u0)), UAV(u1), UAV(u2)"
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
cbuffer Set : register(b0) {
    float level; float dark; float strength; float radius;
    float near; float tan_y; uint width; uint height;
    float follow; float most; float air; float jump;
    float fresh; float dt;
};
Texture2D<float> depth : register(t0);
RWStructuredBuffer<float4> cells : register(u1);
RWStructuredBuffer<float4> points : register(u2);
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);

float3 seen(int2 p, float2 size) {
    float d = depth.Load(int3(clamp(p, int2(0, 0), int2(size) - 1), 0));
    float z = min(near / max(d, 1e-7), 1000.0);
    float2 ndc = (float2(p) + 0.5) / size * 2.0 - 1.0;
    return float3(ndc.x * tan_y * size.x / size.y * z, -ndc.y * tan_y * z, z);
}

#ifdef KEEP
RWTexture2D<float3> radiance : register(u0);
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void keep(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    radiance.GetDimensions(w, h);
    float3 sum = 0;
    for (uint y = 0; y < 5; y++) for (uint x = 0; x < 5; x++) {
        uint2 p = uint2((float2(at.xy) + (float2(x, y) + 0.5) / 5.0) * float2(w, h) / float2(CX, CY));
        float3 c = max(radiance[p], 0.0);
        c = any(isnan(c)) || any(isinf(c)) ? 0.0 : c;
        // Soft Reinhard compression at 18.0 linear HDR: preserves true Miami
        // outdoor daylight HDR (so metallic/white vehicles stay bright white
        // instead of dark charcoal) while keeping sunlit window glints (100+)
        // from blowing out indoor diffuse bounce light.
        float lum = dot(c, LUMA);
        sum += c / (1.0 + lum / 18.0);
    }
    cells[at.y * CX + at.x] = float4(sum / 25.0, 1.0);
}
groupshared float3 gs_mean[64];
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void mean(uint tid : SV_GroupIndex) {
    float3 sum = 0;
    for (uint i = tid; i < CELLS; i += 64) sum += cells[i].rgb;
    gs_mean[tid] = sum;
    GroupMemoryBarrierWithGroupSync();
    if (tid < 32) gs_mean[tid] += gs_mean[tid + 32];
    GroupMemoryBarrierWithGroupSync();
    if (tid < 16) gs_mean[tid] += gs_mean[tid + 16];
    GroupMemoryBarrierWithGroupSync();
    if (tid < 8) gs_mean[tid] += gs_mean[tid + 8];
    GroupMemoryBarrierWithGroupSync();
    if (tid < 4) gs_mean[tid] += gs_mean[tid + 4];
    GroupMemoryBarrierWithGroupSync();
    if (tid < 2) gs_mean[tid] += gs_mean[tid + 2];
    GroupMemoryBarrierWithGroupSync();
    if (tid == 0) {
        float4 was = cells[CELLS];
        float3 now = (gs_mean[0] + gs_mean[1]) / CELLS;
        float a = max(dot(now, LUMA), 1e-5), b = max(dot(was.rgb, LUMA), 1e-5);
        bool jumped = jump > 0.0 && max(a / b, b / a) > jump;
        float age = was.a > 0.0 && !jumped ? was.a + dt : 0.001;
        cells[CELLS] = float4(was.a > 0.0 ? lerp(was.rgb, now, jumped ? 1.0 : follow) : now, age);
    }
}
#endif

#ifdef PLACE
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void place(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(CX, CY)), size);
    // Cap cell solid-angle weight at 600.0: preserves natural bright outdoor sky
    // illumination (p.z = 10-50m -> weight 100-600) while preventing a tiny window
    // seen from inside a room from having weight 1,000,000 and flooding the room.
    // 600 still let a sunlit window (a street 25 m away) outweigh a
    // wall 3 m away about thirty to one and blow the room out; 100 (10 m)
    // keeps outdoors even (every far cell alike) and windows near the room's.
    float area_w = min(p.z * p.z, 100.0);
    cells[CELLS + 1 + at.y * CX + at.x] = float4(p, area_w);
}
#endif

#ifdef GATHER
// LDS-tiled gather (64x fewer global VRAM reads on RDNA 1 / Vega / Polaris).
groupshared float4 gs_pos[64];
groupshared float3 gs_lit[64];
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void gather(uint3 at : SV_DispatchThreadID, uint gid : SV_GroupIndex) {
    bool inside = at.x < PX && at.y < PY;
    float2 size = float2(width, height);
    uint2 clamped = min(at.xy, uint2(PX - 1, PY - 1));
    float3 p = seen(int2((float2(clamped) + 0.5) * size / float2(PX, PY)), size);
    float r2 = 0.25 + 0.0025 * p.z * p.z;
    float whole = 0;
    float3 toward = 0, light = 0, red = 0, green = 0, blue = 0;
    for (uint base = 0; base < CELLS; base += 64) {
        uint idx = base + gid;
        gs_pos[gid] = cells[CELLS + 1 + idx];
        gs_lit[gid] = cells[idx].rgb;
        GroupMemoryBarrierWithGroupSync();
        [unroll(4)]
        for (uint j = 0; j < 64; j++) {
            float4 c = gs_pos[j];
            float3 L = gs_lit[j];
            float3 d = c.xyz - p;
            float dd = dot(d, d);
            float w = c.w / (dd + r2);
            float3 wdir = (w * rsqrt(dd + 0.25 * r2)) * d;
            whole += w;
            toward += wdir;
            light += w * L;
            red += L.r * wdir;
            green += L.g * wdir;
            blue += L.b * wdir;
        }
        GroupMemoryBarrierWithGroupSync();
    }
    if (!inside) return;
    float inv = rcp(max(whole, 1e-6));
    light *= inv;
    toward *= inv;
    uint at0 = (at.y * PX + at.x) * 3;
    points[at0] = float4(red * inv - light.r * toward, light.r);
    points[at0 + 1] = float4(green * inv - light.g * toward, light.g);
    points[at0 + 2] = float4(blue * inv - light.b * toward, light.b);
}
#endif

#if defined(REFLECT) || defined(RAISE) || defined(AIR)
// 5-rule scrubber for uninitialized/corrupted RT-off screen-probe, reflection,
// and volumetric air garbage (magenta/violet/neon-green/cyan/lime sparkles)
// while keeping natural blue skies, foliage bounce, and warm indoor lamps intact.
bool is_probe_garbage(float3 c) {
    if (any(isnan(c)) || any(isinf(c))) return true;
    if (c.g < 0.78 * min(c.r, c.b) && max(c.r, c.b) > 0.015) return true;
    if (c.b > 3.5 * c.g && c.b > 1.35 * c.r && c.b > 0.015) return true;
    if (c.g > 1.42 * max(c.r, c.b) && c.g > 0.015) return true;
    if (c.r < 0.30 * min(c.g, c.b) && c.g > 0.85 * c.b && max(c.g, c.b) > 0.015) return true;
    if (c.b < 0.25 * min(c.r, c.g) && c.g > 0.88 * c.r && max(c.r, c.g) > 0.04) return true;
    return false;
}
#endif

#ifdef AIR
RWTexture3D<float3> scattered : register(u0);
[RootSignature(RS)]
[numthreads(8, 8, 2)]
void clear_air(uint3 at : SV_DispatchThreadID) {
    uint w, h, d;
    scattered.GetDimensions(w, h, d);
    if (at.x >= w || at.y >= h || at.z >= d) return;
    uint2 q = min(uint2((float2(at.xy) + 0.5) / float2(w, h) * float2(PX, PY)), uint2(PX - 1, PY - 1));
    uint at0 = (q.y * PX + q.x) * 3;
    float3 seen_there = float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
    float far = float(at.z) / float(d);
    float room_luma = dot(cells[CELLS].rgb, LUMA);
    float local_luma = dot(seen_there, LUMA);
    // Scene-adaptive indoor air clamp: tracks room brightness indoors without
    // dimming bright outdoor daylight atmosphere.
    float base_luma = lerp(min(room_luma, local_luma), local_luma, far);
    float cap = air * base_luma;
    float3 c = scattered[at];
    if (any(isnan(c)) || any(isinf(c))) {
        scattered[at] = 0.0;
        return;
    }
    c = max(c, 0.0);
    if (is_probe_garbage(c)) {
        scattered[at] = 0.0;
        return;
    }
    float has = dot(c, LUMA);
    if (has > cap && has > 1e-6) scattered[at] = c * (cap / has);
}
#endif

#ifdef REFLECT
RWTexture2D<float4> mirror : register(u0);
// Caps missed reflection sky-probe rays (CS_RayMiss_de6b91a6) to a multiple of
// surrounding room radiance so indoor glossy wooden floors & kitchen cabinets
// never blow out to blinding white when RT is off.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void cap_reflect(uint3 at : SV_DispatchThreadID) {
    if (at.x >= width || at.y >= height) return;
    float2 g = (float2(at.xy) + 0.5) / float2(width, height) * float2(PX, PY) - 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float3 all = 0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        uint at0 = (q.y * PX + q.x) * 3;
        all += b.x * b.y * float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
    }
    all = lerp(all, cells[CELLS].rgb, 0.20) * level;
    // Purely scene-adaptive cap (no hardcoded indoor ceiling): preserves bright
    // outdoor daylight sky reflections on metallic cars & windows while clamping
    // indoor glossy wood floors & cabinets to room radiance.
    float cap = max(dot(all, LUMA) * most, 1e-6);
    float4 c = mirror[at.xy];
    float3 rgb = max(c.rgb, 0.0);
    if (any(isnan(c.rgb)) || any(isinf(c.rgb)) || is_probe_garbage(rgb)) {
        mirror[at.xy] = float4(all, c.a);
        return;
    }
    float has = dot(rgb, LUMA);
    if (has > cap && has > 1e-6) {
        mirror[at.xy] = float4(rgb * (cap / has), c.a);
    }
}
#endif

#ifdef RAISE
RWTexture2D<uint> light : register(u0);
float3 unpack(uint v) {
    return float3(v & 511, (v >> 9) & 511, (v >> 18) & 511) * exp2(float(v >> 27) - 24.0);
}
uint pack(float3 c) {
    c = clamp(c, 0.0, 65408.0);
    float top = max(c.r, max(c.g, c.b));
    int e = clamp(int(floor(log2(max(top, 1e-9)))) + 16, 0, 31);
    float scale = exp2(float(24 - e));
    if (top * scale >= 511.5) { e = min(e + 1, 31); scale = exp2(float(24 - e)); }
    uint3 m = min(uint3(c * scale + 0.5), 511u);
    return m.r | (m.g << 9) | (m.b << 18) | (uint(e) << 27);
}
float scrub1(float x) {
    return (isnan(x) || isinf(x)) ? 0.0 : max(x, 0.0);
}
float3 scrub3(float3 v) {
    return float3(scrub1(v.x), scrub1(v.y), scrub1(v.z));
}
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void raise(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    if (at.x >= width || at.y >= height) return;
    int2 p = int2(at.xy);
    float3 c = seen(p, size);
    float3 l = seen(p + int2(-1, 0), size), r = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(r.z - c.z) ? c - l : r - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    float open = 1.0;
    float px = min(radius * size.y / (2.0 * tan_y * c.z), 48.0);
    // Deterministic 2x2 Bayer phase (zero chaotic 1-pixel salt-and-pepper grain on car paint & foliage).
    float bayer = float(((p.x & 1) * 2 + (p.y & 1) * 3) & 3) * 0.25;
    if (strength > 0.0 && px >= 1.5 && c.z < 180.0) {
        float sum = 0.0;
        const int N = 8;
        float inv_r2 = rcp(radius * radius);
        [unroll]
        for (int i = 0; i < N; i++) {
            float a = (i + bayer) * (6.2831853 / N);
            float sa, ca;
            sincos(a, sa, ca);
            float2 o = float2(ca, sa) * (sqrt((i + 0.5) / N) * px);
            float3 sp = seen(p + int2(round(o)), size);
            // Ignore sky & distant background samples so thin palm leaves/branches never get dark halos.
            if (sp.z >= 180.0) continue;
            float3 v = sp - c;
            float vv = dot(v, v);
            float over = dot(v, n) - 0.012 * c.z - 0.025;
            float range_w = saturate(1.0 - vv * inv_r2);
            // Tight silhouette depth-jump rejection (prevents black speckles on car fenders, wheels & leaves).
            float depth_jump = abs(v.z) / max(0.055 * c.z, 0.14);
            range_w *= smoothstep(1.0, 0.0, depth_jump);
            sum += max(over, 0.0) * rsqrt(vv + 1e-6) * range_w;
        }
        float ao = saturate(1.0 - strength * 1.15 * sum / N);
        // Physical ambient floor so shadowed undersides (bridges/canopies) never collapse to solid black.
        open = lerp(0.55, 1.0, ao);
    }
    float3 found;
    // Smooth depth-aware bilinear probe lookup (no random spatial dither noise on glossy car paint).
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float4 sr = 0, sg = 0, sb = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float z = seen(int2((float2(q) + 0.5) * size / float2(PX, PY)), size).z;
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        float w = (b.x * b.y + 1e-3) / (0.02 + abs(z - c.z) / c.z);
        uint at0 = (q.y * PX + q.x) * 3;
        sr += w * points[at0];
        sg += w * points[at0 + 1];
        sb += w * points[at0 + 2];
        sum += w;
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    found = all + 1.15 * float3(dot(sr.xyz, n), dot(sg.xyz, n), dot(sb.xyz, n)) / sum;
    found = clamp(found, 0.25 * all, 2.2 * all);
    found = lerp(found, cells[CELLS].rgb, 0.22) * level * open;
    found = scrub3(found);
    // A dark scene (a street at night, a club) keeps its darkness: with rays it is as dark.
    float share = dark > 0.0 ? smoothstep(0.25 * dark, dark, dot(cells[CELLS].rgb, LUMA)) : 1.0;
    if (share <= 0.0) return;
    float3 before = unpack(light[p]);
    float3 was = scrub3(before);
    if (is_probe_garbage(was)) was = 0.0;
    float bound = fresh > 0.0 ? lerp(1.0, most, saturate(cells[CELLS].a / fresh)) : most;
    // Scene-adaptive HDR bound (no hardcoded low ceiling): keeps outdoor bright
    // daylight & metallic white car paint crisp while capping indoor rooms cleanly.
    float top = max(dot(found, LUMA) * bound, 1e-6);
    float has = dot(was, LUMA);
    was *= min(1.0, top / max(has, 1e-6));
    light[p] = pack(lerp(before, max(was, found), share));
}
#endif
"#;

const CELLS: u64 = 64 * 36;
const CELL_BYTES: u64 = (2 * CELLS + 1) * 16;
const POINT_BYTES: u64 = 160 * 90 * 48;

struct Pass {
    root: ID3D12RootSignature,
    keep: ID3D12PipelineState,
    mean: ID3D12PipelineState,
    place: ID3D12PipelineState,
    gather: ID3D12PipelineState,
    raise: ID3D12PipelineState,
    air: ID3D12PipelineState,
    reflect: ID3D12PipelineState,
    cells: ID3D12Resource,
    points: ID3D12Resource,
}

// SAFETY: D3D12 pipeline states, root signatures, and default-heap resources are thread-safe.
unsafe impl Send for Pass {}
unsafe impl Sync for Pass {}

fn make() -> windows::core::Result<Pass> {
    let h = host().ok_or_else(windows::core::Error::empty)?;
    let device = &h.device;
    let mut root: Option<ID3D12RootSignature> = None;
    let mut pipeline = |part: &str, entry| -> windows::core::Result<ID3D12PipelineState> {
        let code = crate::host::compile(&format!("#define {part}\n{SOURCE}"), entry, s!("cs_5_1"))?;
        // SAFETY: root signature is embedded in the compiled shader blob.
        unsafe {
            if root.is_none() {
                root = Some(device.CreateRootSignature(0, &code)?);
            }
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            device.CreateComputePipelineState(&desc)
        }
    };
    let keep = pipeline("KEEP", s!("keep"))?;
    let mean = pipeline("KEEP", s!("mean"))?;
    let place = pipeline("PLACE", s!("place"))?;
    let gather = pipeline("GATHER", s!("gather"))?;
    let raise = pipeline("RAISE", s!("raise"))?;
    let air = pipeline("AIR", s!("clear_air"))?;
    let reflect = pipeline("REFLECT", s!("cap_reflect"))?;
    let cells = h.uav_buffer(crate::hostmem::Pool::Copies, CELL_BYTES).ok_or_else(windows::core::Error::empty)?;
    let points = h.uav_buffer(crate::hostmem::Pool::Copies, POINT_BYTES).ok_or_else(windows::core::Error::empty)?;
    Ok(Pass {
        root: root.ok_or_else(windows::core::Error::empty)?,
        keep,
        mean,
        place,
        gather,
        raise,
        air,
        reflect,
        cells,
        points,
    })
}

/// The passes, once made: their programs are compiled on a thread of their own, the first pictures go without.
fn ready() -> Option<&'static Pass> {
    static ASKED: AtomicBool = AtomicBool::new(false);
    static MADE: AtomicBool = AtomicBool::new(false);
    if MADE.load(Ordering::Acquire) {
        return pass();
    }
    if !ASKED.swap(true, Ordering::Relaxed) {
        let _ = std::thread::Builder::new().name("room light".to_owned()).spawn(|| {
            pass();
            MADE.store(true, Ordering::Release);
        });
    }
    None
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        make()
            .inspect(|_| {
                let [bounce, air, alpha, reflect, dark] = set();
                tracing::info!(bounce, air, alpha, reflect, dark, "light in rooms: active (Non-RT)");
            })
            .inspect_err(|error| tracing::warn!(%error, "light in rooms: its passes cannot be made; rooms keep the sky's light"))
            .ok()
    })
    .as_ref()
}

/// Waits for what was written before, by the title or by this.
fn wait(list: &HostList) {
    let barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: an open list; a UAV barrier of no resource is for all.
    unsafe { list.list.ResourceBarrier(&[barrier]) };
}

pub(crate) struct Views {
    pub(crate) image: D3D12_GPU_DESCRIPTOR_HANDLE,
    pub(crate) depth: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    pub(crate) size: [u32; 2],
    pub(crate) slices: u32,
}

/// Runs what follows the program `role`. Whether it set the list's compute state.
pub(crate) fn after(list: &HostList, role: Role, views: &Views) -> bool {
    /// Whether a picture's light has been kept: before, there is nothing to bound by.
    static KEPT: AtomicBool = AtomicBool::new(false);
    static POINTS: AtomicBool = AtomicBool::new(false);
    let [bounce, air, alpha, reflect, dark] = set();
    let runs = match role {
        Role::Radiance => true,
        Role::Resolve => KEPT.load(Ordering::Relaxed),
        Role::Air => air > 0.0 && POINTS.load(Ordering::Relaxed),
        Role::Alpha => alpha > 0.0 && POINTS.load(Ordering::Relaxed),
        Role::Reflect => reflect > 0.0 && POINTS.load(Ordering::Relaxed),
    };
    if !runs {
        return false;
    }
    let Some(pass) = ready() else { return false };
    list.keep(&pass.cells);
    list.keep(&pass.points);
    let [w, h] = views.size;
    let dt = frame_ms(role);
    let follow = if role == Role::Radiance { 1.0 - (-dt / 250.0).exp() } else { 0.04 };
    let words = [
        (if bounce > 0.0 { bounce } else { 1.0 }).to_bits(),
        dark.to_bits(),
        1f32.to_bits(),
        0.6f32.to_bits(),
        0.1f32.to_bits(),
        0.45f32.to_bits(),
        w,
        h,
        follow.to_bits(),
        (if role == Role::Reflect { reflect } else { 2.2 }).to_bits(),
        (if role == Role::Alpha { alpha } else { air }).to_bits(),
        3f32.to_bits(),
        0.5f32.to_bits(),
        (dt / 1000.0).to_bits(),
    ];
    let l = &list.list;
    crate::barriers::flush(list);
    wait(list);
    // SAFETY: an open list with its view heap set; the views are of that heap, and the list keeps the buffers.
    unsafe {
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 14, words.as_ptr().cast(), 0);
        if let Some(depth) = views.depth {
            l.SetComputeRootDescriptorTable(1, depth);
        }
        l.SetComputeRootDescriptorTable(2, views.image);
        l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
        let run = |pso: &ID3D12PipelineState, x: u32, y: u32, z: u32| {
            crate::pipeset::set(l, pso);
            l.Dispatch(x, y, z);
            wait(list);
        };
        let (x, y) = (w.div_ceil(8), h.div_ceil(8));
        match role {
            Role::Radiance => {
                run(&pass.keep, 8, 9, 1);
                run(&pass.mean, 1, 1, 1);
                KEPT.store(true, Ordering::Relaxed);
            }
            Role::Resolve => {
                run(&pass.place, 8, 9, 1);
                run(&pass.gather, 20, 12, 1);
                POINTS.store(true, Ordering::Relaxed);
                if bounce > 0.0 {
                    run(&pass.raise, x, y, 1);
                }
            }
            Role::Air | Role::Alpha => run(&pass.air, x, y, views.slices.div_ceil(2)),
            Role::Reflect => run(&pass.reflect, x, y, 1),
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_read() {
        assert_eq!(parse("off"), None);
        assert_eq!(parse("0,0,0,0"), None);
        assert_eq!(parse(""), Some(USUAL));
        assert_eq!(parse("0.6"), Some([0.6, USUAL[1], USUAL[2], USUAL[3], USUAL[4]]));
        assert_eq!(parse("0,2,x,-1"), Some([0.0, 2.0, USUAL[2], USUAL[3], USUAL[4]]));
    }

    #[test]
    fn with_rays_no_program_has_a_role() {
        // (The tests set no LARP_RT_OFF.)
        assert_eq!(role("b7de1a805fbbac3c"), None);
        assert_eq!(role_of("b7de1a805fbbac3c"), Some(Role::Air));
        assert_eq!(role_of("577248728544d74b"), None);
    }
}
