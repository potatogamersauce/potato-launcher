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
- 2026-12-25, the same crash, `background.rs`: from the first world on they rest until the game stops
  drawing, also in menus, on the map and where little is drawn. They are also held between two jobs:
  with a long queue they went on through the world, a core busy all the time.
- 2026-12-25, heavy scenes, `guard.rs`: people, cars and far things come back at a fifth above the
  frame rate asked for, not a third, which a small card did not reach again after one heavy scene.
- 2026-12-25, long sessions, `pipeline/make.rs`: the release of pipelines not used for long
  (`LARP_PSO_LRU=1`) passes over those made ahead and never drawn with.
- 2026-12-25, look, `pipeline/make.rs`, `pipeline/precompile.rs`: the 260 pipelines of
  the game's tiled lighting are always made ahead, kept and waited for. Left out until
  they were made, they left black squares on the screen, mostly in cutscenes.
- 2026-12-25, look, `crates/larp-hle/src/guard.rs`, `apps/larp/src/hooks.rs`: trees are
  left alone, by the guard and by `LARP_TIER_A_TUNE` (`LARP_TREES_NEAR=1`: as before).
- 2026-12-25, shadows, `guard.rs`: the guard leaves see-through shadows and the light through
  leaves alone: without them palms threw large solid shadows that came and went with the frame rate.
- 2026-12-25, `crates/larp-hle/src/settings/share.rs`: the exported file has Potato's name.
- 2026-12-25, empty streets, `guard.rs`, `population.rs`: the guard leaves at least six in ten
  people and half the cars (it was a fifth of both, and stayed there for whoever always plays below
  the frame rate asked for), and the crowd setting counts once: the title multiplies its number by
  its density, so 40 % on both had been 16 %.
- 2026-12-25, crash records, `background.rs`: when a part of the game tells Windows to keep no
  record of a crash, that is undone, so the launcher can name the file it happened in.
- 2026-12-25, crash 0xC0000409 in NVIDIA's driver, `background.rs`,
  `pipeline/make.rs`: the driver's threads that make shaders again rest from
  before the title is let go, not from the first world on: a crash record showed a
  replaced shader in use long after they had come to rest.
- 2026-12-25, no ray tracing, `launcher/setup/no-rays.py`: only the 64 replacement
  shaders that trace rays are taken from `shader-replace-no-rays` as built; the
  others are the ones of `shader-replace`. Built behind `no_rays.hlsli` they gave
  black squares and dark ground under lamps.
- 2026-12-25, look, `crates/larp-hle/src/screenfx.rs`, `settings.rs`, `look.rs`, `crates/larp-game/src/settings.rs`:
  the option "Light glow" (`light_glow`, `LARP_LIGHT_GLOW`): the strength of the game's bloom, 35 % of its
  own unless the player chooses another.
- 2026-12-25, look, `crates/larp-hle/src/modules/lifecycle.rs`: the game's window gets the icon also when it is
  made unseen, which it always is; `crates/larp-gpu/assets/potato-128.rgba`: the new logo.
- 2026-12-25, look, `shaders/replace/prop_foliage_gbuffer.hlsli`, `crates/larp-shader/src/emit/by_hash/code.rs`:
  trees no longer flicker. While a tree goes from one level of detail to the next the title draws both, thinned
  over two unrelated patterns, so that up to a quarter of the crown was in neither. Each level now stays whole
  until the other one is.
- 2026-12-25, keyboard and mouse, `gameinput/mouse.rs`, `docs/controls.example.ini`: moving the mouse turns the
  camera with no key held, and the keys follow the usual PC layout. A file the player never changed takes the new
  layout; the pad's buttons are untouched.
- 2026-12-25, button pictures, `crates/larp-game/src/prompts/hook.rs`, `gameinput.rs`, `gameinput/playstation.rs`,
  `apps/larp/src/run.rs`: they follow what the player used last: keys, an Xbox pad or a PlayStation pad (also behind a
  remapper). `LARP_PROMPTS=xbox` and `playstation` now choose how a pad looks; `keys` always shows keys.
