# Plan for 0.6: Animation

The working plan for the next feature version: what changes in the code, in which order,
and how we know each part is finished. The short version for users is in the
[roadmap](../about/roadmap.md#06-animation). Work hasn't started.

**Goal:** animating takes fewer clicks, and existing animations can come in.

## Order of work

| Step | Feature | Size | Why in this order |
|------|---------|------|-------------------|
| 1 | Playback per tag | Small | A field on `FrameTag`; preview and export already know tags |
| 2 | More onion skin | Small | The canvas already blends one frame per side |
| 3 | GIF and sprite sheet import | Medium | New ways in, no new file format |
| 4 | `.aseprite` import | Medium | Uses the import window of step 3 |
| 5 | Animated PNG export | Small | One more encoder behind `ExportTarget` |
| 6 | Linked cels | Large | Changes the document, the history and the file format |

Each step is a change of its own, with tests and docs, and leaves `main` releasable. If
linked cels take too long, 0.6 ships without them.

## Notes for each step

1. **Playback per tag.** Forward, reverse or ping-pong. Stored as an optional field that
   older versions ignore, like tags themselves. Ping-pong doesn't show the end frames
   twice. *Done when* the preview and an exported GIF play the same order of frames.
2. **More onion skin.** 1–3 frames per side, fading with distance. *Done when* the
   benchmark shows no slowdown with the default of one frame.
3. **GIF and sprite sheet import.** Check sizes and the number of frames before memory is
   reserved, as the project reader does. For a sheet: cell size, spacing, padding, or
   Kagero's own JSON. *Done when* a sheet exported by Kagero opens again with every pixel
   and duration the same.
4. **`.aseprite` import.** Written from the public format description, without code from
   other programs. Unsupported parts (groups, blend modes, tilemaps) are listed after
   opening, never dropped silently. *Done when* damaged files can't crash the reader.
5. **Animated PNG.** Full transparency and exact timing. *Done when* browsers play it.
6. **Linked cels.** Several frames share one image; painting on it changes all of them;
   **Unlink** makes a copy. It needs `.kgr` version 4, written only when a project has
   linked cels. *Done when* the long-session test covers linking with exact undo.

## Before release

- [ ] The benchmark shows no slowdown against 0.5.
- [ ] Projects without linked cels still open in 0.5.
- [ ] The usual [checks](contributing.md#checks) pass.
