# Potato 5.0.6

An Xbox Series compatibility launcher and engine for Windows, tuned for graphics cards with 4 GB. Made by Alyong.

It is built for and tested with **one game**, the one whose program is `game_scarlett_master.exe`. You need your own copy of it.

Unofficial fan project. It contains no game files and does not get you the game. Not made, approved or supported by Microsoft, the
makers of the game, or the authors of the projects it is based on.

## New in 5.0.6

Fixes for what you reported. The fixes from 5.0.5 are still in.

**Picture**

- **Much less flicker while driving.** The sharpening made single grains of the road brighter, different ones in every frame, so the
  shadow under a moving car crawled. It no longer does that while you move. Standing still looks as sharp as before
- **MVFG frame generation no longer leaves ghosts:** the second wheel and the pieces of car beside it are gone
- **Blocky, burnt-out light at night on GTX cards is fixed.** Cards without ray tracing got it in every mode but Performance. They now
  use the light made for them in all four
- **New setting "Distance blur"** (off, light, medium, strong): softens far trees, signs and houses, so they look clean instead of
  grainy. People, cars and the interface stay sharp. Off by default. In the launcher under Settings, or in the game with F10

**Frame generation**

- **3x to 6x now really run on every card.** XeSS, FSR and DLSS on older cards make only 2x, whatever you chose. From 3x on,
  MVFG takes over, and the performance panel (F9) shows the right number
- **ANR frame generation, a beta from another team,** can be switched on under Settings > Upscaling. It is off by default, not part of the
  download, and Potato asks before it fetches it (12 MB). We ran it on an RTX 3050 laptop, at 2x and 4x. Other cards are untested

**Settings**

- **What you choose stays.** When the game ran slowly, Potato still thinned the crowd, the traffic and the distances you had set
  yourself. It now leaves your own choices alone. Automatic values are still thinned in heavy scenes
- **We tried every live setting in the running game:** all 97 reach it, and none broke the picture. Four
  values the game never looks at are no longer offered

**Crashes**

- **Potato checks before the start** whether the card can run the game at all, and whether game files are missing or cut short
- **It tells you why the game closed** where it can: an old graphics driver, the wrong graphics card, a driver that stopped, missing
  files. If your driver starts with 621, the System check suggests a version players found more stable

**Tested, and still open**

- Played for 17 minutes in one go on an RTX 3050 laptop with 4 GB (driving, chases, beach, club), and shorter in all four modes: no crash, and
  no pause over 0.12 seconds in the measured parts. Performance Quality draws 16 to 30 frames a second there before frame generation
- The GTX fix was tested with ray tracing switched off on that laptop, not on a real GTX card. AMD and Intel cards are untested too
- **We have not found the cause of the crashes with `0x887A0005` and `0x80000003`.**
  If you still get one, use **Save logs as a zip** in the launcher and send the file on Discord

## New in 5.0.5

The biggest update so far. Most of it comes from what you reported.

**Picture**

- **The shadow that followed you is gone.** If the graphics driver refused to build one of the shadow shaders, Potato left it out for
  the whole session, and everything near you stayed in shade. It now tries again until it works
- **No more bright blue specks and outlines** on swamps and rivers
- **Much less tree flicker.** Trees no longer lose parts of their crown while you move, they keep their shape in heavy scenes, and
  with frame generation their leaves no longer switch between grainy and smooth so strongly while you turn. Palms and trees no
  longer throw large solid shadows
- **Lights no longer blind you:** lamps, neon and club lights glow about a third as strongly, and so do
  the star-shaped rays around them. Change it with **Light glow** on the
  Settings page or live in the game (F10). Coloured beams in clubs and bars are clean again
- **Black squares are gone,** in Performance mode and in cutscenes. Nights and interiors without ray tracing look much better too
- **Performance Quality upscales with the "Quality" preset** on 4 GB cards now: 1280x720 is the picture the game draws
- **Sharper on 4 GB cards** by default, and **1920x1080** is now a choice that works on them
- **Textures on cards with 8 GB or more** load at full size sooner: Potato used only part of the card's memory

**Streets and speed**

- **The big slowdown in missions and after opening the map is fixed** (cards with 4 GB). Windows moved a few small pictures the
  game writes in every frame out of the card's memory, and the speed stayed down until you restarted. On our RTX 3050 laptop:
  after the map 20 frames a second instead of 11, in a crowded mission 16 instead of 7, before frame generation
