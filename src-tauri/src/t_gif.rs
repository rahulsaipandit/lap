// RP-CUSTOM: "Create GIF from selected images"; entire file is fork-only.
//! Builds an animated GIF from a list of still images using the bundled FFmpeg sidecar.
//!
//! SOURCE IS STRICTLY READ-ONLY. The images are only read; the GIF is written as a new file
//! next to the first image and never overwrites an existing file.

use chrono::Local;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

// DESIGN DECISION (2026-11-26, chosen by the user): by DEFAULT the GIF canvas keeps the FIRST
// selected image's native resolution (`max_side == 0`, i.e. no cap).
//  - History: the first version capped the longest side at 800 px to keep files small. That was
//    decided without asking the user, shrank every photo (4000x3000 -> 800x600) and was reverted.
//  - Trade-off: full-size GIFs are large (roughly tens of MB for ~10 photos at 12 MP) and some
//    viewers struggle with them. Settings > Advanced > GIF now lets the user pick a cap, but the
//    default must stay "original size"; never reintroduce a default cap silently.
//  - Other images are fitted inside that canvas (never cropped) and padded, so a mixed-size set
//    keeps its aspect ratios.
//  - GIF itself is limited to 256 colours per frame; that is a format limit, not a setting.
const GIF_TIMEOUT_SECS: u64 = 600; // full-resolution frames are slow to palette/encode

/// User-adjustable GIF settings (Settings > Advanced > GIF). Defaults reproduce the original,
/// pre-settings behaviour. Always call `sanitized()`: values come from the UI and are untrusted.
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GifOptions {
    /// Seconds each image is shown (the "transition time" between images). 0.1 - 10.
    pub frame_seconds: f64,
    /// true = repeat forever, false = play once.
    pub loop_forever: bool,
    /// Longest side of the canvas in pixels. 0 = keep the first image's original size.
    pub max_side: u32,
    /// Fill colour around images that don't match the canvas shape: "black" or "white".
    pub pad_color: String,
}

impl Default for GifOptions {
    fn default() -> Self {
        Self { frame_seconds: 0.5, loop_forever: true, max_side: 0, pad_color: "black".to_string() }
    }
}

impl GifOptions {
    const MIN_SECONDS: f64 = 0.1;
    const MAX_SECONDS: f64 = 10.0;
    const MIN_SIDE: u32 = 64;
    const MAX_SIDE: u32 = 16_384; // GIF canvas limit is 65535; this keeps FFmpeg memory sane

    /// Clamps every value into a safe range (NaN/inf fall back to the default).
    fn sanitized(mut self) -> Self {
        let default = Self::default();
        if !self.frame_seconds.is_finite() {
            self.frame_seconds = default.frame_seconds;
        }
        // GIF delays are stored in 1/100 s, so finer values would be rounded away anyway.
        self.frame_seconds = (self.frame_seconds.clamp(Self::MIN_SECONDS, Self::MAX_SECONDS) * 100.0).round() / 100.0;
        if self.max_side != 0 {
            self.max_side = self.max_side.clamp(Self::MIN_SIDE, Self::MAX_SIDE);
        }
        if self.pad_color != "white" {
            self.pad_color = default.pad_color;
        }
        self
    }
}

/// True when the EXIF Orientation turns the picture sideways (values 5-8), so width and height swap.
fn exif_swaps_axes(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else { return false };
    exif::Reader::new()
        .read_from_container(&mut std::io::BufReader::new(file))
        .ok()
        .and_then(|e| e.get_field(exif::Tag::Orientation, exif::In::PRIMARY).and_then(|f| f.value.get_uint(0)))
        .is_some_and(|o| (5..=8).contains(&o))
}

/// Canvas used when the first image's size can't be read (e.g. formats the `image` crate can't parse).
const FALLBACK_CANVAS: (u32, u32) = (1600, 1200);

