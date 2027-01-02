//! Exports the two data symbols the D3D12 loader reads to pick the Agility
//! SDK's runtime (`src/agility.rs`), and compiles the replacement shaders.
//!
//! The replacement shaders (`shaders/replace/`, its `README.md`) are loaded
//! by the layer from `target/shader-replace/`, compiled. They are compiled
//! here so that no build of the program leaves them out or behind their
//! sources: each `<16 hex>.<stage>.hlsl` into `<16 hex>.<stage>.dxil` when
//! that is missing or older than the source, any include (`*.hlsli`, `*.h`
//! under `shaders/`), or the compiler; and a `.views` or `.interface` file
//! beside a source of the same name is copied beside the output. A file that fails,
//! is misnamed, or names no source, and a subdirectory under
//! `shaders/replace`, fails the build.
//!
//! The compiler is dxc: the one `DXC` names, else on a Windows host the
//! newest of the Windows Kits, else `dxc` on the path: the file `PATH` (with
//! `PATHEXT` on Windows) gives for it, as for a bare name in `DXC`
//! (`build_support/dxc_path.rs`). Flags: `-O3` (dxc's
//! default, stated); validation on, which also writes the container's hash
//! (native D3D12 refuses a container without one outside developer mode);
//! `-Qstrip_reflect` drops the reflection part, which no runtime reads;
//! `-Qstrip_debug` defensively ensures no debug container section is emitted
//! (without `-Zi`/`-Zs`, current SDK 10.0.26100 emits none, keeping `.dxil`
//! outputs byte-for-byte identical).
//!
//! The script runs again when anything under `shaders/` changes, when the
//! resolved dxc.exe does (with `DXC`, and `PATH` and `PATHEXT` when the
//! compiler is found by them; one that is no file cannot be watched, and the
//! build warns), and when the output folder does: a compiled file
//! taken out of it (to see a fault go with a replacement) is put back by the
//! next build. A build that wrote into that folder is therefore followed by
//! one more run of the script, which writes nothing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

