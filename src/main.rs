use serde_json::Value;
use std::io::{self, Read};

const AUTO_COMPACT_BUFFER_PCT: f64 = 16.5;
const LARGE_CONTEXT_THRESHOLD: u64 = 500_000;

fn color_standard(bar: &str, used: u32) -> String {
    match used {
        0..50 => format!(" \x1b[32m{bar} {used}%\x1b[0m"),
        50..65 => format!(" \x1b[33m{bar} {used}%\x1b[0m"),
        65..80 => format!(" \x1b[38;5;208m{bar} {used}%\x1b[0m"),
        _ => format!(" \x1b[5;31m{bar} {used}%\x1b[0m"),
    }
}

fn color_large(bar: &str, used: u32) -> String {
    match used {
        // Premium zone (first 200k of 1M = 0-20%)
        0..10 => format!(" \x1b[32m{bar} {used}%\x1b[0m"), // green
        10..13 => format!(" \x1b[33m{bar} {used}%\x1b[0m"), // yellow
        13..16 => format!(" \x1b[38;5;208m{bar} {used}%\x1b[0m"), // orange
        16..20 => format!(" \x1b[31m{bar} {used}%\x1b[0m"), // solid red
        // Extended context zone
        20..50 => format!(" \x1b[36m{bar} {used}%\x1b[0m"), // cyan
        50..90 => format!(" \x1b[38;5;208m{bar} {used}%\x1b[0m"), // orange
        _ => format!(" \x1b[5;31m{bar} {used}%\x1b[0m"),    // blinking red
    }
}

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        return;
    }

    let data: Value = match serde_json::from_str(&input) {
        Ok(v) => v,
        Err(_) => return,
    };

    let model = data["model"]["display_name"].as_str().unwrap_or("Claude");

    let dir = data["workspace"]["current_dir"]
        .as_str()
        .map(|d| d.rsplit('/').next().unwrap_or(d))
        .unwrap_or("");

    let context_size = data["context_window"]["context_window_size"]
        .as_u64()
        .unwrap_or(200_000);
    let large_context = context_size >= LARGE_CONTEXT_THRESHOLD;

    // Context usage with progress bar
    let ctx = if let Some(remaining) = data["context_window"]["remaining_percentage"].as_f64() {
        // Normalize: subtract autocompact buffer, scale to usable range
        let usable_remaining =
            ((remaining - AUTO_COMPACT_BUFFER_PCT) / (100.0 - AUTO_COMPACT_BUFFER_PCT) * 100.0)
                .clamp(0.0, 100.0);
        let used = (100.0 - usable_remaining).clamp(0.0, 100.0).round() as u32;

        // Build progress bar (10 segments)
        let filled = (used / 10) as usize;
        let empty = 10 - filled;
        let bar: String = "█".repeat(filled) + &"░".repeat(empty);

        if large_context {
            color_large(&bar, used)
        } else {
            color_standard(&bar, used)
        }
    } else {
        String::new()
    };

    print!("\x1b[2m{model}\x1b[0m │ \x1b[2m{dir}\x1b[0m{ctx}");
}
