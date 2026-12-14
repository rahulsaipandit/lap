# CLAUDE.md

Guidance for Claude Code (and other AI assistants) working in this repo.

## External repositories

- **Do NOT run code from any external repo.** Only READ it.
- This covers scripts, binaries, installers, build steps, package installs, and test suites from cloned or downloaded third-party repos.
- Reading, searching, and summarizing external code is fine. If something needs to be executed, tell the user what it does and ask first.

## Project

- Device notes live in `docs/` (for example `docs/AlexaShow5_1Gen.md`).
- `adb` is at `D:\Users\rahul\AppData\Local\Android\Sdk\platform-tools\adb.exe` (on PATH).

## Deleting files

- **All deletes go to the Recycle Bin. No exceptions.**
- Never use `rm` or `Remove-Item` (or any other permanent/hard-delete command) to delete a file or folder, under any circumstance.
- Always delete by sending to the Windows Recycle Bin instead (e.g. via PowerShell's `Shell.Application` COM object), so every delete is recoverable.

## Fork conventions (rahulsaipandit/lap, forked from julyx10/lap)

- This repo is a custom fork. Every change that is not upstream must carry a one-line code comment
  starting with `RP-CUSTOM` stating why (e.g. `// RP-CUSTOM: compare file_size as well as mtime`).
  Use `<!-- ... -->` in Vue templates and `#` in Python.
- Log each custom change (date, 2-line why, code markers) in `docs/fork-history.md`; longer
  per-feature notes live in `docs/custom-changes.md`.
- When syncing upstream, run `git grep -n "RP-CUSTOM"` before and after to make sure every
  custom change is preserved.
