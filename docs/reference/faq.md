# FAQ & troubleshooting

<details>

<summary>Windows says "Windows protected your PC" when I start Kagero.</summary>

SmartScreen warns about apps without a paid code-signing certificate. Click
**More info → Run anyway**. You can check that the download is genuine with its
signature — see [Verify the download](../getting-started/installation.md#verify-the-download).

</details>

<details>

<summary>Kagero doesn't start, or the window stays black.</summary>

Kagero needs OpenGL 2.0 or newer — update your graphics driver. If it still fails,
attach `%APPDATA%\KagiStudio\Kagero\kagero.log` to an issue.

</details>

<details>

<summary>Why can't I draw?</summary>

The active layer is hidden or locked, the animation preview is playing, or there is a
selection somewhere else: tools paint only inside it. The status bar says which. Press
<kbd>Esc</kbd> to deselect.

</details>

<details>

<summary>Where is the Export button?</summary>

<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd> opens the Export dialog; **Export** is at
its bottom right. On small screens the options scroll, and the button stays visible.

</details>

<details>

<summary>My exported image is tiny.</summary>

Kagero exports images and animations with **Auto size**: small sprites are enlarged
until their longest side is at least 512 px. If you turned Auto size off, the image is
exported at the scale you picked, and 100 % keeps the original pixels: a 10×10 sprite
stays 10×10. Turn Auto size back on, or pick a larger scale, in the Export dialog.
See [Export](../export/export.md#frames-layers-scale).

</details>

<details>

<summary>My GIF colors or transparency look different.</summary>

GIF has at most 255 colors plus one transparent color, and no semi-transparency. See
[Animated GIF](../export/animated-export.md#colors-and-transparency) for the
options that control both.

</details>

<details>

<summary>Is onion skin saved in my project or exported?</summary>

No. It's only a drawing aid; projects and exports contain only your real pixels.

</details>

<details>

<summary>"Install and Restart" is grey.</summary>

Installing needs an official build in a folder you can write to. Move Kagero out of
`C:\Program Files` (for example to `%LOCALAPPDATA%\Programs\Kagero`), or install the
update by hand. See [Install & update](../getting-started/installation.md#update).

</details>

<details>

<summary>The text is too small / I'd like the pixel font.</summary>

**Settings → Appearance → Interface size** makes everything larger, up to 200%. Kagero's
own bitmap font can be turned on in **Settings → Experimental → Pixel font**.

</details>

<details>

<summary>I click a palette on the website and nothing happens.</summary>

Your browser may have blocked the link once; look for "Open Kagero?" near the address bar.
With a portable copy, turn on **Settings → General → Install palettes from the website**
first. You can also download the palette as a file and use **Import Palette…**

</details>

<details>

<summary>My pen draws, but pressure does nothing.</summary>

Kagero reads pressure through Windows Ink. Turn on **Windows Ink** in your tablet's own
settings, and check **Settings → Input → Pen pressure**. At a brush size of 1 px there is
nothing to make thinner.

</details>

<details>

<summary>Does Kagero need the internet or a Discord account?</summary>

No. Everything works offline; update checks and Discord Rich Presence are optional.

</details>

<details>

<summary>Is Kagero related to Aseprite?</summary>

No. Kagero is an independent project by Kagi Studio. It follows the general workflow of
sprite editors, but its code, design, icons and font are its own.

</details>

<details>

<summary>Where do I report bugs or suggest features?</summary>

On the [GitHub issue tracker](https://github.com/senzukisu/kagero/issues). Please attach
the log file if Kagero misbehaved.

</details>
