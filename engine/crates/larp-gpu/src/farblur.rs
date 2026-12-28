// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato (https://github.com/potatogamersauce/potato-launcher), 2026-12-27.
//! A soft blur of what is far away (`distance_blur`, `LARP_DISTANCE_BLUR`).
//!
//! Far trees, signs and houses are a few pixels each: drawn small and scaled up they look grainy, and
//! they crawl while the camera moves. This softens them as a camera lens would, more with the distance,
//! and leaves everything near as it is.
//!
//! It runs on the upscaler's picture, behind the sharpening ([`crate::sharpen`]) and in the same list:
//! before the title's tone mapping and interface, so the interface stays sharp, and before frame
//! generation, which so gets the picture it has to continue. How far a pixel is comes from the depth the
//! title gives its upscaler. A pixel nearer than the start is not written at all; a far one takes the mean
//! of the far pixels around it, never of near ones, so a person before a far wood gets no halo.
//! Looking through a scope or zooming moves the start away by as much as the picture is enlarged.
//!
//! The same pass puts a thin haze over what is far (`distance_haze`, `LARP_DISTANCE_HAZE`): it fades into
//! the mean of the far picture around and above it, mostly sky, as air does. A flat or missing texture far
//! away keeps its shape under the blur; the haze takes its colour and contrast. The sky itself has none.
//!
//! A failure is said once and gives the pass up for the run: the picture stays as it was.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

use crate::barriers::{ACCESS_COPY_DEST, ACCESS_COPY_SOURCE, LAYOUT_COMMON, LAYOUT_UNORDERED_ACCESS};
use crate::host::HostList;

/// 0 off, 1 light, 2 medium, 3 strong.
static ASKED: AtomicU32 = AtomicU32::new(0);

/// The haze, 0 off, 1 light, 2 medium, 3 strong.
static HAZE: AtomicU32 = AtomicU32::new(0);

/// Asks for a level of haze, 0 (off) to 3 (strong); taken at the next frame.
pub fn ask_haze(level: f64) {
    HAZE.store(if level.is_finite() { level.clamp(0.0, 3.0) as u32 } else { 0 }, Relaxed);
}

/// How much of a far thing the haze takes at the most, and the metres where it starts and where it is whole.
fn haze(asked: u32) -> f32 {
    [0.0, 0.25, 0.42, 0.62][asked.min(3) as usize]
}
const HAZE_FROM: f32 = 130.0;
const HAZE_WHOLE: f32 = 1100.0;

/// Asks for a level, 0 (off) to 3 (strong); taken at the next frame.
pub fn ask(level: f64) {
    ASKED.store(if level.is_finite() { level.clamp(0.0, 3.0) as u32 } else { 0 }, Relaxed);
}

/// Metres where it starts and where it is whole, and its radius in pixels of a picture 1080 high.
fn level(asked: u32) -> Option<[f32; 3]> {
    match asked {
        1 => Some([140.0, 600.0, 0.7]),
        2 => Some([90.0, 350.0, 1.2]),
        3 => Some([50.0, 200.0, 2.2]),
        _ => None,
    }
}

/// What the pass needs to know of the frame.
#[derive(Clone, Copy)]
pub(crate) struct Eye {
    /// The depth's part that was drawn.
    pub render: [u32; 2],
    /// By how many of the depth's pixels the frame was drawn aside, as the title tells its upscaler.
    pub jitter: [f32; 2],
    /// The two planes, whichever way round, and the vertical field of view in radians.
    pub planes: [f32; 2],
    pub fov: f32,
    pub depth_inverted: bool,
}

const GROUP: u32 = 8;
/// Three views a pass, in a ring: they last until the list has run.
const VIEWS: u32 = 96;
const FIRST: [u32; 6] = [0; 6];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Constants {
    size: [u32; 2],
    render: [u32; 2],
    /// Distance = `a / (depth * b + c)`.
    a: f32,
    b: f32,
    c: f32,
    start: f32,
    whole: f32,
    radius: f32,
    haze: f32,
    haze_from: f32,
    haze_whole: f32,
    aside: [f32; 2],
}
const CONSTANTS: u32 = (size_of::<Constants>() / 4) as u32;

/// From here on a far plane counts as endless.
const ENDLESS: f32 = 1e7;
/// The field of view the distances are meant for: half of 50 degrees.
const USUAL_HALF: f32 = 0.4363;