- 2026-12-25, frame generation, `dlssfg.rs`: where DLSS was chosen but the card or driver has none, FSR generates
  instead of nothing, and the menu says so.
- 2026-12-26, icons, `crates/larp-game/src/prompts/switch.rs` (new): the button pictures change while the game runs.
- 2026-12-26, keyboard, `gameinput/mouse.rs`: keys for the headlights (H) and the first-person view (V);
  `gameinput/script.rs`: the `look` command of input scripts (tests).
- 2026-12-26, textures, `pager.rs`: cards from 8 GB on start with a larger pool for streamed textures, and it also
  grows while it is nearly full and the card has room, not only once a load was refused.
- 2026-12-26, look, `barriers.rs`: bright blue specks and outlines on swamps and rivers. A texture the title discards on
  its way to unordered access kept what the memory held before; it is cleared now.
- 2026-12-26, shadows, `pipeline/host.rs`, `pipeline/make.rs`: a pipeline the driver refuses is asked for again, with
  growing pauses. It was left out for the whole session: without the one that draws the sun's shadows, everything near
  the player was in one shadow that moved along.
- 2026-12-26, DualSense, `gameinput/sdl.rs`, `gameinput/playstation.rs`: SDL leaves Sony's pads to the engine's own
  reader, which alone sends trigger effects and the light bar (`LARP_DUALSENSE=0`: as before).
- 2026-12-26, minigames, `crates/larp-hle/src/scriptstick.rs` (new), `gameinput/mouse.rs`: the mouse is the right stick
  while a script of the title asks for that stick, with no key held (`LARP_MOUSE_STICK=0`: off).
- 2026-12-26, crash, `background.rs`, `pipeline/manifest.rs`: NVIDIA's driver compiles no shader a second time from the moment
  the device is made. It did so while the world loaded, and the finished second versions were put in place at their first use,
  on several recording threads at once: `0xC0000409` in `nvwgf2umx.dll` (`LARP_BACKGROUND_REST=play`: as before).
- 2026-12-26, crash, `crates/larp-gpu/src/pipeset.rs` (new) and every place that gives a list its pipeline: one thread at a
  time does so with NVIDIA's driver, and none during a present. The driver keeps the compiled versions of its shaders in a list
  that the recording threads change in that call, while a present throws old ones away (`0xC0000005`, `0xC0000409`;
  `LARP_SET_IN_TURN=0`: as before). `driverheap.rs` (new, `LARP_DRIVER_HEAP=check`): finds memory the driver uses after freeing it.
- 2026-12-26, cards without ray tracing, `shaders/replace/no_rays.hlsli`, `2dc364df5d3278b8`, `940c2635dc1312f4`,
  `apps/larp/build.rs`: soft light indoors, where every ray misses and rooms were black. Only in the folder without rays.
- 2026-12-26, cards without ray tracing, `apps/larp/src/main.rs`: `LARP_SOFTWARE_RT=auto`, `on` and `off`.
- 2026-12-26, cards without ray tracing, `deferred_lighting_common.hlsli`, `21e71a82`, `48e74d16`, `7fb750dd`: reflections
  indoors are no brighter than the room (they showed the sky: white floors and walls); `0184869d6e47e5fa`: less haze there.
- 2026-12-26, minigames, `scriptstick.rs`: also breaking into a car and looking at a thing held in the hand.
- 2026-12-26, frame rate, `residency.rs`, `resource.rs`, `barriers.rs`, `frame.rs`: the change of 2026-12-24 is taken back.
  The second copies of shadow maps (314, 160 MB) leave the card first only while unused for 600 frames, and come back at
  their next use. Before, on 4 GB, the system moved those in use too once the map was opened or a mission began: seven
  copies a frame over the bus took 43 ms, and 19 frames a second became 11 for the rest of the run (20 now).
- 2026-12-26, frame rate, `residency.rs`, `host.rs`: textures and buffers that shaders write rank first for staying on the
  card, as render targets do. In a mission on 4 GB one of them in the PC's memory cost 57 ms a frame: 7 frames a second,
  16 now.
