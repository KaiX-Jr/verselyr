# Contributing to Verselyr

[Back to README](README.md) · [Design system](DESIGN.md) · [Issues](https://github.com/KaiX-Jr/verselyr/issues)

Verselyr is a native Linux lyric visualizer. Contributions that improve synchronization, accessibility, rendering reliability, documentation or visual styles are welcome.

## Before you start

- For a bug, search existing issues and include reproducible steps, the app version, Linux distribution, display session (Wayland or X11), and media player.
- For a new style or larger change, describe the idea in an issue first so the design and implementation can be discussed.
- Follow [DESIGN.md](DESIGN.md) for desktop UI work. Album artwork and lyrics should remain the visual focus.

## Local development

Clone the repository and enter the workspace:

```sh
git clone https://github.com/KaiX-Jr/verselyr.git
cd verselyr
```

Install a Rust toolchain and the native development dependencies for GTK 4 (the workspace enables GTK 4.14 APIs), Cairo, Pango and OpenGL. Audio effects use `parec` with PipeWire-Pulse or PulseAudio. Package names vary by distribution.

```sh
cargo check --workspace
cargo fmt --all -- --check
cargo test --workspace
```

Run the desktop app from the workspace:

```sh
cargo run -p verselyr-app
```

## Where to work

| Component | Responsibility |
| --- | --- |
| `crates/verselyr-core` | Media sessions, lyrics, timing and artwork |
| `crates/verselyr-app` | GTK UI, lyric stage, audio effects and rendering |
| `crates/verselyr-cli` | Command-line diagnostics and lookup |
| `shaders/` | Shader resources |
| `packaging/` | Distribution packaging |

## Pull request checklist

- Keep changes focused and explain what they improve.
- Include screenshots or a short recording for visible changes, using the built-in demo track where practical.
- Test relevant player, timing and display-session scenarios.
- Run the checks above where your environment supports them; report anything you could not run.
- Avoid committing credentials, private lyrics, copyrighted artwork or local settings.

Contributions are submitted under the repository's [MIT license](LICENSE).