fn constants(asked: u32, hazy: u32, size: [u32; 2], eye: &Eye) -> Option<Constants> {
    if asked == 0 && hazy == 0 {
        return None;
    }
    // The haze alone: the blur's distances with no radius.
    let [start, whole, radius] = level(asked).unwrap_or([60.0, 250.0, 0.0]);
    let (near, far) = (eye.planes[0].min(eye.planes[1]), eye.planes[0].max(eye.planes[1]));
    if !(near > 0.0 && far > near) || size.contains(&0) || eye.render.contains(&0) {
        return None;
    }
    // Depth to distance; the endless far plane is the limit of the other case.
    let (a, b, c) = match (far >= ENDLESS || !far.is_finite(), eye.depth_inverted) {
        (true, true) => (near, 1.0, 0.0),
        (true, false) => (near, -1.0, 1.0),
        (false, true) => (near, (far - near) / far, near / far),
        (false, false) => (near, -(far - near) / far, 1.0),
    };
    let zoom = if eye.fov.is_finite() && eye.fov > 0.01 && eye.fov < 3.0 {
        (USUAL_HALF.tan() / (eye.fov / 2.0).tan()).max(1.0)
    } else {
        1.0
    };
    // A picture shown larger than it is has larger pixels, and its grain with them: the root lies between.
    let radius = radius * (size[1] as f32 / 1080.0).sqrt();
    Some(Constants { size, render: eye.render, a, b, c, start: start * zoom, whole: whole * zoom, radius, haze: haze(hazy), haze_from: HAZE_FROM * zoom, haze_whole: HAZE_WHOLE * zoom, aside: eye.jitter.map(|j| if j.abs() <= 1.0 { j } else { 0.0 }) })
}

const SOURCE: &str = r#"
Texture2D<float4> picture : register(t0);
Texture2D<float> depth : register(t1);
RWTexture2D<float4> result : register(u0);
SamplerState smooth : register(s0);
cbuffer Now : register(b0) {
    uint2 size;
    uint2 render;
    float a, b, c;
    float start;
    float whole;
    float radius;
    float haze;
    float haze_from;
    float haze_whole;
    float aside_x;
    float aside_y;
};
// 0 near, 1 far.
float metres(float d) {
    return a / max(d * b + c, 1e-9);
}
float far_of(float d) {
    return smoothstep(start, whole, metres(d));
}
int2 cell(float2 at) {
    return clamp(int2(at / float2(size) * float2(render)), int2(0, 0), int2(render) - 1);
}
float haze_of(float m) {
    // From five kilometres on it is the sky, or as good as that.
    return haze * smoothstep(haze_from, haze_whole, m) * (1.0 - smoothstep(5000.0, 7000.0, m));
}
// How far a pixel counts as (x) and its haze (y): the mean of the sixteen depths around it, weighed by a
// smooth curve. The depth is smaller than the picture and moves by a part of a pixel every frame; taken
// as it is (and `aside` left in), whole blocks at every skyline had the haze and their neighbours not, and changed each frame.
float2 far_here(float2 at) {
    float2 p = at / float2(size) * float2(render) - 0.5 + float2(aside_x, aside_y);
    int2 first = int2(floor(p)) - 1;
    float2 t = p - floor(p);
    float2 u = 1.0 - t;
    float2 w[4] = { u * u * u / 6.0, (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0, (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0, t * t * t / 6.0 };
    float2 sum = 0.0;
    [unroll] for (int y = 0; y < 4; y++) {
        [unroll] for (int x = 0; x < 4; x++) {
            float m = metres(depth.Load(int3(clamp(first + int2(x, y), int2(0, 0), int2(render) - 1), 0)));
            sum += float2(smoothstep(start, whole, m), haze_of(m)) * (w[x].x * w[y].y);
        }
    }
    // Where half of what is around is near, nothing is softened: edges of near things stay whole.
    return float2(saturate(sum.x * 2.0 - 1.0), sum.y);
}
static const float2 around[12] = {
    float2(1.0, 0.0), float2(0.866, 0.5), float2(0.5, 0.866), float2(0.0, 1.0), float2(-0.5, 0.866), float2(-0.866, 0.5),
    float2(-1.0, 0.0), float2(-0.866, -0.5), float2(-0.5, -0.866), float2(0.0, -1.0), float2(0.5, -0.866), float2(0.866, -0.5)
};
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= size)) return;
    float2 at = float2(id.xy) + 0.5;
    float2 there = far_here(at);
    float f = there.x;
    float h = there.y;
    if (f <= 0.01 && h <= 0.004) return;
    float4 here = picture.Load(int3(id.xy, 0));
    float3 sum = here.rgb;
    float weight = 1.0;
    // Every other direction near, the rest out at the whole radius.
    [unroll] for (uint i = 0; i < 12; i++) {
        bool inner = (i & 1u) != 0u;
        float2 to = at + around[i] * radius * f * (inner ? 0.55 : 1.0);
        float w = (inner ? 0.8 : 0.45) * far_of(depth.Load(int3(cell(to), 0)));
        sum += picture.SampleLevel(smooth, to / float2(size), 0).rgb * w;
        weight += w;
    }
    float3 seen = sum / weight;
    if (h > 0.004) {
        // Around and above, where the sky is; the far part of it only.
        float reach = float(size.y) * 0.055;
        float3 air = seen * 0.5;
        float all = 0.5;
        [unroll] for (uint k = 0; k < 12; k++) {
            float2 to = at + (around[k] * ((k & 1u) != 0u ? 0.5 : 1.0) - float2(0.0, 0.7)) * reach;
            float m = metres(depth.Load(int3(cell(to), 0)));
            float w = smoothstep(start, whole, m) * (m > 5000.0 ? 2.0 : 0.6);
            air += picture.SampleLevel(smooth, saturate(to / float2(size)), 0).rgb * w;
            all += w;
        }
        seen = lerp(seen, air / all, h);
    }
    result[id.xy] = float4(seen, here.a);
}
"#;

