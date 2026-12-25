# Changes made for Potato

This is a modified version of AMER v6.0.3 (https://github.com/MorizBrasco/amer),
itself based on larp. It is not an official build and is not supported by their
authors. The original copyright notices, LICENSE, NOTICE and CREDITS.md are kept.
The whole program stays under the GNU General Public License, version 3 or later.

Changes, December 2026, made for a laptop with a 4 GB graphics card (RTX 3050):

- 2026-12-24, frame generation, `dlssfg.rs`, `shown.rs` (new): each picture is
  sent early by the time the card was measured to need, so generated and drawn
  pictures reach the screen at even steps on a busy card (`LARP_FG_EVEN=0`: off).
- 2026-12-24, frame generation, `ticks.rs` (new), `reflex.rs`: with frame
  generation on, the game's steps start at even times instead of in pairs
  (`LARP_FG_EVEN_TICKS=0`: off). `xefg.rs`: also with Intel's XeSS.
- 2026-12-24, `reflex.rs`: Reflex stays on with Intel's XeSS frame generation
  (`LARP_REFLEX_WITH_XEFG=0`: paused, as in AMER), so that the driver's own low
  latency mode does not hold back each of its presents.
- 2026-12-24, `settings/draw.rs`, `apps/larp/src/run.rs`: the menu shows a
  PlayStation pad's marks where the game does.
- 2026-12-24, measuring only, `xefgshown.rs` (new): with `LARP_CARD_TIMES=1`,
  when the pictures of XeSS frame generation reach the screen.
- 2026-12-24, card memory, `residency.rs`, `resource.rs`: on a card of 4 GB the
  second copies of shadow maps, mostly unused, rank lowest for staying on the
  card (`LARP_TWINS_LOW=0`: as before).
- 2026-12-24, measuring only, `cardzones.rs`, `cardmem.rs`, `hostmem.rs`,
  `placedrt.rs`: with `LARP_CARD_TIMES=1`, time by class of work, memory by
  object, spacing of pictures and game steps; `LARP_CARD_COPIES_PCT` and
  `LARP_CARD_BALLAST_MB` for tests of card memory.
- 2026-12-24, look, `overlay.rs`, `overlay/pen.rs`, `overlay/panels_paint.rs`,
  `overlay/painted.rs`, `overlay/perf.rs`, `settings/draw.rs`, `look.rs`,
  `menu.rs`, `extra.rs`, `locales/`: Potato's own start screen, performance panel
  and F10 menu, with "Restart game" and "Quit game" (`LARP_RESTART_FILE`), its
  own icon, version information and window title. No names of other programs are
  shown on screen; they are in NOTICE, CREDITS.md and this file.
- 2026-12-24, rain, `rainfix.rs` (new), `apps/larp/src/hooks.rs`: weather types
  that ask for rain but have none get it from one that has. The places in the
  game's weather table were learned from VODKA 0.9.2
  (https://github.com/skuza-oss/vodka, GPL-3.0); the code was written for Potato.
- 2026-12-24, smoothness, `background.rs` (new): while the game plays, the
  graphics driver's own work on shaders keeps to one core of the processor
  (`LARP_BACKGROUND_LIMIT=0`: as before).
- 2026-12-25, smoothness, `mips.rs`, `keptagain.rs`: a card of 4 GB keeps up to
  96 MB of just-used textures although it is over its budget, so that turning
  round does not read them all again (`LARP_KEPT_FLOOR_MB=0`: as before).
- 2026-12-25, smoothness, `pipeline/make.rs`, `pipeline/manifest.rs`: from one
  minute after the world has loaded, a draw whose pipeline is not made yet is
  left out until it is, where the whole picture stood still before
  (`LARP_PLAY_LEAVES_OUT=0`: as before).
- 2026-12-24, tests only, `modules/gameinput/script.rs`: keys, clicks and "now"
  steps for a scripted controller (`LARP_INPUT_SCRIPT`).

Two ready-made programs are used beside this one, in private copies:
`engines/fast/lite/larp.exe` (AMER's own build without ray tracing) and
`engines/stable/larp.exe` (VODKA 0.9.2). `source/tools/name-engines.py` changed
their on-screen names, version information and icon on 2026-12-24 and nothing
else; the unchanged originals are beside them. Their licences are in `licences/`.
- 2026-12-25, heavy scenes, `crates/larp-hle/src/guard.rs` (new), `population.rs`,
  `settings.rs`, `rainfix.rs`: below `LARP_FLOOR_FPS` far and small things are
  thinned step by step and given back later; in a cutscene the game gets its own
  object distance, crowd and traffic back (`LARP_CUTSCENE_FULL=0`: not).
- 2026-12-25, heavy scenes, `guard.rs`: from its second step the guard also asks
  for the cheaper shadows of particles, grass and see-through things, and from the
  third for cheaper decals and water.
- 2026-12-25, no ray tracing, `sites.rs`, `shader.rs`, `rayquery.rs`, `rt.rs`,
  `host.rs`, `pipeline/host.rs`, `shader_cache.rs`, `shader_replace.rs`: with
  `LARP_RT_OFF=1`, and by itself on a card without DirectX ray tracing 1.1, every
  ray misses and no ray-tracing structure is built.
  `build.rs`, `shaders/replace/no_rays.hlsli` (new): the replacement shaders are
  also built with rays that never hit, into `shader-replace-no-rays`.
- 2026-12-25, first start, `pipeline/make.rs`, `pipeline/precompile.rs`: with
  `LARP_ONLY_DRAWN=1` only the graphics pipelines that play draws with are made
  ahead, about a tenth of those the game creates.
- 2026-12-25, the world map, `dlssfg.rs`: the wait for the card before each game
  tick is left out while XeSS makes no pictures, as on the map and in menus.
- 2026-12-25, heavy scenes, `guard.rs`, `larp-game/src/hooks.rs`, `list.rs`, `apps/larp/src/hooks.rs`:
  two more steps, and each step brings the distances nearer at which people and cars change to
  their simpler models (`LARP_GUARD_MODELS=0`: not); the last two leave out more tiny things and
  use the simplest trees. The guard keeps its step on the world map and
  in menus, and steps in sooner.
- 2026-12-25, release builds, `crates/larp-core/src/policy.rs`: the builder's folder is no longer
  written into the program.
- 2026-12-25, crash in NVIDIA's driver (0xC0000409 in nvwgf2umx.dll), `background.rs`: the driver's
  threads that compile shaders again finish their work while the game loads and in menus, and rest
  while a world is played, so no shader is replaced while a list uses it (`LARP_BACKGROUND_LIMIT=0`: not).
