# Settings

**File → Settings…** or <kbd>Ctrl</kbd>+<kbd>,</kbd>. Changes apply immediately and are
saved automatically.

* **Search** at the top finds an option on any page; you can change it right in the results.
* **Reset Page** puts one page back to its defaults, after a second click. It never touches
  your palettes, brushes, themes, plugins or recent files.

## General

<img src="../images/settings-general.png" alt="Settings, General page: panels, autosave and website options">

* Show the **timeline** and the **colors and layers** panel.
* **Autosave**: see [Autosave and recovery](#autosave-and-recovery) below.
* **Install palettes from the website**: whether this copy of Kagero opens
  [palette links](../draw/palettes.md#palettes-from-the-website). The installer turns it on.

## Appearance

<img src="../images/settings-appearance.png" alt="Settings, Appearance page: interface size, reduce motion and theme cards">

* **Interface size**: 100% to 200%, on top of the Windows display scale. The canvas stays
  sharp.
* **Reduce motion**: no moving selection outline, pulsing badge or eased transitions.
* **Themes**: see [Themes](themes.md).

## Drawing

<img src="../images/settings-drawing.png" alt="Settings, Drawing page: pixel grid, custom grid, pixel-perfect strokes and onion skin">

* **Pixel grid** and **Custom grid** with a cell size of 2 to 512 px. Grids are never
  exported.
* **Pixel-perfect strokes** for 1 px lines.
* **Onion skin**: previous and next frame, opacity 5–90%.

## Input

<img src="../images/settings-input.png" alt="Settings, Input page: scrolling, pen pressure and touchscreen options">

* **Scrolling over the canvas**: *Automatic* zooms with a mouse wheel and moves the view with
  a touchpad. If your device is mistaken for the other kind, choose what scrolling should do.
  Pinching and <kbd>Ctrl</kbd>+wheel always zoom.
* **Pen pressure changes the brush size.**
* **One finger moves the view**: only the pen and the mouse draw.
* **Tap to undo**: two fingers undo, three redo.

## Shortcuts

<img src="../images/settings-shortcuts.png" alt="Settings, Shortcuts page: actions grouped by Files, Edit, Tools and more, each with its key, a restore and a remove button">

See [Changing shortcuts](#changing-shortcuts) below.

## Updates

<img src="../images/settings-updates.png" alt="Settings, Updates page">

Check, download and install new versions, choose how often Kagero looks for them, or go back
to the previous one. How it works: [Install & update](../getting-started/installation.md#update).

## Experimental

<img src="../images/settings-experimental.png" alt="Settings, Experimental page: pixel font, smooth strokes, tiled view, preview window and reference image">

See [Experimental features](#experimental-features) below.

## Plugins

<img src="../images/settings-plugins.png" alt="Settings, Plugins page: the safety note, the list of installed plugins and the buttons to manage them">

Plugins add commands written in Lua. They run in a sandbox and start turned off. See
[Plugins](../plugins/README.md).

## Discord

<img src="../images/settings-discord.png" alt="Settings, Discord page: connection and privacy options">

See [Discord Rich Presence](#discord-rich-presence) below.

## Changing shortcuts

Every shortcut can be changed in **Settings → Shortcuts**.

1. Click the key next to an action — it shows **Press keys…**.
2. Press the new combination, e.g. <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>P</kbd>.
   <kbd>Esc</kbd> cancels.

* If the key already belongs to another action, it moves to the new one and the page
  says which action lost it.
* **↺** restores one default, **×** removes a key, **Reset Page** restores every default.
* **Search** filters by action name or key.
* Menus and tooltips always show your current keys.

Some keys can't be changed: <kbd>Ctrl</kbd>+<kbd>C</kbd>/<kbd>X</kbd>/<kbd>V</kbd>
(Windows sends them as clipboard actions), <kbd>Esc</kbd>, <kbd>Space</kbd> (hold to
pan) and the arrow keys (nudge the selection or change frames). They're listed under
*Fixed keys*. Your changes are saved in the settings file; only the differences from
the defaults are stored.

## Experimental features

These features are switched on only in **Settings → Experimental**. All of them
start turned off. They're still being tested and may change in a later version; your projects
are never affected.

| Feature | What it does |
|---------|--------------|
| **Pixel font** | Kagero Pixel, Kagero's own bitmap font, for the whole interface — always drawn on whole screen pixels. |
| **Smooth strokes** (0–10) | The Pencil and the Eraser follow the pointer as if pulled on a short string. The higher the number, the longer the string and the calmer the line. |
| **Tiled view** | Shows the image repeated around itself, dimmed, to check seamless tiles and patterns. View only — the copies are never drawn on or exported. |
| **Preview window** | A small window with the image at 1× to 8×, so you see the sprite at its real size while you work zoomed in. It plays along with the animation preview. |
| **Reference image** | A window with any picture (PNG, JPEG, WebP or GIF) beside your canvas. Click the picture to pick a color. It isn't saved in the project. |

<img src="../images/tiled-view.png" alt="Tiled view: the sprite in the middle with dimmed copies repeated around it">

*Tiled view: the image in the middle, dimmed copies around it.*

## Autosave and recovery

While a document has unsaved changes, Kagero writes a copy of it every **2 minutes**.
You can change the interval (1–60 minutes) or turn autosave off in Settings → General.

* Copies go to `%APPDATA%\KagiStudio\Kagero\recovery`, never next to or over your
  project (**Open Recovery Folder** shows them).
* A copy is deleted when you save, or when you close the document on purpose.
* If Kagero closes unexpectedly, the next start lists every copy with its name, original
  path and time:
  * **Open Recovered** opens it as an unsaved document;
  * **Open Original** opens the project file;
  * **Delete Copy** throws it away;
  * **Later** keeps the copies.
* **File → Recover Projects…** shows the list again any time. Copies of another
  Kagero that is still running are never offered.
* At most 10 copies and 512 MB are kept; the oldest go first.

Autosave lowers the risk of losing work, but it can't promise recovery after every
possible failure, so keep saving your projects.

## Discord Rich Presence

When the **Discord desktop app** runs on the same computer, Kagero can show what you're
doing in your Discord profile — no login, token or password.

| You are… | Discord shows |
|----------|---------------|
| On the start screen | *Browsing the Workshop* · *Ready to Create* |
| Editing a single image | *Creating Pixel Art* · *Editing a Sprite* |
| Editing an animation | *Animating Sprites* · *Animating* |
| Watching the preview | *Previewing Animation* · *Animating* |
| In the Export dialog | *Exporting Sprites* · *Getting game-ready* |

…with the Kagero flame, an activity icon, the elapsed time and a **Get Kagero** button
that links to the download page.

> [!TIP]
> **Private by default.** Kagero shares only the general activity. The project name is
> shared only if you turn on **Show the project name** — and then only the file name,
> never the folder, your Windows user name or anything from the image.

Options: enable/disable, show what I'm doing, show the project name, show elapsed time,
show the "Get Kagero" button, reconnect automatically, clear my status when turned off,
and **Connect / Retry** / **Disconnect** with a live connection status.

| Problem | Fix |
|---------|-----|
| *Not connected — Discord desktop app is not running* | Start the Discord app; the browser version can't be detected |
| *Discord didn't answer in time* | Discord is busy; Kagero retries by itself, or press **Connect / Retry** |
| Connected, but nothing in the profile | Discord → User Settings → *Activity Privacy* → share your activity |
| Discord runs as administrator | Run Kagero and Discord at the same permission level |

## Where settings are stored

`%APPDATA%\KagiStudio\Kagero\config.json` — recent files, palettes, layout, onion skin,
preview timing, export, shortcuts, brushes, input, experimental, autosave, theme, enabled
plugins, update and Discord preferences. Deleting it resets everything. If the file is
damaged, Kagero starts with defaults and keeps the old one as `config.json.bad`.

Next to it are the `recovery`, `themes`, `plugins` and `fonts` folders. Uninstalling Kagero keeps
all of them.