static GIVEN_UP: OnceLock<String> = OnceLock::new();

fn give_up(why: String) {
    if GIVEN_UP.set(why.clone()).is_ok() {
        tracing::warn!("distance blur: given up for the run; the picture stays as it is: {why}");
    }
}

/// For the settings menu: why it does not run, if it does not.
pub fn status() -> String {
    GIVEN_UP.get().cloned().unwrap_or_default()
}

struct Pass {
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn pass(device: &ID3D12Device) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| Pass::new(device).map_err(|e| give_up(format!("its shader or heap ({e})"))).ok()).as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Pass> {
        use windows::core::s;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let range = |kind, count, at| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: count,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: at,
        };
        // t0, t1, then u0.
        let ranges = [range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 2, 0), range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 1, 2)];
        let params = [
            crate::host::root_param_constants(0, CONSTANTS),
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            MaxLOD: f32::MAX,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let code = crate::host::compile(SOURCE, s!("main"), s!("cs_5_1"))?;
        // SAFETY: the descriptions point at live data through the calls; the blob's bytes are used before it is
        // dropped; plain creation and queries.
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
            let blob = blob.ok_or_else(windows::core::Error::empty)?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes)?;
            let pipeline = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })?;
            let views: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            Ok(Pass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                root,
                pipeline,
            })
        }
    }
}

