//! 🍓 STRAWBERRY Capture Daemon — clipboard capture + AI-to-AI handoff + Image OCR.
//!
//! Cross-platform core (Rust): Windows/macOS via arboard,
//! Linux auto-detects Wayland (wl-clipboard-rs) vs X11 (arboard).
//!
//! Run: ./target/release/strawberry-daemon

mod clip;
mod db;
mod handoff;
mod semantic;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::sync::LazyLock;
use strawberry_core::handoff as core_handoff;
use strawberry_core::ocr as core_ocr;
use strawberry_core::privacy::PrivacyPolicy;

/// Global privacy policy — constructed once, evaluated for every capture.
static PRIVACY: LazyLock<PrivacyPolicy> = LazyLock::new(PrivacyPolicy::new);

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // One-shot mode: `--save-once <kind> <text>` → DB insert + JSON, then exit.
    if args.len() >= 4 && args[1] == "--save-once" {
        let kind = Box::leak(args[2].clone().into_boxed_str());
        // ── PRIVACY SCREENING for --save-once ───────────────────────────
        let decision = PRIVACY.evaluate(&args[3]);
        if decision.is_blocked() {
            eprintln!("🔒 BLOCKED ({}). Not persisted.", decision.summary());
            std::process::exit(0);
        }
        let effective = if decision.needs_redaction() {
            println!("🔒 Redacting {} span(s) before persistence", decision.matches);
            PRIVACY.redact(&args[3])
        } else {
            args[3].clone()
        };
        match db::insert_capture(kind, &effective, std::path::Path::new("/tmp/sb-once.txt")) {
            Ok(id) => {
                println!("INSERTED {id}");
                if let Err(e) = semantic::index_chat(&id, &effective) {
                    eprintln!("EMBED SKIPPED: {e}");
                } else {
                    println!("EMBEDDED {id}");
                }
                return;
            }
            Err(e) => {
                eprintln!("FAILED: {e}");
                std::process::exit(1);
            }
        }
    }

    // Semantic search mode: `--search "natural language query" [limit]`
    if args.len() >= 3 && args[1] == "--search" {
        let limit: usize = args.get(3).and_then(|l| l.parse().ok()).unwrap_or(5);
        match semantic::search(&args[2], limit) {
            Ok(results) => {
                println!("🔍 Semantic results for “{}”:", args[2]);
                for (title, snippet, score) in results {
                    println!("  [{score:.3}] {title}");
                    println!("          {snippet}…");
                }
            }
            Err(e) => {
                eprintln!("SEARCH FAILED: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    // Handoff on demand: `--handoff [budget]`
    if args.len() >= 2 && args[1] == "--handoff" {
        let budget: usize = args
            .get(2)
            .and_then(|b| b.parse().ok())
            .unwrap_or(core_handoff::DEFAULT_TOKEN_BUDGET);
        let backend = clip::detect();
        let Some(text) = clip::read(backend) else {
            eprintln!("❌ Clipboard is empty or not text");
            std::process::exit(1);
        };
        if !handoff::is_compressible(&text) {
            eprintln!("❌ Clipboard text too short to compress");
            std::process::exit(1);
        }
        match compress_to_clipboard(backend, &text, budget, clip::Persist::BlockUntilReplaced) {
            Ok(report) => println!("{report}"),
            Err(e) => {
                eprintln!("❌ Handoff failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    // Print the packet to stdout instead of the clipboard
    if args.len() >= 2 && args[1] == "--handoff-stdout" {
        let budget: usize = args
            .get(2)
            .and_then(|b| b.parse().ok())
            .unwrap_or(core_handoff::DEFAULT_TOKEN_BUDGET);
        let mut text = String::new();
        use std::io::Read;
        if std::io::stdin().read_to_string(&mut text).is_err() || text.trim().is_empty() {
            eprintln!("❌ No text on stdin");
            std::process::exit(1);
        }
        let packet =
            core_handoff::build_from_raw(&handoff::title_for(&text), None, &text, budget);
        print!("{}", core_handoff::render(&packet));
        return;
    }

    println!("╔═══════════════════════════════════════════╗");
    println!("║  🍓 STRAWBERRY CAPTURE DAEMON — LIVE      ║");
    println!("║  Copy text or image → popup → click save  ║");
    println!("║  Zero-latency OCR & Diagram Preservation ║");
    println!("╚═══════════════════════════════════════════╝");

    let backend = clip::detect();
    println!("🪟 Backend: {}", backend.label());

    let mut pending: Option<String> = None;
    let mut last = clip::read(backend).unwrap_or_default();
    let mut last_image_sig: u64 = 0;

    let poll = match backend {
        clip::Backend::Wayland => Duration::from_millis(500),
        clip::Backend::Native => Duration::from_millis(400),
    };

    loop {
        // 1. Check text clipboard
        if let Some(text) = clip::read(backend) {
            if text != last {
                last = text.clone();

                if handoff::is_trigger(&text) {
                    match pending.clone() {
                        Some(source) => {
                            println!("🍓 Handoff trigger — compressing {} chars…", source.chars().count());
                            match compress_to_clipboard(
                                backend,
                                &source,
                                core_handoff::DEFAULT_TOKEN_BUDGET,
                                clip::Persist::WhileRunning,
                            ) {
                                Ok(report) => {
                                    println!("{report}");
                                    last = clip::read(backend).unwrap_or_default();
                                }
                                Err(e) => {
                                    eprintln!("❌ Handoff failed: {e}");
                                    notify("🍓 Handoff failed", &e);
                                }
                            }
                        }
                        None => {
                            println!("⚠️ Trigger seen but nothing copied yet");
                            notify(
                                "🍓 Nothing to compress",
                                "Copy the chat first, then copy the trigger again.",
                            );
                        }
                    }
                } else if text.trim().chars().count() >= 4 && text.len() <= 200_000 {
                    if handoff::is_trigger(&text) || text.contains("[STRAWBERRY HANDOFF v1") {
                        last = text;
                        continue;
                    }
                    if handoff::is_compressible(&text) {
                        pending = Some(text.clone());
                    }
                    if text.len() <= 20_000 {
                        handle_capture(text);
                    }
                }
            }
        }

        // 2. Check image clipboard efficiently
        if let Some((img, sig)) = clip::read_image_if_changed(backend, last_image_sig) {
            last_image_sig = sig;
            handle_image_capture(img);
        }

        std::thread::sleep(poll);
    }
}

fn compress_to_clipboard(
    backend: clip::Backend,
    source: &str,
    budget: usize,
    persist: clip::Persist,
) -> Result<String, String> {
    let title = handoff::title_for(source);
    let packet = core_handoff::build_from_raw(&title, None, source, budget);
    let rendered = core_handoff::render(&packet);

    let b = &packet.budget;
    let summary = format!(
        "{} → {} tokens ({}% smaller) · {} rejected, {} ids kept",
        b.original_tokens,
        b.packet_tokens,
        b.reduction_pct,
        packet.rejected.len(),
        packet.identifiers.len()
    );
    notify("🍓 Handoff ready — paste it", &summary);

    clip::write(backend, &rendered, persist)?;
    Ok(format!("✅ Clipboard now holds the handoff packet: {summary}"))
}

fn notify(summary: &str, body: &str) {
    let _ = notify_rust::Notification::new()
        .summary(summary)
        .body(body)
        .timeout(notify_rust::Timeout::Milliseconds(5000))
        .show();
}

/// Classify → popup → save text capture.
fn handle_capture(text: String) {
    let decision = PRIVACY.evaluate(&text);
    if decision.is_blocked() {
        eprintln!("Clipboard capture skipped: {}", decision.summary());
        return;
    }
    let kind = classify(&text);
    println!(
        "📋 Copied [{}] {} chars — showing popup…",
        kind,
        text.chars().count()
    );
    show_popup(kind, text);
}

/// Analyze clipboard image layout, then request explicit save consent.
fn handle_image_capture(img: clip::ClipboardImage) {
    println!(
        "🖼️ Image copied ({}x{} px, {} bytes) — analyzing layout…",
        img.width,
        img.height,
        img.rgba_bytes.len()
    );

    let ocr = core_ocr::ocr_image_rgba(img.width, img.height, &img.rgba_bytes);
    println!("Image layout analysis complete (diagram: {})", ocr.is_diagram);

    if let Err(reason) = validate_image_privacy(&ocr) {
        eprintln!("Image capture skipped: {reason}");
        return;
    }
    show_image_popup(img, ocr);
}

/// Rule-based classification.
fn classify(text: &str) -> &'static str {
    let t = text.trim();
    let low = text.to_lowercase();

    if core_ocr::is_diagram_format(text) {
        return "diagram";
    }
    if t.starts_with('{') || t.starts_with('[') {
        if serde_json::from_str::<serde_json::Value>(t).is_ok() {
            return "json";
        }
    }
    if low.starts_with("http://") || low.starts_with("https://") {
        return "url";
    }
    const CMDS: &[&str] = &[
        "npm ", "pnpm ", "yarn ", "cargo ", "git ", "docker ", "pip ", "pip3 ", "python",
        "node ", "make ", "pacman ", "systemctl ", "sudo ",
    ];
    for c in CMDS {
        if low.starts_with(c) {
            return "command";
        }
    }
    const ERRS: &[&str] = &["error", "exception", "traceback", "failed", "panic:", "fatal"];
    if ERRS.iter().any(|k| low.contains(k)) {
        return "error";
    }
    if text.contains("fn ")
        || text.contains("def ")
        || text.contains("function ")
        || text.contains("class ")
        || text.contains("const ")
        || text.contains("```")
        || (text.contains(';') && text.contains('(') && text.contains(')'))
    {
        return "code";
    }
    "note"
}

/// Show text popup.
fn show_popup(kind: &'static str, text: String) {
    std::thread::spawn(move || {
        // Desktop notifications can appear on a lock screen or in history.
        // Keep the clipboard content out of notification payloads.
        let body = format!("Save this {kind} capture to Strawberry?");

        match notify_rust::Notification::new()
            .summary("🍓 Strawberry")
            .body(&body)
            .action("save", "🍓 Add to Strawberry")
            .timeout(notify_rust::Timeout::Milliseconds(9000))
            .show()
        {
            Ok(handle) => {
                handle.wait_for_action(|action| {
                    if action == "save" {
                        match save_capture(kind, &text) {
                            Ok(path) => {
                                println!("✅ Saved → {}", path.display());
                                let _ = notify_rust::Notification::new()
                                    .summary("🍓 Strawberry")
                                    .body(&format!("Saved {kind} capture!\n{}", path.display()))
                                    .timeout(notify_rust::Timeout::Milliseconds(3000))
                                    .show();
                            }
                            Err(e) => eprintln!("❌ Save failed: {e}"),
                        }
                    } else {
                        println!("🙈 Ignored by user");
                    }
                });
            }
            Err(e) => {
                eprintln!("Clipboard notification unavailable ({e}); capture discarded.");
            }
        }
    });
}

/// Ask for explicit permission to store the original image.
fn show_image_popup(img: clip::ClipboardImage, ocr: core_ocr::OcrResult) {
    std::thread::spawn(move || {
        // The current layout extractor is not reliable character recognition.
        // Make clear that the original pixels, not a sanitized image, are saved.
        let body = format!(
            "Image copied ({}x{} px). The original image will be saved. Check it for sensitive information first.",
            img.width, img.height
        );

        match notify_rust::Notification::new()
            .summary("🍓 Save image to Strawberry?")
            .body(&body)
            .action("save", "Save original image")
            .timeout(notify_rust::Timeout::Milliseconds(9000))
            .show()
        {
            Ok(handle) => {
                handle.wait_for_action(|action| {
                    if action == "save" {
                        match save_image_capture(&img, &ocr) {
                            Ok((img_path, chat_id)) => {
                                println!("✅ Saved Image → {} (DB: {})", img_path.display(), chat_id);
                                let _ = notify_rust::Notification::new()
                                    .summary("🍓 Strawberry")
                                    .body("Image saved to Strawberry.")
                                    .timeout(notify_rust::Timeout::Milliseconds(3000))
                                    .show();
                            }
                            Err(e) => eprintln!("❌ Image save failed: {e}"),
                        }
                    } else {
                        println!("🙈 Image capture ignored by user");
                    }
                });
            }
            Err(e) => {
                eprintln!("Image notification unavailable ({e}); capture discarded.");
            }
        }
    });
}

fn save_capture(kind: &str, text: &str) -> Result<std::path::PathBuf, String> {
    // ── PRIVACY SCREENING ──────────────────────────────────────────────
    // Screen BEFORE any persistence: SQLite, FTS, raw files on disk.
    let decision = PRIVACY.evaluate(text);
    if decision.is_blocked() {
        println!(
            "🔒 Capture blocked ({}) — not persisted",
            decision.summary()
        );
        return Err(format!("Blocked by privacy policy: {}", decision.summary()));
    }
    let effective_text = if decision.needs_redaction() {
        println!("🔒 Redacting {} span(s) before persistence", decision.matches);
        PRIVACY.redact(text)
    } else {
        text.to_string()
    };

    let dir = db::app_data_dir().join("captures");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let path = dir.join(format!("{ts}_{kind}.json"));

    let keywords: Vec<String> = effective_text
        .split_whitespace()
        .filter(|w| w.len() > 3)
        .take(6)
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect();

    let formatted_text = core_ocr::preserve_diagram(&effective_text);

    let json = serde_json::json!({
        "type": kind,
        "keywords": keywords,
        "char_count": effective_text.chars().count(),
        "captured_at": ts,
        "source": "clipboard-popup",
        "text": formatted_text,
        "privacy_action": decision.action.label(),
    });

    std::fs::write(&path, serde_json::to_string_pretty(&json).unwrap())
        .map_err(|e| e.to_string())?;

    match db::insert_capture(kind, &formatted_text, &path) {
        Ok(chat_id) => {
            println!("🗄️  Indexed in Strawberry DB → {chat_id}");
            match semantic::index_chat(&chat_id, &formatted_text) {
                Ok(()) => println!("🧠 Semantic vector stored"),
                Err(e) => eprintln!("⚠️ Embedding skipped ({e})"),
            }
        }
        Err(e) => eprintln!("⚠️ DB index failed (JSON backup saved anyway): {e}"),
    }
    Ok(path)
}


/// An image cannot be made safe by redacting its extracted text alone.
fn validate_image_privacy(ocr: &core_ocr::OcrResult) -> Result<(), String> {
    let decision = PRIVACY.evaluate(&ocr.extracted_text);
    if !decision.is_allowed() {
        return Err(format!("Image rejected by privacy policy: {}", decision.summary()));
    }
    Ok(())
}

/// Persist an explicitly approved image and its extracted layout in app data.
fn save_image_capture(
    img: &clip::ClipboardImage,
    ocr: &core_ocr::OcrResult,
) -> Result<(std::path::PathBuf, String), String> {
    // Recheck at the persistence boundary, before creating directories or files.
    validate_image_privacy(ocr)?;

    let dir = db::app_data_dir().join("captures");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let img_path = dir.join(format!("{ts}_image.png"));

    if let Some(ref png) = img.png_bytes {
        std::fs::write(&img_path, png).map_err(|e| e.to_string())?;
    } else if let Some(rgba) = image::RgbaImage::from_raw(img.width, img.height, img.rgba_bytes.clone()) {
        rgba.save(&img_path).map_err(|e| e.to_string())?;
    } else {
        return Err("Failed to encode RGBA image buffer to PNG".into());
    }

    let full_content = format!(
        "📷 [IMAGE CAPTURE: {}x{} px]\nPath: {}\n\n--- OCR TEXT & DIAGRAM ---\n{}",
        img.width,
        img.height,
        img_path.display(),
        ocr.extracted_text
    );

    let kind = if ocr.is_diagram { "diagram" } else { "image" };
    let chat_id = db::insert_capture(kind, &full_content, &img_path)?;

    Ok((img_path, chat_id))
}

#[cfg(test)]
mod tests {
    #[test]
    fn classify_all_types() {
        assert_eq!(super::classify("[{\"a\":1}]"), "json");
        assert_eq!(super::classify("https://example.com/docs"), "url");
        assert_eq!(super::classify("npm install left-pad"), "command");
        assert_eq!(super::classify("Error: cannot find module"), "error");
        assert_eq!(super::classify("fn main() { println!(\"hi\"); }"), "code");
        assert_eq!(super::classify("remember to buy strawberries"), "note");
        assert_eq!(super::classify("+----+  --->  +----+\n| A  |        | B  |\n+----+        +----+"), "diagram");
    }

    #[test]
    fn test_save_image_capture_png_encoding() {
        let _guard = super::db::test_env::lock();
        let dummy_rgba = vec![255u8; 10 * 10 * 4];
        let img = super::clip::ClipboardImage {
            width: 10,
            height: 10,
            rgba_bytes: dummy_rgba,
            png_bytes: None,
        };
        let ocr = strawberry_core::ocr::OcrResult {
            extracted_text: "test".into(),
            is_diagram: false,
            width: 10,
            height: 10,
            confidence_pct: 100,
        };
        let res = super::save_image_capture(&img, &ocr);
        assert!(res.is_ok(), "save_image_capture failed: {:?}", res.err());
        let (path, _id) = res.unwrap();
        assert!(path.exists());
        let bytes = std::fs::read(&path).unwrap();
        // PNG header check: magic bytes 0x89 'P' 'N' 'G'
        assert_eq!(&bytes[0..4], &[0x89, b'P', b'N', b'G']);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn image_privacy_rejects_blocked_and_redactable_text() {
        let secret = "-----BEGIN PRIVATE KEY-----";
        // The policy blocks short secrets and redacts longer notes. Neither
        // action is sufficient to sanitize an image's original pixels.
        let texts = [
            secret.to_string(),
            format!("{} {secret}", "ordinary note ".repeat(80)),
        ];
        assert!(super::PRIVACY.evaluate(&texts[0]).is_blocked());
        assert!(super::PRIVACY.evaluate(&texts[1]).needs_redaction());

        for extracted_text in texts {
            let ocr = strawberry_core::ocr::OcrResult {
                extracted_text,
                is_diagram: false,
                width: 1,
                height: 1,
                confidence_pct: 100,
            };
            assert!(super::validate_image_privacy(&ocr).is_err());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rejected_image_does_not_create_capture_files() {
        let _guard = super::db::test_env::lock();
        let dir = std::env::temp_dir().join(format!(
            "strawberry-image-privacy-{}-{}",
            std::process::id(),
            super::SystemTime::now().duration_since(super::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let previous = std::env::var_os("XDG_DATA_HOME");
        std::env::set_var("XDG_DATA_HOME", &dir);

        let image = super::clip::ClipboardImage {
            width: 1,
            height: 1,
            rgba_bytes: vec![255; 4],
            png_bytes: None,
        };
        let ocr = strawberry_core::ocr::OcrResult {
            extracted_text: "-----BEGIN PRIVATE KEY-----".into(),
            is_diagram: false,
            width: 1,
            height: 1,
            confidence_pct: 100,
        };
        let result = super::save_image_capture(&image, &ocr);

        // Restore the environment before assertions and clean up even if the
        // implementation regresses and unexpectedly creates files.
        match previous {
            Some(value) => std::env::set_var("XDG_DATA_HOME", value),
            None => std::env::remove_var("XDG_DATA_HOME"),
        }
        let wrote_files = dir.exists();
        if wrote_files {
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(result.is_err());
        assert!(!wrote_files, "a rejected image must not create files or a database");
    }

    #[test]
    fn trigger_is_not_compressible() {
        for t in super::handoff::TRIGGERS {
            assert!(super::handoff::is_trigger(t));
            assert!(!super::handoff::is_compressible(t));
        }
    }
}
