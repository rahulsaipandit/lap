# Custom (non-upstream) changes

Our fork's changes are tagged in code with `RP-CUSTOM[<id>]`. Before/after an upstream
sync, run `git grep "RP-CUSTOM"` to find every spot to preserve or re-apply.
Block edits use `BEGIN`/`END` markers; single-line edits carry the tag in an adjacent comment.

## hover-checkbox — Google Photos-style multi-select

Hover a thumbnail to reveal a top-left checkbox; clicking it enters select mode.
Right-click behaviour in select mode is unchanged upstream behaviour (acts on the selection
if the photo is in it, otherwise selects just that photo).

| File | What differs from upstream |
|------|----------------------------|
| `src-vite/src/components/Thumbnail.vue` | Checkbox moved top-right → top-left, rendered outside select mode too (visible on hover); status-badge container shifts right in select mode. |
| `src-vite/src/components/Content.vue` | `handleItemSelectToggled`: block at the top that enters select mode when the event arrives outside it (Shift extends from the focused item). |

Upstream sync tip: if upstream rewrites the thumbnail checkbox, keep our template block and
the `handleItemSelectToggled` guard; both are self-contained.

## create-gif — Create GIF from selected images

Right-click a multi-selection and choose **Create GIF...**. Enabled for 2+ local images
(videos, mixed, cloud-only and unavailable files disable it). Images are used in list order,
shown 0.5 s each, looping forever. On success a toast says
`The GIF '<name>' was successfully created`; failures show an error toast.

Output: `animation_<YYYYMMDD_HHMMSS>.gif` in the folder of the first image (a `_2`, `_3`...
suffix is added if the name exists). Source images are only read. The canvas is the first
image's **native resolution, no size cap** (the user's explicit choice; an earlier 800 px cap was
reverted). Other images are fitted inside it and padded in black. Expect large files; GIF also
limits each frame to 256 colours. See the DESIGN DECISION comment in `t_gif.rs`.

| File | What differs from upstream |
|------|----------------------------|
| `src-tauri/src/t_gif.rs` | New file: `create_gif_from_images` command. Builds an FFmpeg concat list in the temp dir (unique name), runs `scale,pad,fps` + `palettegen`/`paletteuse` with `-reinit_filter 0` (needed: mixed image sizes otherwise restart the filter graph and drop frames), 600 s timeout, deletes the temp list and any partial GIF on failure. Canvas honours EXIF orientation. |
| `src-tauri/src/t_video.rs` | `ffmpeg_command` made `pub(crate)` to reuse the sidecar lookup. |
| `src-tauri/src/main.rs` | `mod t_gif;` and the command registration. |
| `src-vite/src/common/api.js` | `createGifFromImages` wrapper. |
| `src-vite/src/common/fileMenu.ts` | `create-gif` item in `buildSelectionMenu`, after Create collage. |
| `src-vite/src/common/availability.ts` | `create-gif` added to the original/local-content action sets. |
| `src-vite/src/components/Content.vue` | `createGifFromSelection` + `'create-gif'` in `actionMap`; `createGifFromImages` import. |
| `src-vite/src/locales/en.json` | `menu.file.create_gif`, `create_gif_need_two`, `create_gif_working`, `create_gif_success`, `create_gif_failed` (JSON has no comments, so no `RP-CUSTOM` tag; other locales fall back to English). |

### GIF settings (Settings > Advanced > GIF)

The values above are user-adjustable. Defaults reproduce the original behaviour, so nothing
changes until the user edits them.

| Setting (`config.settings.gif.*`) | Default | Range / options |
|---|---|---|
| `frameSeconds` — time each image is shown | `0.5` | 0.1 - 10 s (rounded to 0.01) |
| `loopForever` | `true` | off = play once (`-loop -1`) |
| `maxSide` — longest side in px | `0` (original size) | 0, 3840, 1920, 1280, 800, 480; shrinks only, never enlarges |
| `padColor` | `black` | `black` / `white` |

Wiring: `Settings.vue` edits `config.settings.gif` and emits `settings-gif-changed`; `main.js`
(main window only) applies it; `Content.vue` passes `{ ...config.settings.gif }` to
`create_gif_from_images`, which deserializes it into `GifOptions` (camelCase) and `sanitized()`
clamps it (NaN/out-of-range/unknown colour fall back to safe values). Defaults live in three
places that must match: `configStore.js`, `GIF_DEFAULTS` in `Settings.vue`, `GifOptions::default()`.
Strings: `settings.advanced.gif.*` in `en.json` (other locales fall back to English).
The default `maxSide: 0` is the user's explicit choice; do not change it to a cap (see the
DESIGN DECISION comment in `t_gif.rs`).

Upstream sync tip: if `ffmpeg_command` is renamed or removed upstream, update `t_gif.rs`.
Uses the same bundled FFmpeg as video thumbnails, so no new dependency.

## multi-select-menu — right-click menu rules for selections

| File | What differs from upstream |
|------|----------------------------|
| `src-vite/src/common/fileMenu.ts` | In `buildSelectionMenu`: **Send to Smart Photos** requires an all-image selection (`kind !== 'image'` disables); **Create montage** is disabled for video-only selections. |
| `src-vite/src/components/Content.vue` | `singleSelectedFile` / `singleSelectionMenuItems` block (BEGIN/END) plus a small switch in `handleSelectionContextMenu`: with exactly one photo ticked, right-click shows the full single-photo menu. The selection panel still uses `selectionMenuItems`. |
