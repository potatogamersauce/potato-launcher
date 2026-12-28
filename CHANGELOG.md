# Potato 5.0.8

An Xbox Series compatibility launcher and engine for Windows, tuned for graphics cards with 4 GB. Made by Alyong.

It is built for and tested with **one game**, the one whose program is `game_scarlett_master.exe`. You need your own copy of it.

Unofficial fan project. It contains no game files and does not get you the game. Not made, approved or supported by Microsoft, the
makers of the game, or the authors of the projects it is based on.

## New in 5.0.8

A small update for everyone who plays with a controller. The picture, speed and settings are the same as in 5.0.7.

- **Fixed: button pictures jumped between keyboard and controller.** They now follow the device you used last and stay there until you really
  use the other one. Before, one key that Windows reports as held down (on my PC the Play/Pause key, which nobody was pressing) took the
  pictures back to the keyboard half a second after every press on the controller
- **Fixed: aim assist switched off with a controller in your hand.** It went by the same wrong sign. With **Aim assist** on automatic, it is on
  with the controller, off with the mouse, and your own choice in the game's settings (full, partial or free aim) comes back by itself
- **Fixed: the F10 menu showed keyboard keys while you used the controller**
- **What counts as "used" now:** a newly pressed key, mouse button or controller button, a trigger or stick you move, and a real movement of
  the mouse. Keys that are stuck, media and volume keys, a worn stick that rests off its middle and a small knock on the mouse do not count
- **Controls set to controller only:** the keyboard no longer takes over the pictures
- **For bug reports:** the log now says which device took over and why

Tested on my PC with a PlayStation 4 controller (through DS4Windows), keyboard and mouse, with that key still stuck. Please tell me how it
runs with an Xbox or DualSense controller, I could not try those.

**Tip for heavy fights and chases:** if your buttons feel late there, press F10 and turn frame generation off. In the busiest scenes on my RTX
3050 the game then drew about 11 real frames a second instead of 9 (a short measurement). The number shown is lower, because generated
pictures are no longer counted. It stays on by default.

Updating from 5.0.7: your saves, settings, keys, mods and prepared shaders stay, and nothing has to be prepared again.

## New in 5.0.7

**Missions: low frame rate and card memory that stays full**

- **Fixed: missions ran as if they were one long cutscene.** In a cutscene Potato gives the game its full distance and crowd back. The sign it
  went by stays on until the mission ends, so all driving and fighting in between was drawn that way too, on a card that was already full.
  Now only real cutscenes get the full treatment. In the same minute of the same mission on my RTX 3050: 13.1 to 15.0 real frames a second
  (without generated ones), a quarter fewer things to draw, and about 190 MB less card memory. Missions stay heavier than free roam.
  Your own settings stay as you set them
- **Fixed: streets emptier than your setting.** Below 18 real frames a second Potato took away up to 40 % of the people and half of the cars
  on top of the sliders, unless you had moved them yourself. Now crowd and traffic are what the sliders say, in every mode. If fuller
  streets are too slow for you, lower the two sliders
- **Trees no longer dissolve right in front of you.** Below 18 real frames a second Potato halved the distance at which trees and buildings
  change to their simple versions, so a palm at the roadside was still turning into a tree as you passed. It leaves that distance alone now
- **Textures ahead of you load sooner.** The game may only sharpen a set number of textures per frame, so slow cards waited up to four times
  longer. Performance and Performance Quality now allow 80 a frame, Quality and Ultra Quality 40 (was 20). If you had changed it, yours stays
- **Grass, small things, people and cars keep their full shape further away** in heavy scenes. Slow cards got everything at its shortest
  distance all the time, so it all came up right in front of the car
- **More memory for a new area, four times faster,** when what you drive into does not fit
- **Is there a memory leak?** I looked for one. Walking around for 25 minutes, card memory went up at first and then stayed level. What I
  found is the mission problem above. If yours still grows, press F9 and send me a picture of the panel after a long session

**Crashes: "Windows restarted the graphics driver" (0x887A0005)**

This code only says that the driver was reset, and it has more than one cause. I could not make it happen on my PC with this version, so
tell me if you still get it. What is new against it:

- **Full card memory:** a shadow map Potato brought back while the card was full could be missing when the card needed it. It now waits for room
- **Radeon cards, crash when the city loads:** safer shaders leave out a step this crash was found with on AMD. New players on AMD get them from
  the start. With shaders already prepared, they turn on by themselves after such a crash and are prepared once more. You can also switch them on
  the System check page. Not tried on a real Radeon yet: tell me how it goes
- **More time for the driver:** Windows resets it when one piece of work takes over 2 seconds. A button on the System check page makes that
  10 (needs administrator approval and a restart, and can be undone)
