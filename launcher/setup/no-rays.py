# no-rays.py <shader-replace> <no-rays as compiled> <out>: the replacement shaders for the mode without ray tracing.
# Only the programs that trace rays (those with a .views file) and those with lines of their own for this mode (POTATO_NO_RAYS:
# soft light, clean floors and glass, less haze indoors) are taken from the folder compiled behind no_rays.hlsli.
# All others are the ones every other mode uses, in every variant: compiled a second time from the same sources they gave
# black squares on lit walls (seen 2026-12-25), and there is nothing in them to change for this mode.
import pathlib, shutil, sys
full, bare, out = map(pathlib.Path, sys.argv[1:4])
if out.exists(): sys.exit(f'{out} is there already')
rays = {p.name[:-len('.views')] for p in full.glob('*.views')}
if not rays: sys.exit('no program traces rays: wrong folder?')
own = set('0184869d6e47e5fa 1cd9bc634417a981 21e71a8255a23fba 2dc364df5d3278b8 48e74d16cbfa45e3 78a7a69c077ecfdc 7fb750dd116507fe 940c2635dc1312f4'.split())
if own - {p.name.split('.')[0] for p in bare.iterdir()}: sys.exit('a program of this mode is missing')
n = {'the same': 0, 'without rays': 0}
for p in sorted(full.rglob('*')):
    r = p.relative_to(full)
    if not p.is_file() or 'rt-counts' in r.parts or p.suffix == '.views': continue
    stem = p.name.rsplit('.', 1)[0]; traces = stem in rays or stem.split('.')[0] in own; src = bare / r if traces else p
    if not src.is_file(): sys.exit(f'missing: {src}')
    (out / r).parent.mkdir(parents=True, exist_ok=True); shutil.copy2(src, out / r); n['without rays' if traces else 'the same'] += 1
print(n, len(rays), 'programs trace rays')
