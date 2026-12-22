# Plan for 0.5: Precise drawing

This is the working plan for the next feature version: what changes in the code, in which
order, and how we know each part is finished. The short version for users is in the
[roadmap](../about/roadmap.md#05-precise-drawing). Nothing on this page is in 0.4.5.

**Goal:** drawing does exactly what you expect, especially inside a selection, and
every option is easy to find.

**Status:** planned; work hasn't started.

**No new file format.** Everything here is either editing behavior or a setting, so a
`.kgr` project saved in 0.5 still opens in 0.4.x.

## Order of work

| Step | Feature | Size | Why in this order |
|------|---------|------|-------------------|
| 1 | [Tools respect the selection](#1-tools-respect-the-selection) | Small | One place in the code; everything else is tested on top of it |
| 2 | [Drag any selection](#2-drag-any-selection) | Small | The editor can already do it; only the canvas is missing |
| 3 | [Pixel-perfect pencil as a normal option](#3-pixel-perfect-pencil) | Small | Moves a setting, so its migration should be tested early |
| 4 | [Brush library](#4-brush-library) | Medium | New stored data and new UI |
| 5 | [Better Settings](#5-better-settings) | Medium | After steps 3 and 4, when it's known which options exist |
| 6 | [Custom grid](#6-custom-grid) | Medium | Independent of the rest; can move to 0.5.1 if time runs out |

Each step is a change of its own, with tests and docs, and leaves `main` releasable.

## 1. Tools respect the selection

**Today:** only Fill checks the selection. Pencil, Eraser, Line, Rectangle, Ellipse and
Polygon all paint through `Editor::stamp` in `src/editor/mod.rs`, which doesn't.

**Change:** `stamp` skips every pixel outside the selection, next to the existing dither
check and before the original color is remembered. Because brushes, symmetry, dithering
and filled polygons already go through `stamp`, they follow without changes of their own.

**Watch out for:**

- Symmetry: each mirrored pixel is checked by itself, not only the one under the cursor.
- A forgotten selection makes the pencil look broken. When a whole stroke paints nothing
  because it's outside, the status bar should say so and name the Deselect shortcut.
- Speed: `stamp` runs for every pixel of a stroke. Without a selection there must be no
  measurable cost ("pencil stroke" in the benchmark).

**Done when** unit tests cover every tool with a rectangle and a lasso-shaped selection,
with symmetry on and off, and undo restores the image exactly.

## 2. Drag any selection

**Today:** `Editor::move_selection` already moves a selection of any shape, and the
canvas already previews one. But `src/ui/canvas.rs` starts a move only for the Rectangle
Select tool.

**Change:** Lasso and Magic Wand use the same drag when the pointer goes down inside the
selection in Replace mode. <kbd>Ctrl</kbd>+drag moves only the outline, as it does now.

**Watch out for:** a click without movement must keep its present meaning (the wand
selects again, the lasso deselects), so the decision is made on release, not on press.

**Done when** all three tools share one code path for moving, and tests cover click, drag
and <kbd>Ctrl</kbd>+drag for each.

## 3. Pixel-perfect pencil

**Today:** a switch in **Settings → Experimental**, stored as
`experimental.pixel_perfect`.

**Change:** a checkbox in the tool options of Pencil and Eraser, active at 1 px. The
stored value moves out of `experimental`, in the same way the pixel font setting once
moved in: read the old place once, write only the new one.

**Done when** a 0.4.5 settings file with the switch on opens in 0.5 with the option on.

## 4. Brush library

**Today:** **Edit → Use Selection as Brush** makes one tip (`CustomBrush`, up to 64×64).
It lives in memory and is lost when Kagero closes.

**Change:**

- Keep up to 64 brushes with a name. Choose one in the brush shape list; rename and
  delete there too.
- Store each as width, height and one bit per pixel. A list of coordinates, as in
  memory, could outgrow the 1 MiB limit of the settings file.
- Check every loaded brush (size, number of bits, not empty) and skip bad ones, as is
  done for palettes.

**Done when** brushes survive a restart, and a damaged entry neither stops Kagero from
starting nor removes the other brushes.

## 5. Better Settings

**Today:** seven pages in `src/ui/settings/`. What gets in the way:

- General mixes the workspace, autosave and onion skin on one long page.
- Themes are under **Labs**, next to unfinished features, although they are finished.
- Only Shortcuts has a search. The other options have to be found by looking.
- Only Shortcuts can be reset.
- General names <kbd>F7</kbd>, <kbd>F8</kbd>, <kbd>Ctrl</kbd>+<kbd>G</kbd> and
  <kbd>O</kbd> in fixed text, which is wrong once those shortcuts are changed.

**New pages:**

| Group | Page | Contents |
|-------|------|----------|
| App | General | Panels, autosave and recovery |
| App | Appearance | Themes, reduce motion, pixel font (marked as experimental) |
| App | Canvas & drawing | Pixel grid, custom grid, tiled view (marked as experimental), onion skin |
| App | Shortcuts | As now |
| App | Updates | As now |
| Extras | Plugins | As now |
| Extras | Discord | As now |

The Experimental page goes away: what is still being tested carries a small
"Experimental" mark where it belongs.

**Change, in this order:**

1. Shortcut names in hints come from the keymap, as menus and tooltips already do.
2. Move the options to the new pages. Only their place changes: the names in the
   settings file stay the same, so nothing is lost and 0.4.5 can still read it.
3. A search field above the side menu. It lists matching options from every page; a
   click opens the page and marks the option.
4. **Reset this page**, with a confirmation. It never touches recent files, palettes,
   brushes, installed plugins or your own themes.
5. The window remembers the last open page until Kagero closes.

**Watch out for:** the search needs one list of all options. A test must fail when an
option is on a page but missing from that list, or the search will slowly go stale.

**Done when** every option is found by its name, a reset changes only its own page, and
the window still fits on a small screen (tests cover all three).

## 6. Custom grid

**Today:** the pixel grid, drawn by `paint_grid` in `src/ui/canvas.rs` from a minimum
zoom up.

**Change:** a second grid with its own cell width and height (default 16×16, off), drawn
stronger than the pixel grid and visible at lower zoom. A command in **View** with its
own shortcut, and the size in **Settings → Canvas & drawing**. View only: never exported.

**Watch out for:** lines must stay on whole screen pixels at every zoom and display
scale, and must not turn into a solid area when zoomed far out.

**Done when** the line positions are covered by tests at several zoom levels.

## Decided

- The selection limits drawing **always**, without a switch. This matches Fill and what
  other pixel editors do.
- Settings keep the present window with a side menu. No separate "advanced" mode.
- Snapping to the custom grid is **not** part of 0.5.

## Before release

- [ ] The first three rows of [Known limitations](../about/roadmap.md#known-limitations)
      are gone.
- [ ] Settings from 0.4.5 load without losing anything, and links in the docs name the
      new Settings pages.
- [ ] The benchmark shows no slowdown against 0.4.5.
- [ ] Docs updated: tools, selection, settings, shortcuts, and their screenshots.
- [ ] The usual [checks](contributing.md#checks) pass.