- 2026-12-26, card memory, `rt.rs`, `present_queue.rs`: ray-tracing buffers and the present's picture rank first for staying on the card.
- 2026-12-26, full screen, `host.rs`: while the window is borderless full screen it always covers its monitor. The title
  resized it to the picture's size afterwards, so with a picture smaller than the monitor the game sat in a corner of the desktop.
- 2026-12-26, names, `host.rs`, `overlay/panels_paint.rs`, `settings/draw.rs`, `lifecycle.rs`: window title, loading screen, menu
  and panel show Potato and its version instead of the title's name.
- 2026-12-26, prepared shaders, `shader_cache.rs`: a comment of the translator was reworded; kept translations stay valid.
- 2026-12-26, flicker, `sharpen.rs`, `fsr.rs`, `dlssfg.rs`: with frame generation the sharpening goes down to half while the view
  moves fast. Generated frames cannot keep the grain it makes, so leaves changed between grainy and smooth while turning
  (`LARP_SHARPEN_MOVING=100`: as before).
- 2026-12-26, OptiScaler, `apps/larp/src/mods.rs`: `LARP_OPTISCALER=1` loads OptiScaler from a folder of its own before Direct3D
  (`optiscaler\` beside the program, or `LARP_OPTISCALER_PATH`). Off unless asked for; not part of this program.
- 2026-12-26, minigames, `gameinput/mouse.rs`: a test that the mouse stick, keys and mouse buttons work in the same moment.
- 2026-12-26, input, `gameinput/taps.rs`: a short press is kept for 300 ms until the title has read it (100 ms before). At a slow
  frame it was dropped and the button seemed not to work.
- 2026-12-26, aim assist, `aimassist.rs` (new), `gameinput.rs`, `apps/larp/src/run.rs`: off with keyboard and mouse, the title's
  own with a pad, following what is in hand (`LARP_AIM_ASSIST`). A pad takes over from the mouse with a button, a trigger or a
  clear push of a stick, not with a stick that rests off its middle.
- 2026-12-26, a frame's way, `crates/larp-gpu/src/lag.rs` (new), `reflex.rs`, `xefg.rs`: with `LARP_CARD_TIMES` the log says how
  long a frame takes from reading the buttons to the card's end, and where.
- 2026-12-26, PC memory, `crates/larp-gpu/src/settle.rs` (new): the process held 14 GB and used 2. While the PC is short of
  memory, idle pages leave the working set in steps of 2 MB (`LARP_MEMORY_SETTLE=off`: as before).
- 2026-12-26, look, `screenfx.rs`: "Light glow" also weakens the lens flares: with the glow at 35 % every lamp still threw
  star-shaped rays and coloured ghosts at their full strength, which made clubs look overexposed.
- 2026-12-26, missing models, `pager.rs`: a title that is refused memory for streamed models and textures gets more, up to
  1 GB over the budget set for the card, and gives it back when calm (`LARP_STREAM_RELIEF=0`: not). A budget set at launch
  never moved: after 17 minutes on 4 GB up to 9,234 requests a minute were refused.
- 2026-12-27, flicker while driving, `sharpen.rs`: while the view moves, NVIDIA Image Scaling no longer takes a pixel past the
  darkest and brightest of its neighbourhood. It made single grains of the road brighter, other ones in every frame, which
  crawled in a moving car's shadow. The sharpening goes down to half while moving without frame generation too. A still picture is sharpened as before.
- 2026-12-27, frame generation, `mvfg.hlsl`, `mvfg.rs`: MVFG fills pinholes, takes the frame that shows the background where
  neither frame has the generated place, and keeps still shadows whole: cars left a second wheel and pieces beside them.
  `LARP_MVFG_OFF=nopin,nonone` leaves the first two out. From 3x on MVFG takes over from a generator that makes only 2x.
  For XeSS that needs `LARP_XESS_FG=off` from the launcher (`xefg.rs`), since its swap chain is chosen at the start.
- 2026-12-27, look, `farblur.rs` (new), settings: "Distance blur" softens what is far away (`LARP_DISTANCE_BLUR`, 0 to 3).
- 2026-12-27, settings, `guard.rs`, `settings.rs`, `settings/menu.rs`, `apps/larp/src/hooks.rs`: the heavy scene guard leaves the
  options the player chose by hand alone (`LARP_OWN_CHOICES`, a list of option names, and what is changed in the menu).
- 2026-12-27, look, `sharpen.rs`: NVIDIA Image Scaling takes lone dark and bright dots of DLSS's picture away and never goes past
  a pixel's neighbourhood, still or moving (`LARP_DESPECKLE`, 0 to 100). They were what looked like grain.
- 2026-12-27, controls, `scriptstick.rs`, `gameinput/mouse.rs`: move keys pressed together are a stick in the corner, and the mouse is the
  right stick while a minigame's script reads it.
- 2026-12-27, button pictures, `prompts.rs`, `prompts/switch.rs`, `apps/larp/src/run.rs`: the game starts with key pictures unless the last
  one ended on a controller that is still there; a fourth set names the keys at the wheel; right stick prompts show a mouse. The look for
  new pictures in memory pauses between pieces.
- 2026-12-27, light without rays, `roomlight.rs` (new), `draw.rs`: with `LARP_RT_OFF=1` only, the sky's light no longer fills rooms: the
  screen probes' light, the air and missed reflections are held to what is seen around them, and a soft bounced light is added
  (`LARP_ROOM_LIGHT`). After AURA (nogueiraaaabb/aura), Larp-Fall (Fall3D2/Larp-Fall) and Victory's `ambient.rs`; GPL-3.0.
- 2026-12-27, look, `farblur.rs`: "Distance haze", a thin haze over what is far away (`LARP_DISTANCE_HAZE`, 0 to 3).
- 2026-12-27, performance panel, `overlay/perf.rs`, `overlay/panels_paint.rs`, `overlay/sensors.rs` (new), `cardmem.rs`: card memory by
  what uses it, ray tracing included, temperature, clock and power, and a badge that follows the frame generation in use, ANR too.
- 2026-12-27, sizes, `hud_layout.rs`, `planes.rs`, `larp-core`, settings: 16:10 and more sizes, the interface kept at 16:9 in the middle.
- 2026-12-27, frame generation, `xefg.rs`: XeSS can be switched off while playing.
- 2026-12-27, controller, `haptics.rs`, settings: "DualSense speaker" also plays the `PadHaptics` submix on the pad's speaker, without the
  rumble (`LARP_DS_SPEAKER`, 0 to 100, off by default).
- 2026-12-27, card choice, `host.rs`: a card with mesh shaders comes first, then one of its own before graphics built into the processor.
- 2026-12-27, driver resets, `residency.rs`: a resting shadow map copy that finds no room in the card's memory is asked for again until
  it is there; `host.rs`: `LARP_FAULT_ADDRESS` names what the card reached for; `livequads.rs` (new), `nvapi.rs`: `LARP_NO_LIVE_QUADS`
  for AMD, after larp's builds for AMD.
- 2026-12-27, missions, `rainfix.rs`, `guard.rs`, `larp-game/src/hooks.rs`: the byte taken for "a cutscene plays" stays set through
  whole missions, so the heavy scene guard was off and distances and crowd were whole in all of them. A cutscene is now that byte and
  another camera than the player's drawing the picture.
- 2026-12-27, trees, `guard.rs`, `settings.rs`: the heavy scene guard no longer shortens `object_detail_distance` (0.5 became 0.25, and a
  palm at the roadside was still dissolving from its far stand-in into the tree), and hides no things above 2 pixels.
- 2026-12-28, controls, `vehicle.rs`: a wheelchair, told by the title's own tag,
  has the controls of walking: aim and shoot, not gas and brake. As in VODKA and
  Vodka Continued (GPL-3.0).
- 2026-12-28, controls, `minigame.rs` (new), `mouse.rs`: minigames are told from
  the title's own table of controls; the mouse is the right stick there, the move
  keys the left one, and the safe drill's triggers follow how long a mouse button
  is held (`LARP_MOUSE_STICK=0`: as before). The table's layout and the drill's
  marks are from Vodka Continued (GPL-3.0).
- 2026-12-28, controls, `vehicle.rs`: with the keyboard and mouse in hand the camera
  no longer turns back behind a vehicle by itself; with a controller it does as
  before. Told by the device used last. Aircraft keep the game's camera.
- 2026-12-28, look, `guard.rs`: the heavy scene guard no longer brings grass and small
  things nearer, and people and cars keep their models to at least seven tenths of their
  distance (a third before). A card that always plays below the floor stood at the last
  step for hours, and all of it came up right before the car. `LARP_GUARD_NEAR=1`: as before.
- 2026-12-28, look, `farblur.rs`: no more dark blocks that flicker at skylines, wires and
  tree tops: how far a pixel is comes from a smooth mean of the small depth picture around
  it, not from single depths that move every frame. All three levels of the blur are lighter.
- 2026-12-28, look, `planes.rs`, `hdr.rs`: a new game filter "OLED", deep darks and full
  colours. It is what is used when none is chosen, but not on a screen that runs in HDR.
- 2026-12-28, look, `prompts/picture.rs` (new), `prompts.rs`, `gfx.rs`: prompts
  show a mouse with the button to press lit or arrows to move it, signs for Space,
  Shift, Enter and Backspace, and direction keys as they lie on the keyboard. From
  Vodka Continued (GPL-3.0; drawings by @xafters, @Lucas_M54 and PengVIn).
- 2026-12-28, textures, `pager.rs`: the memory for streamed textures rises faster
  (128 MB a step, was 32) when a new scene does not fit.
- 2026-12-28, XeSS frame generation, `xefg.rs`, `host.rs`: Intel's swap chain is
  told to keep the interface out of the generated pictures (it ignored the
  picture without it before), and that picture goes through the same filters as
  the finished one (`LARP_XEFG_UI_MODE=none`: as before).
- 2026-12-28, look, `planes.rs`, `settings/look.rs`: no game filter unless one is chosen ("OLED" too); the
  others are stronger, "Noir" is black and white. Far blur and haze are off unless chosen.
- 2026-12-28, frame rate, `frame.rs`, `settings/menu.rs`, larp-game `settings.rs`: caps from 30 to 360 and none.
  A cutscene's own slower pace is kept. The rule is from vodka-continued (GPL-3.0).
- 2026-12-28, stability, `residency.rs`: a depth twin that wakes is not taken off the card first
  (AMER 6.1.4 left the same step out). `LARP_TWIN_WAKE_EVICT=1`: as before.
- 2026-12-28, sound, `firstperson.rs`, `haptics.rs`: the mix dips for about a second after first person is
  left, over the splash of water the title plays there. `LARP_SPLASH_MS=0`: as before. The DualSense speaker
  is at 50 % by default.
- 2026-12-28, window, `lifecycle.rs`: the window opens in the middle of the main screen.
- 2026-12-28, controls, `mouse.rs`, `script.rs`: the key for the horn is named after its nitro too.
- 2026-12-28, streets, `guard.rs`: the heavy scene guard no longer takes people and cars away below its frame
  rate; the streets are as full as the two density settings say. `LARP_GUARD_STREETS=1`: as before.
- 2026-12-28, start screen: a new picture, the Potato hero over the city (`assets/dusk-1040x448.rgb`).
- 2026-12-28, graphics card, `host.rs`, `slfg.rs`: `LARP_CARD=<LUID>` runs the game on the card the player chose in the
  launcher. Unset, or when that card is gone: the best card, as before.
- 2026-12-28, input, `gameinput.rs`, `mouse.rs`, `script.rs`: which device the
  player used last goes by new presses, moved sticks and real mouse motion only,
  so a key stuck down no longer takes the button pictures and the aim assist.
- 2026-12-29, first person, `fpfov.rs` (new), `hooks.rs`, `settings.rs`, `look.rs`: how wide the first-person view is,
  on foot and driving (`fov_on_foot`, `fov_in_vehicle`, 70 to 120 degrees, 90 when not chosen). From NativeFirstPerson
  0.7.0 by 0xAuro (GPL-3.0-or-later, github.com/0xAuro/NativeFirstPerson), as a part of the engine instead of a plugin.
- 2026-12-29, controls, `minigame.rs`: the camera's controls being off counts as a minigame only after 1.5 seconds. For the
  short moments they are off in ordinary play the mouse left the camera (since 5.0.7).
- 2026-12-29, first person, `fpmenu.rs` (new), `firstperson.rs`, `gameinput.rs`: the title's camera menu (held d-pad down)
  shows its own prompt for first person, which switches the option as F7 does. From NativeFirstPerson 0.7.0 by 0xAuro.
- 2026-12-29, textures, `dstorage.rs`: up to two loading threads run above the
  game's threads while they fetch an urgent read (`LARP_DSTORAGE_LIFT=0`: off).
  The idea is from the read shield of VODKA 0.9.1 (GPL-3.0); written anew.

## 6.0.1 (2027-01-01 and 2027-01-02)

Native PC is the engine in `native/`; its sources came with 6.0.0 and are changed here. Every change of behaviour has a switch.

- Native, base: brought up to Tequila 1.1.0 (GPL-3.0-or-later): 4 GB tier, memory pressure, crash and Radeon fixes. Programs,
  libraries and settings carry Potato's name.
- Native, frame pacing: XeSS frame generation no longer locks the game at 15 frames a second. Our own hold of the title's tick
  (`LARP_PC_REFLEX_XESS_FIX`), the time told to XeSS (`LARP_PC_XESS_PACE_FIX`), and the driver timing the frames from the start.
- Native, cards without ray tracing: light from probes that keep what was last seen where their rays go (`LARP_LIGHT_BY_PROBES`),
  all four sun shadow layers (`LARP_SUN_LAYERS`), shadow maps for lamps, cars and people (`LARP_NO_RAYS_MAPS`), shade in corners
  (`LARP_LIGHT_CREASES`). From Darner / Aura (GPL-3.0-or-later).
- Native, menu: Potato's own menu and performance panel, picture looks, lens effects, aim assist (`LARP_POTATO_LOOK`,
  `LARP_POTATO_EFFECTS`, `LARP_AIM_ASSIST`).
- Native, start: skips the intro videos when told to; no controller screen before there was a controller (`LARP_PC_QUIET_PAD_START`).
- Both, warnings on the screen: once for ten seconds, or off (`LARP_ALERT_SECONDS`). The overlay names the engine.
- Both: the menu's key can be changed (`LARP_MENU_KEY`); trophies with their names and pop-ups (`LARP_ACHIEVEMENTS`).
- Classic, lamp shadows, `indirect.rs`: passes of more than 65,535 groups run in parts. What was over that was not drawn at all, so
  lamps lit only a part of the picture above a straight line (`LARP_SPLIT_LAMPS`).
- Classic, sun shadows: squares half in the sun no longer turn black (`LARP_SUN_TILE_PACK`, by nerofrizzy, by way of Tequila).
- Classic, `settings.rs`: shadow maps in place of rays on cards without them (`LARP_NO_RAYS_MAPS`).
- Classic: saves get their full wait above 30 frames a second (`LARP_BUFFER_DEADLINE`), shallow water at one speed
  (`LARP_WATER_STEP`), street lamps from afar (`LARP_STREET_LAMPS`), width of the third-person view (`LARP_THIRD_PERSON_FOV`),
  the picture, weather and view settings Native PC has (`LARP_TITLE_LOOK`).
- Classic: a close asked for by Windows ends the game in order (`LARP_CLOSE_ENDS`); a cap for tests (`LARP_FRAME_CAP`).
