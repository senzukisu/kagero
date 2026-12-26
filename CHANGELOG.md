# Changelog

What changed in Kagero, newest first. We only write down things you would notice, plus a
short note for people who read the code.

## 0.5.0 Beta (26 December 2026)

This one is about drawing. The selection finally does what you'd expect, you can write on
your sprites, and pens, touchpads and touchscreens got the attention they needed. We also
spent a good part of the release looking for holes and closing them.

**New**

- **Text tool** (<kbd>T</kbd>). Click, type, drag the text where you want it, press
  <kbd>Ctrl</kbd>+<kbd>Enter</kbd>. Three pixel fonts come with Kagero, all with Latin and
  Cyrillic letters, and **Load Font…** takes any `.ttf` or `.otf`. Outline, alignment,
  spacing and whole-number enlarging are in the tool options.
- **Palettes from the website.** Click a palette on
  [the Kagero site](https://senzukisu.github.io/kagero/) and it lands in the program. A
  link can carry a name and colors, nothing else. (The palette page itself opens a little
  after this release.)
- **Brushes stay.** <kbd>Ctrl</kbd>+<kbd>B</kbd> turns a selection into a brush, and now
  Kagero keeps up to 64 of them. Rename or delete them in **Edit → Manage Brushes…**
- **Pen pressure** for the Pencil and the Eraser, if your tablet reports it through
  Windows Ink.
- **Touchscreens:** two fingers move and zoom, a two-finger tap undoes, a three-finger tap
  redoes. If you rest your hand on the screen, let only the pen draw
  (**Settings → Input**).
- **Custom grid** with any cell size (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>G</kbd>), handy
  for 16×16 tiles.
- **Find a command** (<kbd>Ctrl</kbd>+<kbd>K</kbd>). Forgot where something is? Type a few
  letters.
- **Interface size** from 100% to 200%, separate from the Windows display scale.
- **Three new experiments**, all off until you turn them on: smooth strokes for shaky
  hands, a preview window that shows the sprite at a fixed size, and a window for a
  reference picture you can pick colors from.

**Better**

- Every drawing tool stays inside the selection, not only Fill. If you paint outside it by
  accident, the status bar tells you why nothing happens.
- You can drag a Lasso or Magic Wand selection, just like a rectangle.
- **Settings** were taken apart and put back together. One search field covers all the
  options, every page has its own reset, and Appearance, Drawing and Input have pages of
  their own.
- The **Export** window shows a bigger preview that stays put while you scroll the options,
  and the file name is next to the folder where you look for it.
- Menus are shorter, show check marks, and always show your own shortcuts.
- The pixel-perfect pencil is out of the experiments and lives in the tool options.
- Kagero Pixel was redrawn with bigger letters. It's still optional: turn it on under
  **Settings → Experimental** if you like it.
- The flame got a small touch-up.

**Fixed**

- A plugin could ignore the time limit by catching its own error over and over, and keep
  running. Now it's stopped for good.
- A damaged settings file was thrown away. Kagero still starts with defaults, but keeps
  the old file as `config.json.bad`, so your palettes aren't lost.

**Safer**

- The updater talks HTTPS only, installs exactly the bytes whose signature it checked, and
  refuses packages with suspicious file names.
- The installer refuses to run if a file it should check has no checksum.
- Fonts, links and pictures from outside have size limits, and names can't hide invisible
  characters.
- Opening a folder always starts the real Windows Explorer, even if some other
  `explorer.exe` is lying next to Kagero.

Projects saved in 0.5 still open in 0.4.

## 0.4.5 Beta (22 December 2026)

A fresh coat of paint. There is no 0.4.4.

- Layers show a little picture of themselves. Color buttons are bigger, the start screen
  and the About window are new, and all dialogs finally look alike.
- Animated GIFs export about 1.5× as fast, sets of PNG files about 1.35×.
- Fixed: the canvas jumped while you were drawing, because the color numbers changed the
  width of the panel. Annoying, and gone.
- Fixed: a long folder name could push **Browse…** out of the Export window.
- Onibi Lab is now **Kagi Studio**. Your settings, themes and plugins move to
  `%APPDATA%\KagiStudio\Kagero` by themselves the first time you start this version. If you
  go back to 0.4.3 after that, it starts with default settings; your data is safe in the new
  folder.
- The documentation moved to GitHub, and there's a promo video.

## 0.4.3 Beta (2 November 2026)

- Fixed the dark stripe beside the tools that 0.4.2 brought along. Sorry about that.
- Two plugins to download: **Pixel Cleanup** (stray pixels, soft edges, drop shadow, inner
  outline) and **Color Tools** (replace a color, shift the hue, lighten, darken).

## 0.4.2 Beta (2 November 2026)

- The tool strip sits on an even grid.
- Fixed: if an export crashed, its window waited forever. Now it tells you.
- The log says which file was opened, saved or exported, and why something failed.
- We ran tens of thousands of random edits through undo, redo and saving, and fed the reader
  over a thousand damaged projects. Nothing broke.

## 0.4.1 Beta (1 November 2026)

The first public version with everything from 0.4.0.

- Exports are big enough to see: small sprites are enlarged to at least 512 px, still sharp.
  Turn off **Auto size** if you want the original pixels.
- Two fingers on a touchpad move the view, and pinching zooms smoothly.
- Much faster: animated GIFs 4–5×, opening and saving big projects up to 3.7×. Filling a huge
  canvas no longer eats 50 MB of undo memory.
- Fixed: the Settings window stretched across the whole screen on the Themes page.

## 0.4.0 Beta (30 October 2026)

The big one. It wasn't released separately, so get 0.4.1 or newer.

- **Canvas:** Canvas Size with an anchor, a Crop tool, Crop to Selection.
- **Layers:** opacity, duplicate, merge down, lock, alpha lock.
- **Autosave.** If Kagero or your computer crashes, the next start offers your work back. The
  copies never touch your own files.
- **Frame tags:** name a range of frames, loop it, export just that part.
- **Selections:** Lasso, Magic Wand, add, subtract, intersect, invert.
- **Drawing:** Ellipse, Polygon, symmetry, dithering, round and custom brushes, Fill with
  tolerance.
- **Color:** type HEX or RGBA values, convert an image to a palette.
- **Export:** animated WebP and packed sprite sheets.
- **Themes**, including your own, and **plugins** written in Lua that run in a sandbox.
- An installer and a proper program icon.

Projects with see-through layers use a newer file format (version 3). All others still open in
Kagero 0.3.

## 0.3.8 Beta (29 October 2026)

- Change any shortcut in **Settings → Shortcuts**.
- New Settings window, and a New Image window with presets.
- First experiments: pixel font, pixel-perfect pencil, tiled view.
- Clearer icons. Fill is a paint bucket now, as it should be.
- Fixed: Discord could keep Kagero waiting for half a minute.

## 0.3.7 Beta (29 October 2026)

- Fixed: the Export window was taller than a 1080p screen, with the Export button out of
  reach.

## 0.3.6 Beta (29 October 2026)

- Kagero draws its own title bar.
- The old interface font is back as the default. The pixel font is an option.
- Fixed: Kagero said it was maximized, but wasn't.

## 0.3.5 Beta (28 October 2026)

- The pixel look: square corners, hard shadows, 31 redrawn icons.
- Kagero Pixel, our own font.
- Fixed: the Discord status had no pictures.

## 0.3.0 Beta (28 October 2026)

- The Export window: PNG, JPEG, WebP, animated GIF and sprite sheets with JSON for game
  engines, all with a live preview.
- Rectangle selection: move, copy, flip, rotate.
- Several palettes, with GIMP `.gpl` and HEX files.

## 0.2.0 Beta (27 October 2026)

- Animation: frames, a timeline, real-time preview, onion skin.
- Updates from within the program, checked with a signature and easy to roll back.
- Discord status, private unless you say otherwise.

## 0.1.0 Alpha (27 October 2026)

The first version: basic drawing tools, layers, undo, `.kgr` projects, PNG in and out.