/// The commit the program is built from, for the first line of its log
/// (`src/header.rs`): `LARP_COMMIT` where the build sets it (a source
/// archive has no repository), else what git says of the checkout, with
/// `-dirty` when tracked files differ from it. "unknown" without either.
fn source_commit() {
    println!("cargo:rerun-if-env-changed=LARP_COMMIT");
    println!("cargo:rerun-if-env-changed=LARP_BUILD");
    let git = |args: &[&str]| -> Option<String> {
        let out = Command::new("git").args(args).output().ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        (out.status.success() && !text.trim().is_empty()).then(|| text.trim().to_owned())
    };
    // A commit or a checkout moves HEAD's log (a linked worktree has its own).
    for file in ["HEAD", "logs/HEAD"] {
        if let Some(path) = git(&["rev-parse", "--git-path", file]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let commit = std::env::var("LARP_COMMIT").ok().filter(|c| !c.trim().is_empty()).or_else(|| {
        let commit = git(&["rev-parse", "--short=12", "HEAD"])?;
        let dirty = Command::new("git").args(["diff", "--quiet", "HEAD"]).status().is_ok_and(|s| !s.success());
        Some(if dirty { format!("{commit}-dirty") } else { commit })
    });
    let commit = commit.unwrap_or_else(|| "unknown".to_owned());
    let commit: String = commit.trim().chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_')).collect();
    println!("cargo:rustc-env=LARP_COMMIT_BUILT={commit}");
}

#[path = "build_support/shader_sources.rs"]
mod shader_sources;
#[path = "build_support/dxc_path.rs"]
mod dxc_path;
#[path = "build_support/shader_defines.rs"]
mod shader_defines;
use shader_sources::source_files;

/// The name, version and picture Windows shows for the program (Task Manager, the taskbar, its
/// properties), as a compiled resource file the linker takes. (Written for Potato, 2026-12-24.)
fn windows_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    println!("cargo:rerun-if-changed=potato.ico");
    println!("cargo:rerun-if-changed=../../POTATO-VERSION");
    let ico = std::fs::read("potato.ico").expect("potato.ico");
    let mut res = Vec::new();
    // One entry: its header (type, name, language), then its bytes, each part on 4 bytes.
    let mut add = |kind: u16, name: u16, data: &[u8]| {
        res.extend((data.len() as u32).to_le_bytes());
        res.extend(32u32.to_le_bytes());
        for id in [0xFFFF, kind, 0xFFFF, name] {
            res.extend(id.to_le_bytes());
        }
        res.extend([0u8; 4]);
        for word in [0x1030u16, 0x0409] {
            res.extend(word.to_le_bytes());
        }
        res.extend([0u8; 8]);
        res.extend(data);
        res.resize(res.len().next_multiple_of(4), 0);
    };
    add(0, 0, &[]);
    // The icon's pictures (type 3), and the list of them (type 14).
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut list = ico[..6].to_vec();
    for i in 0..usize::from(count) {
        let entry = &ico[6 + i * 16..][..16];
        let word = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().expect("four bytes")) as usize;
        add(3, i as u16 + 1, &ico[word(12)..][..word(8)]);
        list.extend(&entry[..12]);
        list.extend((i as u16 + 1).to_le_bytes());
    }
    add(14, 1, &list);
    // The version block (type 16): a tree of blocks, each its size, its value's and its key first.
    fn block(key: &str, text: Option<&str>, value: &[u8], inside: &[Vec<u8>]) -> Vec<u8> {
        let wide = |t: &str| t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        let value = text.map_or_else(|| value.to_vec(), wide);
        let mut out = vec![0u8; 6];
        out.extend(wide(key));
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend(&value);
        for one in inside {
            out.resize(out.len().next_multiple_of(4), 0);
            out.extend(one);
        }
        let size = out.len() as u16;
        let units = if text.is_some() { value.len() / 2 } else { value.len() } as u16;
        out[..2].copy_from_slice(&size.to_le_bytes());
        out[2..4].copy_from_slice(&units.to_le_bytes());
        out[4..6].copy_from_slice(&u16::from(text.is_some() || value.is_empty()).to_le_bytes());
        out
    }
    let version = std::env::var("LARP_BUILD").ok().filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| include_str!("../../POTATO-VERSION").trim().to_owned());
    let mut parts = version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .map(|p| p.parse::<u16>().map(u32::from).unwrap_or(0));
    let mut next = || parts.next().unwrap_or(0);
    let (high, low) = (next() << 16 | next(), next() << 16 | next());
    let fixed: Vec<u8> = [0xFEEF_04BDu32, 0x1_0000, high, low, high, low, 0x3F, 0, 0x4_0004, 1, 0, 0, 0]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    let texts: Vec<Vec<u8>> = [
        ("FileDescription", "Potato"),
        ("ProductName", "Potato"),
        ("InternalName", "Potato engine"),
        ("FileVersion", version.as_str()),
        ("ProductVersion", version.as_str()),
        ("LegalCopyright", "Free software under GPL-3.0-or-later. Its authors are named in the licences folder."),
    ]
    .into_iter()
    .map(|(key, text)| block(key, Some(text), &[], &[]))
    .collect();
    let strings = block("StringFileInfo", None, &[], &[block("040904b0", None, &[], &texts)]);
    let language: Vec<u8> = [0x0409u16, 0x04B0].into_iter().flat_map(u16::to_le_bytes).collect();
    let vars = block("VarFileInfo", None, &[], &[block("Translation", None, &language, &[])]);
    add(16, 1, &block("VS_VERSION_INFO", None, &fixed, &[strings, vars]));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("potato.res");
    std::fs::write(&out, res).expect("potato.res");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn main() {
    windows_resources();
    println!("cargo:rerun-if-changed=build.rs");
    source_commit();
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
        // A `winmm.dll` proxy beside the program is loaded by `mods::load_all`,
        // not while Windows starts the process: mods that read the host's
        // name then see `LARP_HOST_NAME` (`src/host_name.rs`).
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:winmm.dll");
        // Windows reads `D3D12SDKVersion` when `d3d12.dll` is loaded: on
        // its first use, after `agility::choose` set it in `main`.
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:d3d12.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    replacements();
}

