# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Claudeline is a Rust CLI tool that renders a custom Claude Code status line. It reads JSON from stdin (containing model info, workspace, and context window data) and outputs a formatted, color-coded status line with model name, current directory, and a context usage progress bar.

## Build Commands

- `cargo build --release` — build the release binary
- `cargo build` — build debug binary
- `cargo run` — run (pipe JSON to stdin)
- `cargo clippy` — lint
- `cargo fmt` — format code
- `cargo fmt -- --check` — check formatting without modifying

## Architecture

Single-file binary (`src/main.rs`) with no modules. Reads JSON from stdin via `serde_json`, extracts three pieces of data:

1. **Model display name** from `model.display_name`
2. **Directory** (last path component) from `workspace.current_dir`
3. **Context usage** from `context_window.remaining_percentage` — normalized against an autocompact buffer threshold (`AUTO_COMPACT_BUFFER_PCT = 16.5%`), rendered as a 10-segment progress bar with ANSI color thresholds (green < 50%, yellow < 65%, orange < 80%, blinking red >= 80%)

Output format: `{model} │ {dir} {progress_bar} {pct}%` with ANSI dim/color codes.

## Usage

Configured as a Claude Code status line provider. The binary receives the status JSON on stdin and prints the formatted line to stdout.