/// Canvas = the first image's native size, orientation-aware, rounded down to even numbers
/// (GIF/FFmpeg scaling needs even sizes). `max_side` of 0 means no cap (the default, see the
/// DESIGN DECISION note at the top); otherwise the canvas is shrunk, never enlarged, to fit.
fn canvas_size(first: &Path, max_side: u32) -> (u32, u32) {
    let (mut w, mut h) = image::image_dimensions(first).unwrap_or(FALLBACK_CANVAS);
    if exif_swaps_axes(first) {
        std::mem::swap(&mut w, &mut h);
    }
    let scale = if max_side == 0 { 1.0 } else { (max_side as f64 / w.max(h) as f64).min(1.0) };
    let even = |v: u32| (((v as f64 * scale).round() as u32) & !1).max(2);
    (even(w), even(h))
}

/// A new, unused `<dir>\animation_<timestamp>[_n].gif` path.
fn unique_output_path(dir: &Path) -> PathBuf {
    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let first = dir.join(format!("animation_{stamp}.gif"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("animation_{stamp}_{n}.gif")))
        .find(|p| !p.exists())
        .expect("unbounded range")
}

/// One concat-demuxer entry. Backslashes become slashes and quotes are escaped.
fn concat_entry(path: &str) -> String {
    format!("file '{}'\n", path.replace('\\', "/").replace('\'', "'\\''"))
}