/// A replacement's stage names and dxc's target profiles.
const STAGES: [(&str, &str); 4] = [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")];

/// The target profile of a file named `<16 hex>.<stage>` (without its
/// extension); `None` for any other name.
fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

/// Whether a replacement traces rays: it has a `.views` file that names the structures.
fn traces(source: &Path) -> bool {
    source.with_extension("views").is_file()
}

/// Whether a replacement is another program in the folder without rays: it traces, or it asks for `POTATO_NO_RAYS`
/// (the two that write the bounced light, which add soft light indoors there).
fn differs_without_rays(source: &Path) -> bool {
    traces(source) || std::fs::read_to_string(source).is_ok_and(|text| text.contains("POTATO_NO_RAYS"))
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Walks `dir` for the shaders' inputs: a rerun line for every file the
/// compile reads (sources, includes, and the `.views`/`.interface` copies),
/// and the newest include's modification time, since every `.hlsl` output
/// depends on any include.
fn shader_inputs(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            shader_inputs(&path, newest);
            continue;
        }
        let Some(kind) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if !matches!(kind, "hlsl" | "hlsli" | "h" | "views" | "interface") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        if matches!(kind, "hlsli" | "h") {
            *newest = (*newest).max(modified(&path));
        }
    }
}

/// The compiler: a file's path wherever one can be told, so that it is
/// watched (`replacements`) and the file watched is the file run.
fn dxc() -> PathBuf {
    let named = std::env::var_os("DXC").filter(|d| !d.is_empty());
    if let Some(named) = &named
        && !dxc_path::is_bare(named)
    {
        return named.into();
    }
    if cfg!(windows) && named.is_none() {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("dxc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    // A bare name (`DXC=dxc`, or no `DXC` and no Windows Kits) is looked for
    // on the path here, not left to the system when dxc is started: cargo
    // watches files, so only a file found now can be watched, and a path
    // that changes gives another one.
    println!("cargo:rerun-if-env-changed=PATH");
    println!("cargo:rerun-if-env-changed=PATHEXT");
    let name = named.unwrap_or_else(|| "dxc".into());
    let path = std::env::var_os("PATH").unwrap_or_default();
    let pathext = cfg!(windows).then(|| std::env::var("PATHEXT").unwrap_or_default());
    dxc_path::on_path(&name, &path, pathext.as_deref(), Path::is_file).unwrap_or_else(|| name.into())
}

/// The folder, beside `shader-replace`, of the same replacements for cards without ray tracing: those that trace
/// are compiled with a ray that never hits (`shaders/replace/no_rays.hlsli`), the others are copies.
/// (Written for Potato, 2026-12-25.)
const NO_RAYS: &str = "shader-replace-no-rays";

/// One file compiled; written beside the output and renamed, so a reader
/// never sees half a file, and on failure the old output stays.
fn compile(
    dxc: &Path,
    from: &Path,
    to: &Path,
    profile: &str,
    heap_size: Option<u32>,
    opt_flag: &str,
    defines: &[&str],
    rt_counts: bool,
    native_f16_io: bool,
) -> Result<(), String> {
    let part = to.with_extension("dxil.part");
    let mut command = Command::new(dxc);
    command.args([
        "-nologo",
        "-T",
        profile,
        "-E",
        "main",
        "-HV",
        "2021",
        "-enable-16bit-types",
        opt_flag,
        "-Qstrip_reflect",
        "-Qstrip_debug",
    ]);
    if let Some(size) = heap_size {
        // No -validator-version pin: dxc 1.8 (the current Windows SDK) rejects
        // 1.9, and the DXIL it emits is what every existing replacement uses.
        command.arg(format!("-DLARP_VIEW_HEAP_SIZE={size}u"));
    }
    if rt_counts {
        command.arg("-DLARP_RT_COUNTS=1");
    }
    if native_f16_io {
        command.arg("-DLARP_NATIVE_F16_IO=1");
    }
    for def in defines {
        if *def != "-DLARP_RT_COUNTS=1" {
            command.arg(def);
        }
    }
    // For the folder without rays the source is read behind `no_rays.hlsli`, by a file that names both.
    let mut behind = None;
    if to.components().any(|c| c.as_os_str() == NO_RAYS) {
        let file = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join(format!(
            "no-rays-{}-{}",
            heap_size.unwrap_or(0),
            from.file_name().and_then(|n| n.to_str()).unwrap_or_default()
        ));
        let text = format!("#include \"no_rays.hlsli\"\n#include \"{}\"\n", from.file_name().and_then(|n| n.to_str()).unwrap_or_default());
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
        command.arg("-I").arg(from.parent().unwrap_or(from));
        behind = Some(file);
    }
    let run = command
        .arg(behind.as_deref().unwrap_or(from))
        .arg("-Fo")
        .arg(&part)
        .output()
        .map_err(|e| format!("dxc ({}) did not start: {e}; name the compiler in DXC", dxc.display()))?;
    if !run.status.success() {
        return Err(format!("{}:\n{}", from.display(), String::from_utf8_lossy(&run.stderr)));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

/// How many dxc runs go at once. Large sources need no serial pass: dxc peaks
/// near 260 MB on the largest (3 MiB) source and near 110 MB on
/// `191ecaed66eea3b1`, so the default four workers stay near 1 GB. (#249 is the
/// driver's compiler at runtime, not dxc.)
fn parallel_jobs() -> usize {
    if let Ok(val) = std::env::var("LARP_DXC_JOBS")
        && let Ok(n) = val.trim().parse::<usize>()
    {
        return n.clamp(1, 16);
    }
    std::thread::available_parallelism().map_or(2, |n| n.get().min(4))
}

fn replacements() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let shaders = repo.join("shaders");
    let sources = shaders.join("replace");
    let out = repo.join("target").join("shader-replace");
    // The dxc defines the outputs were compiled with, in a file beside the output folder (that
    // folder is packaged whole): another set (a diagnostics build after a plain one, or the other
    // way) compiles every replacement again.
    let stamp = out.with_extension("defines");
    let defines = shader_defines::defines(std::env::var_os("CARGO_FEATURE_DIAGNOSTICS").is_some());
    let defines_stamp = shader_defines::stamp(&defines);
    let previous = std::fs::read_to_string(&stamp).ok();
    let same_defines = shader_defines::same(&defines, previous.as_deref());
    if !same_defines {
        let _ = std::fs::remove_file(&stamp);
    }
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", out.display());
    println!("cargo:rerun-if-changed={}", stamp.display());
    println!("cargo:rerun-if-env-changed=DXC");
    println!("cargo:rerun-if-env-changed=LARP_DXC_JOBS");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_DIAGNOSTICS");
    // The compiler is an input too: a newer dxc can emit different DXIL, and
    // an output kept from the old one would never be rebuilt. The compiler's
    // file is watched (`dxc` finds the one a bare name has on the path, and
    // watches `PATH` then); `DXC` itself is watched above. One that is no
    // file cannot be watched: say so, since its outputs are not rebuilt when
    // it is replaced.
    let compiler = dxc();
    if compiler.is_file() {
        println!("cargo:rerun-if-changed={}", compiler.display());
    } else {
        println!(
            "cargo:warning=dxc ({}) is not a file found by DXC, the Windows Kits or PATH: the compiler is not \
             cache-tracked, so replacing it does not rebuild target/shader-replace; name its file in DXC",
            compiler.display()
        );
    }
    let mut files = source_files(&sources).unwrap_or_else(|e| {
        panic!(
            "{e}; include `shaders/replace` (also in sparse checkouts); refusing incomplete build"
        )
    });
    // `source_files` lists one directory: a subdirectory under it would be
    // skipped without a word, so refuse it instead of building a smaller set.
    for path in &files {
        if path.is_dir() {
            panic!(
                "{}: subdirectories under shaders/replace are not compiled; move its files up",
                path.display()
            );
        }
    }
    files.sort();
    std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    let mut include = None;
    shader_inputs(&shaders, &mut include);
    // The compiler and build script are inputs like an include: an output older
    // than either is rebuilt, so a dxc or compile-flag update does not keep stale DXIL.
    if compiler.is_file() {
        include = include.max(modified(&compiler));
    }
    include = include.max(modified(&Path::new(env!("CARGO_MANIFEST_DIR")).join("build.rs")));
    let mut failed: Vec<String> = Vec::new();
    let mut jobs: Vec<(&Path, PathBuf, &'static str, Option<u32>, &'static str, bool, bool)> = Vec::new();
    for path in &files {
        let (Some(name), Some(kind)) =
            (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "views" | "interface") {
            continue;
        }
        let Some(profile) = profile(name) else {
            failed.push(format!("{}: not named <16 hex digits>.<compute|pixel|vertex|mesh>.{kind}", path.display()));
            continue;
        };
        let from = modified(path);
        if kind != "hlsl" {
            // A `.views`/`.interface` is data for the `.hlsl` of the same
            // name (the stem): one without it would be copied for nothing.
            let source = sources.join(format!("{name}.hlsl"));
            if !source.is_file() {
                failed.push(format!(
                    "{}: no source named {}",
                    path.display(),
                    source.display()
                ));
                continue;
            }
            let to = out.join(format!("{name}.{kind}"));
            if modified(&to) < from
                && let Err(e) = std::fs::copy(path, &to)
            {
                failed.push(format!("{}: {e}", to.display()));
            }
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let uses_layout = source.lines().any(|line| {
            line.trim_start().starts_with("#include") && line.contains("view_heap_layout.hlsli")
        });
        let uses_rt_counts = shader_sources::mentions(&source, &sources, "LARP_RT_COUNTS", &mut |include| {
            std::fs::read_to_string(include).ok()
        });
        let uses_native_f16_io = source.contains("LARP_NATIVE_F16_IO");
        let needs_nvidia_od = name == "191ecaed66eea3b1.compute";
        let counted = out.join("rt-counts");
        let variants: Vec<(PathBuf, Option<u32>, &str, bool)> = [
            (out.clone(), uses_layout.then_some(1_000_000), "-O3", false),
        ]
        .into_iter()
        .chain(uses_layout.then(|| (out.join("heap-2097152"), Some(2_097_152), "-O3", false)))
        .chain(needs_nvidia_od.then(|| (out.join("nvidia-od"), uses_layout.then_some(1_000_000), "-Od", false)))
        .chain((needs_nvidia_od && uses_layout).then(|| {
            (out.join("nvidia-od").join("heap-2097152"), Some(2_097_152), "-Od", false)
        }))
        .chain(differs_without_rays(path).then(|| (out.with_file_name(NO_RAYS), uses_layout.then_some(1_000_000), "-O3", false)))
        .chain((differs_without_rays(path) && uses_layout).then(|| (out.with_file_name(NO_RAYS).join("heap-2097152"), Some(2_097_152), "-O3", false)))
        .chain(uses_rt_counts.then(|| (counted.clone(), uses_layout.then_some(1_000_000), "-O3", true)))
        .chain((uses_rt_counts && uses_layout).then(|| (counted.join("heap-2097152"), Some(2_097_152), "-O3", true)))
        .collect();
        for (dir, heap_size, opt_flag, rt_counts) in variants {
            std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            let to = dir.join(format!("{name}.dxil"));
            if same_defines && modified(&to).is_some_and(|made| Some(made) >= from && Some(made) >= include) {
                continue;
            }
            jobs.push((path.as_path(), to, profile, heap_size, opt_flag, rt_counts, uses_native_f16_io));
        }
    }
    if !jobs.is_empty() {
        // Every job runs in the pool (see `parallel_jobs`), largest first, so
        // the longest compiles never start last and run alone.
        jobs.sort_by_cached_key(|(from, ..)| std::cmp::Reverse(std::fs::metadata(from).map_or(0, |m| m.len())));
        let workers = parallel_jobs().min(jobs.len());
        let next = AtomicUsize::new(0);
        let compile_failed = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&(from, ref to, profile, heap_size, opt_flag, rt_counts, native_f16_io)) = jobs.get(index) else {
                            break;
                        };
                        if let Err(e) = compile(&compiler, from, to, profile, heap_size, opt_flag, &defines, rt_counts, native_f16_io) {
                            compile_failed.lock().unwrap().push((index, e));
                        }
                    }
                });
            }
        });
        let mut compile_failed = compile_failed.into_inner().unwrap();
        compile_failed.sort_by_key(|(index, _)| *index);
        failed.extend(compile_failed.into_iter().map(|(_, e)| e));
    }
    assert!(failed.is_empty(), "replacement shaders:\n{}", failed.join("\n"));
    for sub in ["", "heap-2097152", "nvidia-od", "nvidia-od/heap-2097152"] {
        let to = out.with_file_name(NO_RAYS).join(sub);
        for from in std::fs::read_dir(out.join(sub)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()) {
            let name = from.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            let stem = name.rsplit_once('.').map_or(name, |n| n.0);
            let kind = name.rsplit('.').next().unwrap_or_default();
            // The views name structures, which nothing reads there.
            if kind == "views" || kind == "dxil" && differs_without_rays(&sources.join(format!("{stem}.hlsl"))) || modified(&to.join(name)) >= modified(&from) {
                continue;
            }
            std::fs::create_dir_all(&to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
            std::fs::copy(&from, to.join(name)).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
        }
    }
    if !same_defines {
        std::fs::write(&stamp, &defines_stamp)
            .unwrap_or_else(|e| panic!("{}: {e}", stamp.display()));
    }
}