- **The report names what the card was reading** when it happened. Save it on the Sessions page and send it to me
- **A larger page file:** one player who crashed every 15 to 20 minutes set 60 GB, went back to driver 617.42, and reports no crash since. The
  message after such a crash now says so
- NVIDIA: keep shader memory at 1 GB (System check page). Players report 616.92 and 617.42 as the most stable drivers
- **Shadow maps that are needed again are no longer taken off the card first.** My graphics card stopped once in a test with the old way.
  Once is no proof
- **"Screen-space samples: 1" is gone from the choices.** It stopped the graphics card on my PC

**AMD cards and laptops with two graphics cards**

- **The right card is chosen.** On laptops with an RTX card and AMD graphics in the processor, Potato could take the slow one and say the
  game will not run. A card that can run the game now always comes first
- **RX 6400, 6500 and 6550M** start in Performance, which suits their 4 GB. "Fit to this PC" on the System check page does it for you
- The System check page shows the version of your AMD driver, and the advice after a crash is made for AMD

**Picture**

- **XeSS 2x: no second mini map any more, and far less tearing.** Mini map and texts were bent together with the scenery in the generated
  pictures, so driving fast showed a shifted second mini map, and trees and road signs broke apart at the edge. They are now kept out.
  At about 20 real frames a second a generated picture can still go wrong now and then
- **Far less grain with DLSS.** The sharpening made single dark dots stand out along edges, in leaves and in shadow. It now takes them away
- **Distance blur and distance haze are experimental** and off in every mode. You can still pick them in Settings or on the Play page
- **Leaving first person: the splash of water is much quieter.** The game plays it by itself about a second later. Potato turns the sound down
  for that moment
- **New picture filter "OLED":** deep blacks and full colors, while skin stays natural. Menus are not changed. It is off unless you pick it:
  Settings > Effects > Picture filter, with seven other looks. The others are stronger now, and Noir is really black and white
- **Distance blur is lighter and cleaner:** no more dark flickering blocks at skylines, wires and tree tops
- **New setting "Distance haze"** (off, light, medium, strong): a thin haze over what is far away. It is off unless you pick it.
- **Rooms on GTX cards look right.** Without ray tracing, rooms were washed out and hazy, with shining floors. They now get soft light of
  their own, by day and at night. It costs RTX cards nothing: it only runs where ray tracing is off
- **The road is no longer black at the bottom of the picture in Performance.** The game darkens the edges, and more the faster you drive.
  Performance and cards without ray tracing leave that out. The other modes keep the game's own look: Settings, Camera lens, Vignette

**Keyboard and mouse**

- **The camera behind the car follows by what you use:** with a controller it swings back behind the car, with mouse and keyboard it stays
  where you turn it. F8 changes it while driving
- **Minigames take diagonals:** W+D, W+A, S+D and S+A move the left stick to the corners
- **The wheelchair scene in the hospital:** you can aim and shoot with keyboard and mouse. Before, it had the keys of a car
- **Safe drill:** how long you hold a mouse button sets how hard the drill pushes
- **The mouse is the right stick in minigames by itself,** without holding a key
- **The right button pictures from the first screen on:** keys with keyboard and mouse, controller pictures once you use a controller.
  They change when you change the device. In a vehicle the hints show the driving keys, and where the mouse is the stick they show a mouse

**Launcher**

- **Every page is tidied up.** Settings has its pages on the left and headings within them, and the search looks through all of them
- **Horn / nitro** is on E. **Keyboard:** press Set and then the key you want. Keys used twice are marked, and "Standard keys" brings everything back
- **ANR frame generation** is one click on the Play page, like the others, and in Settings under "Frame generator" (RTX cards). Both show the same choice. Nothing else needs switching on
- **Potato picks the mode that fits your card, and the modes are set up new.** GTX cards and RX 400 to 5000 start in Performance (no ray
  tracing), RTX cards with 4 to 6 GB in Performance Quality, 8 GB in Quality, 12 GB or more in Ultra Quality. Slower cards start one lower. The Play page names the cards of
  each mode, and Settings marks each mode's own value as "(default for ...)". Your old settings stay as backups
- **Choose your graphics card:** the Play page lists every card found in your PC, under "Screen and upscaler". Automatic takes the best
  one, as before. When you pick another, Potato offers to fit the mode and settings to it
- **Ultra Quality** is now a button under "Upscaler quality" on the Play page. "Sharper" on 4 GB cards now draws 1600x900 with Quality instead
  of 1920x1080 with Performance