- **People are back.** When the game ran slowly, Potato removed up to nine in ten people and never gave them back. It now keeps most
  of them: 56 people instead of 15 on the test street, at the same speed
- **When the game runs out of its memory for streaming, it gets more for a while.** Before, it was refused thousands of times a
  minute in long sessions, which can leave models and textures missing and freeze the picture. In a test with far too little of
  it, the longest freeze went from 0.9 to 0.1 seconds
- **Less PC memory while others need it:** with the PC short of memory, the game gives back what it does not use, up to 9 GB in
  our test, so a browser beside it has room
- **More people and cars by default:** 65 % in Performance Quality instead of 40 %, 50 % in Performance, 75 % in Quality, 85 % in
  Ultra Quality. Both sliders work: 100 % is the full number the game itself asks for. If you chose a value yourself, it stays
- **DLSS frame generation** needs an RTX 40 card or newer. On other cards Potato now uses FSR's instead of none, and says so

**Cards without ray tracing (GTX 16 and others)**

- **Rooms are lit.** Without ray tracing, what no lamp reached was black, windows were white and rooms full of haze. Performance mode
  now has soft light, clean floors and clear air indoors. Outdoors looks as before
- **New setting "Software ray tracing in Performance"** (`SoftwareRTMode` in `potato.ini`): `auto` leaves ray tracing out only on
  cards that lack it, `on` always, `off` never. The other three modes are not affected
- In Performance the game thins crowds and far things only below 20 frames a second
- On NVIDIA cards Potato offers to give the driver 1 GB of shader memory if yours is smaller. Windows asks you before it changes

**Automatic settings**

- Potato looks at your card, its memory and your monitor and sets the game up by itself: the picture size follows the card's speed,
  the textures its memory, and neither goes past your monitor

**Keyboard, mouse and controllers**

- **Move the mouse and the camera turns,** with no click or key first
- **Keys as in other PC games:** W A S D, F to get in, R to reload, Space, Shift, Tab for the weapon wheel, M for the map, V for first
  person, H for headlights, E for the horn. If you changed your keys yourself, they stay as they are. See the Keyboard page
- **Minigames that ask for the right stick should take the mouse by themselves,** while W A S D, the other keys and the mouse
  buttons go on working. We have not met one in our own tests yet, so please tell us which work. If one does not, hold N and move
  the mouse
- **The button pictures follow what you use:** keyboard, Xbox or PlayStation controller, also when you switch while playing
- **Aim assist follows your hands:** off with keyboard and mouse, the game's own with a controller. Change it with **Aim assist**
- **Short presses count in heavy scenes too:** a quick tap could get lost when the frame rate was low
- **DualSense:** adaptive triggers and the light bar were switched off by mistake. Controller buttons are unchanged

**Settings and saves**

- **Export and import all settings,** checked against your card first: what does not fit is left out
- **Export and import save games** on the Saves page. Your current saves are backed up first

**Crashes**

- **`0xC0000409` and `0xC0000005` in NVIDIA's driver:** the driver threw away old shader versions while other threads
  were still using them. All of them now take turns, and the driver no longer replaces shaders while you play
- **AMD cards with 8 GB** now start in Quality instead of Ultra Quality, a safer fit for them
- **`0x80000003`, one cause of it:** the game closes itself when it gets no memory for streaming. It now gets more. Other causes
  of this code are possible
- Clearer crash messages: Potato names the file, and the mod if one was involved, and can start the game once without mods

**OptiScaler (new, off by default)**

- Switch it on under Settings, Upscaling, to swap the upscaler while you play: XeSS, FSR or DLSS. **Insert** opens its menu. It works
  with DLSS or XeSS chosen as the upscaler