/// An upscaler's dispatch was recorded into `list`, writing `output` (the host's texture, in the unordered
/// access layout) from `depth` (readable by compute shaders there): where the blur is asked for, it is
/// recorded behind it. The title's state is set again by its next draw or dispatch.
pub(crate) fn record(
    list: &HostList,
    state: &mut crate::draw::State,
    output: &ID3D12Resource,
    depth: &ID3D12Resource,
    hdr: bool,
    eye: &Eye,
) {
    let asked = ASKED.load(Relaxed);
    let hazy = HAZE.load(Relaxed);
    if asked == 0 && hazy == 0 || GIVEN_UP.get().is_some() {
        return;
    }
    // SAFETY: live resources.
    let (desc, depth_desc) = unsafe { (output.GetDesc(), depth.GetDesc()) };
    let size = [desc.Width as u32, desc.Height];
    let Some(constants) = constants(asked, hazy, size, eye) else { return };
    if depth_desc.SampleDesc.Count != 1 || depth_desc.Flags.0 & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE.0 != 0 {
        return give_up("the depth cannot be read by shaders".to_owned());
    }
    let Some(host) = crate::host::host() else { return };
    let Some(pass) = pass(&host.device) else { return };
    // The sharpening's copy of the picture: it has been read by now, so no memory of its own is needed.
    let Some(copy) = crate::sharpen::scratch(&host.device, &desc, hdr) else {
        return give_up("no copy of the picture".to_owned());
    };
    let slot = pass.next.fetch_add(1, Relaxed) % (VIEWS / 3) * 3;
    let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: pass.cpu + ((slot + at) * pass.step) as usize };
    let read = |format| D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: format,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1, ..Default::default() },
        },
    };
    let write = D3D12_UNORDERED_ACCESS_VIEW_DESC {
        Format: desc.Format,
        ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
        Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 } },
    };
    let location = |texture: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
        // SAFETY: a borrowed pointer the location never releases.
        pResource: unsafe { std::mem::transmute_copy(texture) },
        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
    };
    let [output_there, output_back] = crate::barriers::around(output, FIRST, LAYOUT_UNORDERED_ACCESS, ACCESS_COPY_SOURCE);
    let [copy_there, copy_back] = crate::barriers::around(&copy, FIRST, LAYOUT_COMMON, ACCESS_COPY_DEST);
    crate::cardzones::own(list, "layer: distance blur");
    let l = &list.list;
    crate::barriers::flush(list);
    // SAFETY: an open list; slots of our heap; the title's live textures and ours, which the list keeps; our
    // heap, root signature and pipeline, live as long as the process; constants of the root signature's count.
    unsafe {
        host.device.CreateShaderResourceView(&copy, Some(&read(desc.Format)), cpu(0));
        crate::shows::wrote(cpu(0), Some(&copy), "as the distance blur's view of its copy of the picture");
        host.device.CreateShaderResourceView(depth, Some(&read(crate::mvfg::read_format(depth_desc.Format))), cpu(1));
        crate::shows::wrote(cpu(1), Some(depth), "as the distance blur's view of the depth");
        host.device.CreateUnorderedAccessView(output, None::<&ID3D12Resource>, Some(&write), cpu(2));
        crate::shows::wrote(cpu(2), Some(output), "as the distance blur's view of the picture");
        crate::barriers::record_textures(l, &[output_there, copy_there]);
        l.CopyTextureRegion(&location(&copy), 0, 0, 0, &location(output), None);
        crate::barriers::record_textures(l, &[output_back, copy_back]);
        l.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        l.SetComputeRootSignature(&pass.root);
        crate::pipeset::set(l, &pass.pipeline);
        l.SetComputeRoot32BitConstants(0, CONSTANTS, (&raw const constants).cast(), 0);
        l.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: pass.gpu + u64::from(slot * pass.step) });
        l.Dispatch(size[0].div_ceil(GROUP), size[1].div_ceil(GROUP), 1);
    }
    list.keep(&copy);
    state.after_foreign(list);
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        tracing::info!(level = asked, haze = hazy, ?constants, depth = depth_desc.Format.0, "distance blur: running behind the upscaler");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn away(c: &Constants, depth: f32) -> f32 {
        c.a / (depth * c.b + c.c)
    }

    #[test]
    fn depth_gives_the_distance_whichever_way_it_runs() {
        for far in [10_000.0f32, f32::INFINITY] {
            for inverted in [true, false] {
                let eye = Eye { render: [1280, 720], jitter: [0.0; 2], planes: [far, 0.1], fov: 0.8, depth_inverted: inverted };
                let c = constants(2, 0, [1280, 720], &eye).unwrap();
                for z in [0.1f32, 5.0, 90.0] {
                    // As a projection writes it.
                    let plain = if far.is_finite() { far / (far - 0.1) * (1.0 - 0.1 / z) } else { 1.0 - 0.1 / z };
                    let got = away(&c, if inverted { 1.0 - plain } else { plain });
                    assert!((got - z).abs() / z < 0.02, "{far} {inverted} {z}: {got}");
                }
            }
        }
    }

    #[test]
    fn a_scope_moves_the_start_away_and_off_is_off() {
        let eye = |fov| Eye { render: [1280, 720], jitter: [0.0; 2], planes: [0.1, 9000.0], fov, depth_inverted: true };
        let usual = constants(1, 0, [1920, 1080], &eye(0.87)).unwrap();
        assert!((usual.start - 140.0).abs() < 1.0, "{usual:?}");
        assert!(constants(1, 0, [1920, 1080], &eye(0.1)).unwrap().start > 700.0);
        assert!((constants(1, 0, [1920, 1080], &eye(1.4)).unwrap().start - 140.0).abs() < 1e-3, "a wide view changes nothing");
        assert!(constants(0, 0, [1920, 1080], &eye(0.87)).is_none());
        let only = constants(0, 2, [1920, 1080], &eye(0.87)).unwrap();
        assert!(only.radius == 0.0 && only.haze > 0.0 && usual.haze == 0.0, "the haze alone, the blur alone");
        assert!(constants(1, 0, [1920, 1080], &Eye { planes: [0.0, 0.0], ..eye(0.87) }).is_none());
    }

    #[test]
    fn the_shader_compiles() {
        use windows::core::s;
        assert!(!crate::host::compile(SOURCE, s!("main"), s!("cs_5_1")).expect("compiles").is_empty());
    }
}