- **New art:** the Potato hero flies over the city, on the Play page, in the installer and on the start screen in the game
- **Short card lists on the four modes:** series and VRAM. "For your card" marks the mode Potato picks. The warning for a too small card now starts below 8 GB in Quality and 12 GB in Ultra Quality (before: 6 and 8)
- **Performance Quality looks better on 4 GB:** DLSS now runs at Ultra Quality instead of Quality, textures are one step sharper, sharpening
  is softer, and depth of field, motion blur, film grain and the lens effects are the game's own. I also measured 1600x900 and 1920x1080 with DLSS
  Quality on my RTX 3050: 15.0 and 12.7 real frames a second against 16.1, and more card memory, so 1280x720 stays the default.
  Updating from 5.0.6 changes this by itself if you never touched these settings. Otherwise yours stay
- **Back to the game, Restart game and Quit game** work from the launcher, also when the game is minimized
- **The loading bar** follows the game while it starts and fills up to the end
- **The game opens on your main screen,** not on the one Windows happens to pick
- **More frame rate caps:** 30 to 360 and uncapped. Cutscenes that run at 30 stay at 30
- **Controller, keyboard and mouse are all on "Automatic" from the start,** and so are the PlayStation features. What you chose yourself stays
- **Settings that did nothing are gone** from the launcher and the F10 menu
- **Quick setup on the Play page:** screen, upscaler and picture, only what matters for a fast start
- **More screen sizes:** 1920x1200, 1280x800, ultrawide and more. The world fills the screen, the map and menus stay undistorted in the middle
- **A second keyboard layout** to choose from on the Keyboard page. In a vehicle it has no key for the shoulder button on X
- **Updates for plugins:** Potato looks for newer versions of the plugins and upscaler files it knows, and you choose what to update
- **DualSense speaker (Medium by default, can be turned off):** Settings, PlayStation controller, Controller speaker. The controller sounds also play on the pad's
  own speaker, over USB. This version of the game has no separate speaker sounds, so it is the vibration sound without the rumble. Not
  tried on a real DualSense yet: tell me how it sounds
- **A damaged game file is named** when the game stops at the start because of it, instead of a bare crash code

**Performance panel**

- **Card memory by what uses it,** ray tracing included, plus temperature, clock, power and memory of the PC
- **The badge shows the frame generation that is really running** (XeSS 2x, ANR 4x and so on) and follows every change

**What I looked at and did not change**

- **ANR or XeSS?** On my RTX 3050, 2x in the same scene: XeSS 45 frames a second and even, ANR 41 with jumps. XeSS stays the default.
  ANR starts to make sense at 3x and 4x or on a faster card
- **Still open:** pauses of about a tenth of a second now and then, drops when a cutscene starts, grainy wheel edges, a plain brown bathroom
  mirror, textures that load late on 4 GB cards, a character who stays invisible in one mission of chapter 3
- **Hot laptops lose frames.** Mine runs at 80 to 87 degrees and slows itself down. Raise the back, clean the fans, use the strong fan mode
- **Cutscenes are still heavy.** The game draws more there than in free roam, and at every camera cut it redraws all shadows at once
- **XeSS at 3x and 4x: black lines and ghosting.** Intel makes XeSS for 2x on cards that are not its own. Use 2x, or ANR for 3x and 4x on RTX cards.
  The Play page says so now when you choose it
- **A 6 GB card shows only 4.2 GB in use:** that is what the scene needs, not a limit. From 6 GB on Potato works out the size by itself

**Untested, please tell me how it runs**

I only have one PC to test on: a laptop with an RTX 3050 (4 GB). These parts are built in, but I could not try them:

- **Other graphics cards:** NVIDIA GTX, other RTX, AMD and Intel Arc. Their settings and the mode Potato picks are worked out from the
  card's memory and speed
- **Quality and Ultra Quality mode:** too heavy for my card, so only worked out
- **Missions:** the lag in the missions was not played through again with this version
- **The wheelchair scene in the hospital and the safe drill** with keyboard and mouse
- **DLSS frame generation:** needs an RTX 40 or 50
- **DualSense:** trigger effects, vibration and the controller speaker, which are now on by default
- **Xbox controller:** no real one here
- **More than 60 real frames a second:** the caps above 60 and "uncapped" take effect, but my card cannot get there
- **Choosing between two fast graphics cards:** my laptop only has the RTX and slow graphics in the processor, which cannot run the game
- **Real HDR monitors**
- **Crashes some of you reported:** I changed what most likely causes them, but could not make each one happen here

Is something wrong? Send me your card's name, the mode and the newest log from the Sessions page.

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
  download, and Potato asks before it fetches it (12 MB). I ran it on an RTX 3050 laptop, at 2x and 4x. Other cards are untested

**Settings**

- **What you choose stays.** When the game ran slowly, Potato still thinned the crowd, the traffic and the distances you had set
  yourself. It now leaves your own choices alone. Automatic values are still thinned in heavy scenes