- OptiScaler is a free program by [other people](https://github.com/optiscaler/OptiScaler). Potato asks first, then gets version 0.9.5
  from their page and checks the file. If your game runs well, you do not need it

**Full screen and version**

- **The game fills the whole screen again.** With a picture smaller than your monitor it could sit in a corner of the desktop. The
  setting is now called "Borderless full screen" and is on by default
- **The version is shown** in the launcher, the F10 menu, the performance panel, the loading screen and the window title

**Launcher**

- The window no longer covers the taskbar when maximized
- The same logo everywhere: launcher, game window, menu and panel

**After this update Potato prepares some shaders again,** because they changed. That happens once.

## New in 5.0.4

- **New logo** in the launcher, the installer and the program icon
- Nothing else changed. The engine is the same as in 5.0.1 to 5.0.3

**Coming from 5.0.1 or later?** Press "Update now" when Potato offers it.

## New in 5.0.3

- **Rollback:** go back to an earlier version when a new one gives you trouble. Your saves are backed up first, and settings, keys
  and mods stay. Versions from 5.0.1 on can be chosen
- **Check updates** is now at the bottom left, on every page, next to Rollback
- The engine is the same as in 5.0.1 and 5.0.2, so your prepared shaders stay

## New in 5.0.2

- **Join Discord** and **Buy me a coffee** buttons in the launcher. Both open the Potato Discord server in your browser
- The engine is the same as in 5.0.1, so your prepared shaders stay

## New in 5.0.1

- **Crash fix:** the game could close by itself with code `0xC0000409` in NVIDIA's driver. The driver was replacing shaders while
  the game was using them. It now does that work while the game loads and in menus, and rests while you play
- **Quit and Restart in the launcher work:** before, the game kept running after Quit
- **Updates:** Potato looks here for a new version when it opens and tells you. It installs only when you say so, and only if the
  file is the one published here. Turn it off on the Setup page. It sends nothing about you
- **No more preparing shaders at every update:** prepared shaders stay, unless a version really changes how they are made. A new
  graphics driver still needs it

**Coming from 5.0?** Close the game and Potato, then run the new `Potato-Setup.exe` and choose the same folder. Your saves, settings,
keys, mods and prepared shaders stay. With the portable version, unzip over the old folder but keep your own `potato.ini`,
`controls.ini` and `data` folder. From now on Potato tells you about updates itself.

## Download

| File | What it is |
| --- | --- |
| `Potato-Setup.exe` | Installer. Choose a folder, then your game's folder |
| `Potato-5.0.6-portable.zip` | The same without installing: unzip it into an empty folder and start `Potato.exe` |
| `Potato-5.0.6-source.zip` | The complete source code of this release |

The files are not signed, so Windows SmartScreen may warn about an unknown publisher. Compare the file with `SHA256SUMS.txt` before
you run it.

## First start

1. Open Potato and choose the folder with `game_scarlett_master.exe`.
2. Keep the mode it suggests for your card.
3. Let it prepare the shaders once. This takes several minutes.
4. Potato offers to get the upscaling files from NVIDIA, Intel and AMD. It asks first and checks every file.

## What it does

- Four modes: Performance (no ray tracing, GTX), Performance Quality (RTX 4 GB), Quality (RTX 6 GB), Ultra Quality (RTX 8-24 GB)
- In heavy scenes far and small things, people and cars become simpler until the scene is light again
- The world map and menus run at up to 60 frames a second
- Frame generation with XeSS (default), FSR or DLSS, its own menu (F10) and performance panel (F9)
- Automatic copies of your saves, mods folder, rain fix

## Know before you use it

- Tested on one PC only: RTX 3050 laptop 4 GB, i5-11400H, 24 GB RAM, in Performance Quality, drawn at 1280x720 and shown at 1920x1080
- There the game itself draws about 20 to 27 frames a second on foot in the city, 18 to 19 on fast city drives and 16 to 19 in
  the biggest police chases. Frame generation roughly doubles what you see. In 25 minutes without a break it did not get slower
- Compared with 5.0.4 at the same places, the speed is about the same in drives and chases and a little lower on foot, with clearly
  more people on the streets. If you prefer speed, lower **Crowd density** and **Traffic density** in Settings
- Now and then the character does not raise a weapon for a few seconds after switching. The cause is not known yet
- The other three modes have not been played on the cards they are meant for
- OptiScaler was tested on the same PC with DLSS, XeSS and FSR as its upscaler, not on AMD or Intel cards, and not with its own frame
  generation
- **Laptops: heat costs frames.** On our test laptop the card reaches 87 degrees and then uses only about half of its power. A cooling
  pad, clean fans and the fan profile of your laptop's maker can give more frames a second than any setting
- GTX 10 and older cards have no mesh shaders and will probably not run the game
- The crash `0xC0000409` came only now and then, so no test can prove it is gone for good. If the game still closes by itself, send
  the crash code Potato shows

## Licence

GPL-3.0-or-later. The engine is a modified version of [AMER](https://github.com/MorizBrasco/amer) v6.0.3 by Moriz Brasco, based on
[larp](https://github.com/larpcity/larp); it is not an official AMER release. The changes are listed in `POTATO-CHANGES.md`. If you
pass Potato on, pass on its source code, notices and credits too.
