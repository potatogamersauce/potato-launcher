POTATO 5.0.10 - Xbox Series compatibility launcher and engine, tuned for graphics cards with 4 GB
Made by Alyong

START
  Open Potato.exe, choose a mode and press "Play".
  To go straight into the game, make a shortcut to:  Potato.exe --play

MODES
  Ultra Performance   No ray tracing, most fps. GTX series, any VRAM; RX 400 to 5000 series, any VRAM
  Performance         More fps, keeps ray tracing. RTX 2050, or any RTX for more speed; RX 6400 to 6600 series
  Balanced            Good picture and steady fps, ray tracing. RTX 20 to 50 series, 4 to 6 GB; RX 6700 to 9060 series, 8 to 12 GB; Arc series, 6 to 16 GB
  Quality             Better picture, ray tracing. RTX 20 to 50 series, 8 to 10 GB; RX 6000 to 7000 series, 16 GB
  Ultra Quality       Best picture, ray tracing. RTX 30 to 50 series, 12 to 32 GB; RX 7900 to 9070 series, 16 to 24 GB
  "Set everything for me" on the Play page picks the mode for your card and sets everything in it. Undo brings your own settings back.
  Every mode starts from the game's own settings and changes only what the card needs.
  All modes use one engine and the same saves. Each mode remembers its own graphics settings.

YOUR GRAPHICS CARD
  Tested on one PC only: an RTX 3050 laptop with 4 GB. The settings for other cards should suit them,
  but nobody has tested those yet. Potato picks the mode for your card at the first start.
  System check page: "Fix everything" does it again, for example after you change the card.
  It shows a list first and asks before it changes anything in Windows.
  The game needs mesh shaders, which GTX 10 and older and RX 5000 and
  older cards do not have, so those will most likely not run it.

ADD-ONS AND RAIN
  Play page, "In your game": Ultimate Edition, City Pack, mods, rain fix, intro videos.
  Rain fix gives rain to the weather that should have it.

IN THE GAME
  F9        Performance panel: off, small, full
  F10       Potato menu: Resume, Restart game, Quit game, and the graphics settings
  Share+Options   The same menu on a controller

FIRST PERSON
  F7 or V switches it. How wide you see on foot and driving: Settings > Effects > First person, or F10.
  The width is based on Native First Person by 0xAuro (GPL-3.0).

MOD UPDATES
  Potato asks the GitHub pages of your mods when it opens and shows how many are new on the Mods tab.
  Nothing is updated by itself.

KEEPING THE FRAME RATE UP
  When a scene is too heavy, Potato thins far and small things, grass and passers-by, and shows people and
  cars further off in less detail, until it is light again.
  At least six in ten people stay. Cutscenes always get the full crowd and distance. Setup page: "Keep the frame rate up".

FRAME GENERATION
  XeSS 2x is the default. Other choices are on the Settings page under Upscaling: "Frame generator".
  FSR is a little lighter: on the RTX 3050 the game itself ran about 1 frame a second faster with it.
  F9 shows the frames the game really draws, and about how many you see with frame generation.

SHADERS
  The game freezes for a moment whenever a shader is missing. On the Shaders page:
  "Prepare shaders"      makes the ones the game really uses, with and without ray tracing.
  "Compile everything"   makes every shader in the game. This takes hours and heats the laptop.
                         Keep it plugged in. You can stop and continue later.
  What you meet in one mode is prepared for the others too.
  Potato.exe --prepare   does "Prepare shaders" without opening the launcher.

SAVES
  Copied to save-backups at every start (the newest 5 are kept).
  Copies you make with "Back up now" are never removed.

IF SOMETHING GOES WRONG
  1. Turn mods off (Mods page).
  2. Settings page: "Settings for my card".
  3. Try another mode.
  4. On a card with 4 GB keep "Memory for streaming" at 3072 MB.
     Lower values broke autosave, the phone and the map.

FILES
  potato.ini            Potato's own options
  controls.ini          keys
  data                  saves and graphics settings
  sets                  settings you saved, and automatic backups of them
  cache                 shaders and textures (can be made again)
  engines, licences     the engine and its GPL-3.0 licence; keep both if you share Potato
                        what was changed in the engine: POTATO-CHANGES.md in licences
  source.zip            the source code of the launcher and the engine; share it too if you share Potato (GPL-3.0)
