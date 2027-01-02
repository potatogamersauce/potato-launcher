POTATO 6.0.1 - Xbox Series compatibility launcher for Windows, with two engines
Made by Alyong

START
  Open Potato.exe. It picks the mode and the settings for your card at the first start. Press "Play": the first start
  prepares the shaders once. In Classic that took 32 minutes on my laptop. It saves each one, so you can stop and go on later.
  To go straight into the game, make a shortcut to:  Potato.exe --play

TWO ENGINES (Play page)
  Native PC   More fps, above all on cards with 4 GB. It makes its own shaders on your PC once. That took 52
              minutes on my laptop, and a slower processor needs longer. Keep a laptop plugged in.
  Classic     The older, longer tested engine.
  Both use the same saves, settings, keys and mods. The performance bar in the game says which one is running.

MODES
  Ultra Performance   No ray tracing, most fps. GTX 16 series, or any card that needs it
  Performance         More fps, keeps ray tracing. RTX 2050, RX 6400 to 6600 series, or any RTX for more speed
  Balanced            Good picture and steady fps, ray tracing. RTX 20 to 50 series with 4 to 6 GB, RX 6700 to 9060 series, Arc
  Quality             Better picture, ray tracing. 8 to 10 GB
  Ultra Quality       Best picture, ray tracing. 12 GB and more
  On a card without ray tracing every mode leaves it out by itself.
  "Auto-Configure" on the Play page picks the mode for your card again and sets everything in it. Undo brings your own
  settings back.

YOUR GRAPHICS CARD
  Tested on one PC only: an RTX 3050 laptop with 4 GB. The settings for other cards should suit them, but I have not
  played on those. The game needs mesh shaders, which GTX 10 and older and RX 5000 and older do not have: it does not run there.

IN THE GAME
  F9        Performance panel: off, small, full
  F10       Potato menu: Resume, Restart game, Quit game, and the settings
  F7 or V   First person
  Share+Options   The Potato menu on a controller
  Keys can be changed on the Keyboard page, and the keys of mods on the Mods & Add-ons page.

WARNINGS ON THE SCREEN
  Native PC shows the one about video memory once for about ten seconds. You can turn these warnings off on the Settings page.

FRAME GENERATION
  XeSS 2x is the default. Other choices are on the Settings page under Upscaling: "Frame generator".
  F9 shows the frames the game really draws, and about how many you see with frame generation.

KEEPING THE FRAME RATE UP
  When a scene is too heavy, Potato makes far and small things simpler until it is light again. The streets stay as full as your
  density settings say. Setup page: "Keep the frame rate up".

SHADERS
  The game freezes for a moment whenever a shader is missing. On the Shaders page:
  "Prepare shaders"      makes the ones the game really uses.
  "Compile everything"   Classic: every shader in the game, which takes hours. Native PC: makes its shader file again.
  Potato.exe --prepare   does "Prepare shaders" without opening the launcher.

SAVES
  Copied to save-backups at every start (the newest 5 are kept).
  Copies you make yourself on the Saves page are never removed.

MOD UPDATES
  Potato asks the pages of your mods when it opens and shows how many are new.
  Nothing is updated by itself.

IF SOMETHING GOES WRONG
  1. Turn mods off (Mods & Add-ons page).
  2. Settings page: "Reset to Recommended".
  3. Try the other engine, or another mode.
  4. On a card with 4 GB use 1280x720 and close browsers. In Classic keep "Memory for streaming" at 3072 MB:
     lower values broke autosave, the phone and the map.
  5. Sessions page: "Export Logs (.zip)", and send it to me with your card, mode and engine.

FILES
  potato.ini            Potato's own options
  controls.ini          keys
  data                  saves and graphics settings
  sets                  settings you saved, and automatic backups of them
  cache                 shaders and textures (can be made again)
  engines, licences     the engines and their GPL-3.0 licence; keep both if you share Potato
                        what was changed in the engines: POTATO-CHANGES.md in licences
  The source code is on the release page as Potato-6.0.1-source.zip. Share it too if you share Potato (GPL-3.0).