/// Creates a GIF from `paths` (2 or more images) and returns the new GIF's full path.
/// `options` are the Settings values; `None` uses the defaults.
#[tauri::command]
pub async fn create_gif_from_images(paths: Vec<String>, options: Option<GifOptions>) -> Result<String, String> {
    let opts = options.unwrap_or_default().sanitized();
    if paths.len() < 2 {
        return Err("Select at least two images".to_string());
    }
    for p in &paths {
        // A line break would let a file name inject its own directives into the concat list.
        if p.contains('\n') || p.contains('\r') {
            return Err("File names with line breaks are not supported".to_string());
        }
        crate::t_utils::require_local_content(Path::new(p)).map_err(|e| e.to_string())?;
    }

    let first = PathBuf::from(&paths[0]);
    let out_dir = first.parent().ok_or("Cannot find the folder of the first image")?.to_path_buf();
    let out_path = unique_output_path(&out_dir);
    let (cw, ch) = canvas_size(&first, opts.max_side);

    // Each image gets its own `duration`; FFmpeg 8 honours the last one, so no repeated entry
    // (a repeat would become an extra frame and show the last image twice as long).
    let mut list = String::new();
    for p in &paths {
        list.push_str(&concat_entry(p));
        list.push_str(&format!("duration {}\n", opts.frame_seconds));
    }

    let list_path = std::env::temp_dir().join(format!("lap_gif_{}.txt", uuid::Uuid::new_v4()));
    std::fs::write(&list_path, list).map_err(|e| format!("Cannot write temp list: {e}"))?;

    let filter = format!(
        "scale={cw}:{ch}:force_original_aspect_ratio=decrease,\
         pad={cw}:{ch}:(ow-iw)/2:(oh-ih)/2:color={pad},\
         fps={fps},split[a][b];[a]palettegen[p];[b][p]paletteuse",
        pad = opts.pad_color,
        fps = 1.0 / opts.frame_seconds
    );
    // ffmpeg: 0 = loop forever, -1 = play once.
    let loop_arg = if opts.loop_forever { "0" } else { "-1" };

    let mut cmd = crate::t_video::ffmpeg_command();
    // `-reinit_filter 0`: images differ in size, and without it FFmpeg rebuilds the filter graph at
    // every size change, which restarts fps/palettegen and drops frames (verified with 3 mixed sizes).
    cmd.args(["-hide_banner", "-loglevel", "error", "-n", "-reinit_filter", "0", "-f", "concat", "-safe", "0", "-i"])
        .arg(&list_path)
        .args(["-vf", &filter, "-loop", loop_arg])
        .arg(&out_path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(0x08000000); // no console window
    }

    let result = match cmd.spawn() {
        Ok(child) => tokio::time::timeout(Duration::from_secs(GIF_TIMEOUT_SECS), child.wait_with_output()).await,
        Err(e) => {
            let _ = std::fs::remove_file(&list_path);
            return Err(format!("Cannot start FFmpeg: {e}"));
        }
    };
    let _ = std::fs::remove_file(&list_path);

    match result {
        Ok(Ok(output)) if output.status.success() && out_path.exists() => {
            Ok(out_path.to_string_lossy().to_string())
        }
        Ok(Ok(output)) => {
            let _ = std::fs::remove_file(&out_path);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let msg = stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("FFmpeg failed");
            Err(msg.trim().to_string())
        }
        Ok(Err(e)) => Err(format!("FFmpeg failed: {e}")),
        Err(_) => {
            let _ = std::fs::remove_file(&out_path);
            Err("Creating the GIF timed out".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concat_entry_escapes_quotes_and_backslashes() {
        assert_eq!(concat_entry(r"C:\a\it's.jpg"), "file 'C:/a/it'\\''s.jpg'\n");
    }

    #[test]
    fn canvas_keeps_native_size_without_a_cap() {
        let dir = std::env::temp_dir().join(format!("lap_gif_canvas_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = dir.join("big.png");
        image::RgbImage::new(4001, 3000).save(&big).unwrap();
        // Far above the old 800 px cap; the odd width is rounded down to an even number.
        assert_eq!(canvas_size(&big, 0), (4000, 3000));
        // Unreadable/unknown image: a sane fallback, not a tiny canvas.
        assert_eq!(canvas_size(&dir.join("missing.heic"), 0), FALLBACK_CANVAS);
        // A user-chosen cap shrinks the canvas but keeps the aspect ratio...
        assert_eq!(canvas_size(&big, 1000), (1000, 750));
        // ...and never enlarges a smaller image.
        assert_eq!(canvas_size(&big, 9000), (4000, 3000));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn defaults_match_the_original_behaviour() {
        let d = GifOptions::default();
        assert_eq!((d.frame_seconds, d.loop_forever, d.max_side, d.pad_color.as_str()), (0.5, true, 0, "black"));
        assert_eq!(GifOptions::default().sanitized(), GifOptions::default());
    }

    #[test]
    fn options_are_clamped_to_safe_values() {
        let bad = GifOptions { frame_seconds: f64::NAN, loop_forever: false, max_side: 3, pad_color: "red; rm".into() }.sanitized();
        assert_eq!((bad.frame_seconds, bad.max_side, bad.pad_color.as_str()), (0.5, 64, "black"));
        let fast = GifOptions { frame_seconds: -5.0, ..Default::default() }.sanitized();
        assert_eq!(fast.frame_seconds, 0.1);
        let slow = GifOptions { frame_seconds: 999.0, max_side: 999_999, pad_color: "white".into(), ..Default::default() }.sanitized();
        assert_eq!((slow.frame_seconds, slow.max_side, slow.pad_color.as_str()), (10.0, 16_384, "white"));
        // 0 means "original size" and must survive sanitizing.
        assert_eq!(GifOptions { max_side: 0, ..Default::default() }.sanitized().max_side, 0);
    }

    #[test]
    fn options_parse_the_camel_case_json_sent_by_the_settings_ui() {
        let o: GifOptions = serde_json::from_str(r#"{"frameSeconds":1.5,"loopForever":false,"maxSide":800,"padColor":"white"}"#).unwrap();
        assert_eq!((o.frame_seconds, o.loop_forever, o.max_side, o.pad_color.as_str()), (1.5, false, 800, "white"));
        // Missing fields (older saved settings) fall back to the defaults.
        let partial: GifOptions = serde_json::from_str(r#"{"frameSeconds":2}"#).unwrap();
        assert_eq!((partial.loop_forever, partial.max_side), (true, 0));
    }

    #[test]
    fn unique_output_path_does_not_overwrite() {
        let dir = std::env::temp_dir().join(format!("lap_gif_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = unique_output_path(&dir);
        std::fs::write(&first, b"x").unwrap();
        let second = unique_output_path(&dir);
        assert_ne!(first, second);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
