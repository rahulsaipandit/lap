# Import & Organize

Import & Organize **copies** supported photos, videos and RAW files from a source folder into an
album, either sorted by date or mirroring the source folder structure. The source is only read,
never moved or modified.

File contents are copied byte for byte, so EXIF, GPS and embedded XMP are untouched. In this fork
the copy also keeps the source's Last Modified, Last Accessed and (on Windows) Created times. See
[File properties](#file-properties).

## How it works

Code: `import_and_organize` in `src-tauri/src/t_utils.rs`, called from the Tauri command of the
same name in `src-tauri/src/t_cmds.rs`.

1. **Validation.** The source must be a folder. The destination must be inside an album. The
   source and destination can't contain one another.
2. **Scan.** It walks the source recursively, skipping hidden entries, and keeps only supported
   photo, video and RAW types. Online-only (cloud placeholder) files are counted as failed and
   skipped.
3. **Pairing.** With "group RAW+JPEG pairs" on, RAW+JPEG and Live Photo pairs are grouped so they
   land in the same folder with a shared name.
4. **Target folder.** The layout option decides:
   - `day` → `YYYY/YYYY-MM-DD`, `month` → `YYYY/YYYY-MM`, `year` → `YYYY`.
   - `structure` mirrors the source folder's name and its subfolders instead of using dates.
   - **Date used for the date layouts**, in order: the XMP sidecar capture time (if XMP import is
     enabled and a sidecar exists), then EXIF `DateTimeOriginal`, the video metadata date, or the
     RAW timestamp, and finally the file's Last Modified time
     (`AFile::capture_timestamp_with_raw_info` in `t_sqlite.rs`).
   - A file whose date can't be determined is counted as failed.
5. **Duplicate check.** Inside the target folder, files of the same size are compared
   byte for byte, including their sidecars. An identical file is skipped but still indexed. A file
   with the same name but different content gets a numeric suffix such as `(1)`.
6. **Copy.** The destination is reserved atomically (`create_new`), so concurrent imports can't
   overwrite each other. The bytes are streamed across (`copy_import_file_to`), then permissions
   and timestamps are applied.
7. **Sidecars and database.** Apple `.aae` and XMP sidecars are copied alongside, renamed to match
   the final destination name. Folders and files are added to the database. If a step fails, the
   partial copy is rolled back. Progress is reported, and an import can be cancelled and resumed.

## File properties

| Property | Preserved? | Notes |
|---|---|---|
| EXIF, GPS, embedded XMP, pixels | Yes | Bytes are copied unchanged; nothing is re-encoded |
| Permissions | Yes | Applied after the copy |
| Photo/video Last Modified | Yes (fork) | Stamped from the source after the copy |
| Photo/video Last Accessed | Yes (fork) | Same as above |
| Photo/video Created | Yes on Windows (fork) | Uses `FileTimesExt::set_created`, which is Windows only |
| XMP sidecar Last Modified | Yes | `copy_new` in `metadata/files.rs` sets it |
| `.aae` sidecar times | Windows only | Uses `fs::copy`, which keeps times on Windows but not on Linux/macOS |

Notes:

- **Best effort.** If a filesystem refuses to set timestamps, the import still succeeds and a
  warning is printed to stderr. The dates are then not preserved on that drive.
- **The phone-to-PC step is not covered.** Lap only sees the files after you copy them off the
  phone. Windows Explorer and MTP transfers can reset or alter modified dates before Lap
  runs. If the dates matter, check them after that step, or copy with a tool that keeps them.
- **Sorting is stable.** Because Last Modified is the last-resort capture date, files without
  EXIF (some phone videos, screenshots) now sort the same way on a later re-scan or re-import.

## Fork change

Upstream `copy_import_file_to` did not set any times, so every imported copy got the import time.
This fork stamps the source times onto the copy.

- **Code:** `copy_import_file_to` in `src-tauri/src/t_utils.rs`, marked `RP-CUSTOM`. It also
  serves the RAW+JPEG and Live Photo pair copies.
- **Test:** `import_copy_preserves_modified_time` in `t_utils.rs` checks that the Last Modified
  time survives a copy. Created time is not covered by a test.
- **Run it:** `cargo test import_copy_preserves_modified_time` from `src-tauri`.
- **Fork log:** see the 2026-11-26 row in [fork-history.md](../fork-history.md).
