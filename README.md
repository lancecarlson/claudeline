# claudeline

A custom [Claude Code](https://claude.ai/code) status line that shows model name, working directory, and a color-coded context window usage bar.

```
Claude Opus 4.6 │ myproject █████░░░░░ 50%
```

## Setup

### Option A: Install with cargo

```sh
cargo install --git https://github.com/lancecarlson/claudeline.git
```

This builds and installs the `claudeline` binary to `~/.cargo/bin/`, which is typically already on your `$PATH`.

Then configure Claude Code (`~/.claude/settings.json`):

```json
{
  "statusLine": {
    "type": "command",
    "command": "claudeline"
  }
}
```

### Option B: Build locally

```sh
git clone https://github.com/lancecarlson/claudeline.git
cd claudeline
cargo build --release
```

Then configure Claude Code (`~/.claude/settings.json`) with the absolute path to the binary:

```json
{
  "statusLine": {
    "type": "command",
    "command": "/absolute/path/to/claudeline/target/release/claudeline"
  }
}
```

### Restart Claude Code

The status line appears on the next Claude Code session.

## What it shows

- **Model name** — dimmed display name of the current model
- **Directory** — last component of the working directory
- **Context usage** — 10-segment progress bar, colored by usage:
  - Green: < 50%
  - Yellow: 50–64%
  - Orange: 65–79%
  - Blinking red: >= 80%

Context percentage is normalized against Claude Code's autocompact buffer (~16.5%), so the bar reflects usable context rather than raw remaining percentage.
