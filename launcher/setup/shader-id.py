# shader-id.py <engine sources> <engine folder>: writes <engine folder>/shaders.id
# One name for everything the prepared shaders follow from: the translator, the pipeline code (the list is the one in
# crates/larp-gpu/src/pipeline/manifest.rs, pipeline_sources_digest), the replacement shaders and Microsoft's D3D12 file.
# The launcher asks for shaders to be prepared again only when this name changes, not at every new version.
import hashlib, pathlib, sys
src, eng = map(pathlib.Path, sys.argv[1:3]); gpu = src / 'crates/larp-gpu/src'; files = []
for root in (src / 'crates/larp-shader/src', eng / 'shader-replace', eng / 'shader-replace-no-rays'):
    found = [(p.relative_to(root.parent).as_posix(), p) for p in root.rglob('*') if p.is_file() and 'rt-counts' not in p.parts]
    if not found: sys.exit(f'nothing in {root}')
    files += found
files += [(n, gpu / n) for n in 'shader_cache.rs shader_replace.rs pipeline.rs pipeline/host.rs pipeline/blobs.rs pipeline/samplers.rs resource.rs'.split()] + [('D3D12Core.dll', eng / 'D3D12/D3D12Core.dll')]
h = hashlib.sha256()
for name, p in sorted(files): h.update(name.encode() + b'\0' + hashlib.sha256(p.read_bytes()).digest())
(eng / 'shaders.id').write_text(h.hexdigest()[:32]); print(h.hexdigest()[:32], len(files), 'files')