- **I tried every live setting in the running game:** all 97 reach it, and none broke the picture. Four
  values the game never looks at are no longer offered

**Crashes**

- **Potato checks before the start** whether the card can run the game at all, and whether game files are missing or cut short
- **It tells you why the game closed** where it can: an old graphics driver, the wrong graphics card, a driver that stopped, missing
  files. If your driver starts with 621, the System check suggests a version players found more stable

**Tested, and still open**

- Played for 17 minutes in one go on an RTX 3050 laptop with 4 GB (driving, chases, beach, club), and shorter in all four modes: no crash, and
  no pause over 0.12 seconds in the measured parts. Performance Quality draws 16 to 30 frames a second there before frame generation
- The GTX fix was tested with ray tracing switched off on that laptop, not on a real GTX card. AMD and Intel cards are untested too
- **I have not found the cause of the crashes with `0x887A0005` and `0x80000003`.**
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
  game writes in every frame out of the card's memory, and the speed stayed down until you restarted. On my RTX 3050 laptop:
  after the map 20 frames a second instead of 11, in a crowded mission 16 instead of 7, before frame generation
- **People are back.** When the game ran slowly, Potato removed up to nine in ten people and never gave them back. It now keeps most
  of them: 56 people instead of 15 on the test street, at the same speed
- **When the game runs out of its memory for streaming, it gets more for a while.** Before, it was refused thousands of times a
  minute in long sessions, which can leave models and textures missing and freeze the picture. In a test with far too little of
  it, the longest freeze went from 0.9 to 0.1 seconds
- **Less PC memory while others need it:** with the PC short of memory, the game gives back what it does not use, up to 9 GB in
  my test, so a browser beside it has room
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
  buttons go on working. I have not met one in my own tests yet, so please tell me which work. If one does not, hold N and move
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
| `Potato-5.0.8-portable.zip` | The same without installing: unzip it into an empty folder and start `Potato.exe` |
| `Potato-5.0.8-source.zip` | The complete source code of this release |

The files are not signed, so Windows SmartScreen may warn about an unknown publisher. Compare the file with `SHA256SUMS.txt` before
you run it.

## First start

1. Open Potato and choose the folder with `game_scarlett_master.exe`.
2. Keep the mode it suggests for your card.
3. Let it prepare the shaders once. This takes several minutes.
4. Potato offers to get the upscaling files from NVIDIA, Intel and AMD. It asks first and checks every file.

## What it does

- Four modes: Performance (no ray tracing, GTX), Performance Quality (RTX 4 to 6 GB), Quality (RTX 8 to 10 GB), Ultra Quality (RTX 12 GB and more)
- In heavy scenes far and small things become simpler until the scene is light again
- The world map and menus run at up to 60 frames a second
- Frame generation with XeSS (default), FSR or DLSS, its own menu (F10) and performance panel (F9)
- Automatic copies of your saves, mods folder, rain fix

## Know before you use it

- Tested on one PC only: RTX 3050 laptop 4 GB, i5-11400H, 24 GB RAM, in Performance Quality, drawn at 1280x720 and shown at 1920x1080
- There the game itself draws about 20 to 29 frames a second on foot, 15 to 19 on drives and 12 to 14 in a five-star chase with
  explosions. Frame generation roughly doubles what you see. In 37 minutes without a break it did not crash or get slower
- Streets are fuller than in 5.0.6 while driving, and that costs frames. If you prefer speed, lower **Crowd density** and
  **Traffic density** in Settings
- Now and then the character does not raise a weapon for a few seconds after switching. The cause is not known yet
- The other three modes have not been played on the cards they are meant for
- OptiScaler was tested on the same PC with DLSS, XeSS and FSR as its upscaler, not on AMD or Intel cards, and not with its own frame
  generation
- **Laptops: heat costs frames.** On my test laptop the card reaches 87 degrees and then uses only about half of its power. A cooling
  pad, clean fans and the fan profile of your laptop's maker can give more frames a second than any setting
- **GTX 10 and older, and RX 5000 and older, have no mesh shaders, which the game needs.** They belong to Performance by their speed, but
  Potato will most likely say that the game cannot run on them. GTX 16, RTX, RX 6000 and Intel Arc have them
- The crash `0xC0000409` came only now and then, so no test can prove it is gone for good. If the game still closes by itself, send
  the crash code Potato shows

## Licence

GPL-3.0-or-later. The engine is a modified version of open source code, based on [larp](https://github.com/larpcity/larp); it is not an official
release of any other project. The changes are listed in `POTATO-CHANGES.md`, the authors in `NOTICE` and `CREDITS.md`. If you
pass Potato on, pass on its source code, notices and credits too.
