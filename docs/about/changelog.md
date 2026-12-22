# Changelog

The complete, always up-to-date list is in
[CHANGELOG.md on GitHub](https://github.com/senzukisu/kagero/blob/main/CHANGELOG.md).

## 0.4.5 Beta — a fresh look (2026-12-22)

* **New look:** layer thumbnails, bigger color buttons, a new start screen and About
  window, sharper tool icons, and one style for all dialogs.
* **Faster:** animated GIFs export about 1.5× and sets of PNG files about 1.35× as fast.
* **Fixed:** the canvas could shift while drawing when the color numbers changed length.
* **Kagi Studio** is the new name of the studio. Your settings, palettes and plugins move
  to `%APPDATA%\KagiStudio\Kagero` by themselves.
* **Docs** now live on GitHub, with new screenshots and a reworked [roadmap](roadmap.md).

[Download 0.4.5](https://github.com/senzukisu/kagero/releases/tag/v0.4.5) ·
[Watch the video](https://github.com/senzukisu/kagero/releases/download/v0.4.5/kagero-promo.mp4)

## 0.4.3 Beta — bug fix and two plugins (2026-11-02)

* **Fixed:** the dark stripe beside the tool strip from 0.4.2.
* **New plugins**, attached to the release: **Pixel Cleanup** (remove stray pixels,
  harden soft edges, drop shadow, inner outline) and **Color Tools** (replace a color,
  shift hue, lighten, darken, pick the most used color). See
  [Plugins](../plugins/README.md#ready-made-plugins).

[Download 0.4.3](https://github.com/senzukisu/kagero/releases/tag/v0.4.3)

## 0.4.2 Beta — reliability and a tidier tool strip (2026-11-02)

* **Tool strip:** tools line up on an exact grid.
* **Fixed:** a crash inside an export no longer leaves the Export dialog waiting forever.
* **Better logs:** opening, saving and exporting write the file path, and failures the
  reason.
* **Tested harder:** thousands of random edits must undo, redo and save exactly; old
  projects of every format version and over a thousand damaged files are checked on
  every build.

[Download 0.4.2](https://github.com/senzukisu/kagero/releases/tag/v0.4.2)

## 0.4.1 Beta — performance, stability and code quality (2026-11-01)

The first published release with everything from 0.4.0 below.

* **Bigger exports by default:** small sprites are enlarged to at least 512 px (Auto
  size), still pixel-sharp. Ctrl+E follows the same setting.
* **Touchpads:** two-finger swipe moves the view, pinch zooms smoothly.
* **Faster:** animated GIF export 4–5×, compositing 2–3×, saving and opening projects up
  to about 3.7×. Big fills use almost no undo memory.
* **Fixed:** the Settings window no longer stretches on the Themes page.
* **Cleaner code:** unused code, an unused library and old images removed.

[Download 0.4.1](https://github.com/senzukisu/kagero/releases/tag/v0.4.1)

## 0.4.0 Beta — everyday comfort and pixel-artist tools (2026-10-30)

* **Canvas:** Canvas Size with an anchor, a Crop tool, and Crop to Selection.
* **Layers:** opacity, Duplicate, Merge Down, Lock and Alpha Lock.
* **Autosave and crash recovery** to a separate folder, never over your project.
* **Frame tags:** named frame ranges to loop, jump between and export.
* **Selections:** Lasso, Magic Wand, Add / Subtract / Intersect, and Invert; every edit
  follows the exact shape.
* **Drawing:** Ellipse and Polygon tools, symmetry, dithering, round and custom brushes,
  and Fill with tolerance.
* **Colors:** HEX/RGBA entry and Convert to Palette with a preview.
* **Export:** animated WebP and packed sprite sheets.
* **Themes** (4 built-in plus your own) and **plugins** (sandboxed Lua).
* **A program icon and an installer**; uninstalling keeps your data.

See *Known limitations* in [CHANGELOG.md](https://github.com/senzukisu/kagero/blob/main/CHANGELOG.md).

*0.4.0 was not published on its own; download 0.4.1.*

## 0.3.8 Beta — settings, shortcuts and experiments (2026-10-29)

* **Custom shortcuts** in Settings → Shortcuts: click a key, press the new one.
* **Redesigned Settings** with a side menu, and new **Experimental**, **Plugins** and
  **Themes** pages (the last two: coming soon).
* **Experimental features:** pixel font, pixel-perfect pencil, tiled view.
* **Redesigned New Image** with named presets, size swap, background swatches and a
  preview.
* **Clearer icons** for Fill, Swap Colors, Onion Skin and Move Frame, plus new
  settings icons.
* **Help → Licenses**; the download now contains just the program.
* **Discord:** an Exporting status, a Get Kagero button, and no more long waits when
  Discord stalls.

[Download 0.3.8](https://github.com/senzukisu/kagero/releases/tag/v0.3.8)

## 0.3.7 Beta — hotfix (2026-10-29)

* **Fix**: the Export dialog could be taller than a 1080p screen, with its Export
  button out of reach. It now fits, and its options scroll when space is short.

[Download 0.3.7](https://github.com/senzukisu/kagero/releases/tag/v0.3.7)

## 0.3.6 Beta — the window update (2026-10-29)

* **Custom title bar** with the flame, menus, title and pixel window buttons; drag to
  move, double-click to maximize, resize from the edges.
* **Classic font is back** as the default, as large as in 0.3.0. Kagero Pixel (now
  larger and wider) is an experimental option in Settings → General.
* **Fix**: Kagero now really opens maximized, filling the screen.

[Download 0.3.6](https://github.com/senzukisu/kagero/releases/tag/v0.3.6)

## 0.3.5 Beta — pixel interface (2026-10-28)

* **Pixel interface**: square corners, hard drop shadows, bevelled buttons — Kagero now
  looks like the art you make in it.
* **Kagero Pixel**, Kagero's own pixel font (Latin, Cyrillic and interface symbols),
  about as large as before and always sharp at 100–200 % display scale.
* **New icons**: all 31 redrawn as colorful 16×16 pixel art; disabled icons fade to gray.
* **New About window** with the flame banner, links and shortcut keycaps.
* **Fix**: Discord Rich Presence now shows the Kagero flame and activity icons.
* **Fix**: Kagero now opens maximized (and remembers if you prefer a window, which then
  opens centered) instead of a small window off to the side.

[Download 0.3.5](https://github.com/senzukisu/kagero/releases/tag/v0.3.5)

## 0.3.0 Beta — export & sprite workflow (2026-10-28)

* **Export dialog** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>) with Image, Animation
  and Sprite Sheet tabs, live preview, background export with progress and cancel.
* **PNG, JPEG, lossless WebP**; integer scale 100–800 % or custom; current, selected
  or all frames; numbered names with overwrite confirmation.
* **Animated GIF** with real durations, loop or play-once, transparency threshold and
  exact colors (dithering optional).
* **Sprite sheets**: strips and grids, spacing, padding, trim, extrude, background,
  **Kagero JSON** and **JSON Hash** metadata.
* **Rectangle selection** (<kbd>M</kbd>): move, copy/cut/paste, delete, duplicate,
  flip and rotate — all undoable.
* **Palettes**: several palettes, GPL/HEX import and export, click-to-copy HEX, RGBA
  readout, recent colors, built-in Ember, Night Sakura and Misty Forest.
* `.kgr` format unchanged — 0.3 opens and writes the same projects as 0.2.

[Download 0.3.0](https://github.com/senzukisu/kagero/releases/tag/v0.3.0)

## 0.2.0 Beta — the animation update (2026-10-27)

* **Animation**: frames with per-frame layer images and durations; new, duplicate,
  delete and move frames — all undoable.
* **Timeline** with live thumbnails, resizable and collapsible.
* **Preview** in real time by frame durations or fixed FPS.
* **Onion skin** with warm/cool tints and adjustable opacity.
* **Export** the current frame or all frames as PNG.
* **`.kgr` format 2**; projects from 0.1 open automatically.
* **Updater** with signature verification, rollback and restore.
* **Discord Rich Presence**, private by default.
* Settings window, remembered layout, new shortcuts, readable pressed buttons,
  pixel-exact checkerboard.

[Download 0.2.0](https://github.com/senzukisu/kagero/releases/tag/v0.2.0)

## 0.1.0 Alpha (2026-10-27)

First public alpha: drawing tools, layers, undo/redo, `.kgr` projects, PNG import and
export, safe saving.
