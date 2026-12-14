# Fork history (custom changes vs. upstream julyx10/lap)

Every change below is ours, not upstream's. Each is marked in code with a comment starting
`RP-CUSTOM` so it survives an upstream sync. Before/after a sync run:

```
git grep -n "RP-CUSTOM"
```

Newest first. Dates come from `git log` (author rahulsaipandit); uncommitted work uses the date
in its design doc or "uncommitted".

| Date | Change | Why (2 lines) | Code markers |
|------|--------|---------------|--------------|
| 2026-12-14 (uncommitted) | **GIF settings section** (Settings > Advanced > GIF) | The Create GIF values were hard-coded (0.5 s per image, loop forever, original size, black padding).<br>Now adjustable: time each image is shown (0.1-10 s), loop forever/once, max size (original or 3840/1920/1280/800/480 px), padding colour, plus Reset. Defaults keep the old behaviour; the backend re-validates every value. | `t_gif.rs` (`GifOptions`), `configStore.js` (`settings.gif`), `Settings.vue`, `main.js` (`settings-gif-changed`), `Content.vue`, `api.js`, `locales/en.json` (`settings.advanced.gif.*`) |
| 2026-11-26 (uncommitted) | **Create GIF from selected images** (right-click in multi-select) | Turn a set of selected photos into an animated GIF without leaving the app; a toast names the new file.<br>Runs the bundled FFmpeg (0.5 s per image, palette pass); writes `animation_<timestamp>.gif` beside the first image and never overwrites. Details in `docs/custom-changes.md`. | `t_gif.rs`, `t_video.rs` (`ffmpeg_command`), `fileMenu.ts`, `Content.vue` (`createGifFromSelection`), `api.js`, `availability.ts`, `locales/en.json` (`menu.file.create_gif*`) |
| 2026-11-26 (uncommitted) | **Import & Organize preserves file times** | Imported copies got the import time as modified/created, which breaks date-based sorting later.<br>`copy_import_file_to` now stamps the source's modified/accessed (and Windows created) times; best effort. | `t_utils.rs` (`copy_import_file_to`) |
| 2026-11-24 (uncommitted) | **One-click Trash button in viewer toolbar** | Deleting a photo opened from a double-click needed the ... menu first.<br>The trash icon now sits beside it and follows the trash/permanent-delete setting. | `MediaViewer.vue` (`RP-CUSTOM: one-click trash`) |
| 2026-11-25 (uncommitted) | **Viewer trash button wired to main-window delete** | The standalone viewer window had no `trash` handler, so the new toolbar button did nothing there.<br>It now sends `request-delete` to the main window, which reuses the normal delete flow (ignored in select mode). | `ImageViewer.vue`, `Content.vue` (`request-delete`) |
| 2026-11-23 (uncommitted) | **Multi-select right-click menu rules** | A single ticked photo (e.g. after the hover checkbox) now gets the full single-photo menu.<br>Montage is disabled for video-only selections and Send to Smart Photos needs an all-image selection. | `Content.vue`, `fileMenu.ts` (`multi-select-menu`) |
| 2026-11-23 (uncommitted) | **Send to Smart Photos** (right-click copy into `<root>\<year>\<event>` tree; Settings root path) | Curate favourite photos into a separate year/event folder tree without touching the source library.<br>Copy-only by design; sources are never modified. See `docs/smart-photos-design.md`. | `t_smart_photos.rs`, `smartPhotos.ts` |
| uncommitted | **Blur finder improvements** (BlurryPane scope/scan rework, scan state) | Make the blurry-photo pane usable on large libraries and resumable.<br>Builds on the 2026-11-18 blur feature. | `t_blur.rs`, `BlurryPane.vue`, `Content.vue` |
| uncommitted | **Hover checkbox multi-select** (Google Photos style) | Hovering a thumbnail shows a top-left checkbox that enters select mode.<br>Faster multi-select than the upstream select-mode toggle. Details in `docs/custom-changes.md`. | `Thumbnail.vue`, `Content.vue` (`handleItemSelectToggled`) |
| uncommitted | **Tooltips on thumbnail badges** (tag, collection, Smart Photos) | Badges had no hover text (Smart Photos badge had a title but was pointer-events-none).<br>Generic names are used because the file row only has `has_tags`/`has_collections` booleans. | `Thumbnail.vue`, `locales/en.json`, `nl.json` (`menu.file.in_smart_photos`) |
| 2026-11-21 | Rotate-left + save rotation to file: UI polish; GetStarted guide refresh | Round out the rotation feature (left rotate, keep file modified date when writing EXIF).<br>Guide updated so new users can build and run the fork. | `t_cmds.rs`, `t_image.rs`, `rotation.ts` |
| 2026-11-20 | **Rotate-left button and "save rotation to file"** (EXIF Orientation, JPEG, lossless) | Upstream rotation only lived in the app DB, so Explorer and other apps showed the old orientation.<br>Writing the EXIF tag makes the rotation real without re-encoding pixels. | `t_cmds.rs` (`can_apply_file_rotation`), `t_image.rs` (`rotation_write_supported`), `rotation.ts` |
| 2026-11-19 | **Fix stale dedup results for deleted files; dedup pane scans on first load** | Files deleted outside Lap still appeared in duplicate groups, and the pane showed nothing until a manual rescan.<br>Now deleted files and their cached hashes are dropped, and the pane scans on open. | `t_dedup.rs`, `DedupPane.vue` |
| 2026-11-18 | Fix tests after migration 25; add test/run instructions | The blur-scan migration bumped `user_version` to 25, breaking migration tests that asserted 24.<br>Docs gained instructions on running them. | `t_migration.rs` |
| 2026-11-18 | **Stale-hash detection in dedup compares `file_size` as well as mtime** | A file edited in place with an unchanged mtime kept its old hash and was grouped wrongly.<br>Comparing size too catches these edits and forces a re-hash. | `t_dedup.rs` (`check_if_needs_hash`) |
| 2026-11-18 | Design/analysis docs in `docs/guide/` (design, indexing analysis); cleaned to only real code bugs | Capture how dedup/indexing works and which behaviours are real bugs versus documentation gaps.<br>Speculative issues were removed to keep the docs trustworthy. | docs only |
| 2026-11-18 | Merge of upstream/main (v0.4.0 era) | Routine upstream sync. Re-check every `RP-CUSTOM` marker after merges like this. | n/a |
| 2026-11-18 | **WIP: PromptFix AI fix, blur detection, face/cluster changes** | Find blurry photos (scan tables, migration 25) and offer an AI "fix" via the local PromptFix service.<br>Face clustering was reworked alongside; see `docs/guide/designDeBlur.md`, `Person_FaceRecognition.md`. | `t_blur.rs`, `t_migration.rs`, `t_cluster.rs`, `BlurryPane.vue`, `AiFixDialog.vue`, `promptfix_service/app.py` |
| 2026-08-07 | Fix `t_heif.rs` extern declarations left commented out after merge | `heif_image_handle_get_width/height` are called by merged code but their `extern "C"` declarations were commented out.<br>Re-enabled so the build links. | `t_heif.rs` |
| 2026-08-07 | Sync from main to fork branch (dedup docs) | Brought `DuplicateDetectionFeature.md` and `WinMergeRequirements.md` into the fork branch. | docs only |
| 2026-05-05 | **Separate, more visual duplicate detection pane (`DedupPane_2`)** | A WinMerge-style visual duplicate review separate from the built-in dedup.<br>Since superseded by upstream's Dedup pane (`DedupPane.vue`); `DedupPane_2.vue` no longer exists. Also touched macOS-only video/HEIF `use` tweaks. | none remaining (history only) |
| 2026-05-04 | README and `package.json` updates | Document the fork and its build steps. | docs only |

## Conventions

- Marker prefix: `RP-CUSTOM` (e.g. `// RP-CUSTOM: <one-line reason>`; Vue templates use
  `<!-- RP-CUSTOM: ... -->`). Block edits may use `BEGIN`/`END`.
- Add a row here whenever a custom change is made. See `CLAUDE.md`.
