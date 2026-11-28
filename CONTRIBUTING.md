<div align="center">
  <img src="assets/branding/contributing-banner.svg" width="100%" alt="Verselyr contributor guide — Make music move." />

  <h1>Contributing to Verselyr</h1>
  <p><strong>Great software is built together. Great music is felt together.</strong></p>
  <p>Help shape a native Linux lyrics experience, from the first word to the final frame.</p>
  <p>
    <a href="https://github.com/KaiX-Jr/verselyr/issues/new?template=bug_report.md"><img src="https://img.shields.io/badge/Report_a-Bug-24242C?style=for-the-badge&amp;logo=github" alt="Report a bug" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/issues/new?template=feature_request.md"><img src="https://img.shields.io/badge/Suggest-an_Idea-DB749E?style=for-the-badge" alt="Suggest an idea" /></a>
    <a href="https://github.com/KaiX-Jr/verselyr/fork"><img src="https://img.shields.io/badge/Fork-Repository-24242C?style=for-the-badge&amp;logo=github" alt="Fork repository" /></a>
  </p>
  <p><a href="#choose-your-path">Get involved</a> · <a href="#local-development">Setup</a> · <a href="#codebase">Codebase</a> · <a href="#submit-your-work">Submit a PR</a></p>
  <sub><a href="README.md">README</a> · <a href="DESIGN.md">Design system</a> · <a href="ROADMAP.md">Roadmap</a></sub>
</div>

---

## Choose your path

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>01 / Engineering</h3>
      Improve playback synchronization, lyrics resolution, rendering reliability or player compatibility.
    </td>
    <td width="50%" valign="top">
      <h3>02 / Visual design</h3>
      Create expressive lyric styles, shaders and typography. Keep the album artwork and lyrics in focus.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>03 / Testing &amp; accessibility</h3>
      Test on Wayland and X11, reproduce bugs, evaluate readability and improve keyboard workflows.
    </td>
    <td valign="top">
      <h3>04 / Documentation</h3>
      Improve setup guides, troubleshooting, examples and explanations. No Rust expertise required.
    </td>
  </tr>
</table>

> [!TIP]
> Start by browsing [existing issues](https://github.com/KaiX-Jr/verselyr/issues). For larger changes or a new visual style, open an issue first to discuss the direction.

## Local development

**The toolkit**

| Component | Purpose |
| :-- | :-- |
| Rust · Cargo | Build and workspace management |
| GTK 4.14+ · Cairo · Pango | Native desktop UI and text rendering |
| OpenGL 3.3+ | Shader and graphics rendering |
| PipeWire-Pulse / PulseAudio · `parec` | Desktop audio-reactive effects |

Install a Rust toolchain and the native development packages for GTK 4, Cairo, Pango and OpenGL. Package names differ between Linux distributions.

**01. Fork and clone**

Fork [Verselyr](https://github.com/KaiX-Jr/verselyr/fork), then replace `YOUR_USERNAME` with your GitHub username:

```sh
git clone https://github.com/YOUR_USERNAME/verselyr.git
cd verselyr
git switch -c feature/my-contribution
```

**02. Run the desktop application**

```sh
cargo run -p verselyr-app
```

> [!NOTE]
> No music playing? Enable the built-in **Demo track** in Aesthetics to test lyric visuals without depending on an external player.

**03. Check your changes**

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

## Codebase

```text
verselyr/
├── crates/
│   ├── verselyr-core/  Media sessions, timing, lyrics, artwork
│   ├── verselyr-app/   GTK, lyric stage, rendering, audio effects
│   └── verselyr-cli/   Command-line diagnostics and lookup
├── shaders/            Shader resources
└── packaging/          Distribution packaging
```

| Working on… | Start here |
| :-- | :-- |
| Lyrics, media sessions, timing | [verselyr-core](crates/verselyr-core) |
| Styles, controls, UI | [verselyr-app](crates/verselyr-app) |
| CLI diagnostics | [verselyr-cli](crates/verselyr-cli) |
| Shader effects | [shaders](shaders) |
| App distribution | [packaging](packaging) |

## Design with intent

<div align="center">
  <img src="docs/showcase/kinetic-poster-demo-still.webp" alt="Kinetic Poster — synchronized lyrics on an editorial grid" width="100%" />
  <sub>Kinetic Poster · Verselyr's typography-first visual language</sub>
</div>

Read the [desktop design system](DESIGN.md) before changing the UI. Favor legibility, smooth motion, accessible controls and restrained chrome. Use the built-in demo track to capture screenshots or recordings where practical.

## Submit your work

1. Keep your branch focused on one improvement.
2. Commit changes with a descriptive message and push your branch to your fork.
3. Open a pull request against `main` using the [PR template](.github/pull_request_template.md).
4. Explain what changed, why it matters and how you tested it.

<details>
<summary><strong>Pull request checklist</strong></summary>

- [ ] Changes are focused and documented.
- [ ] Relevant workspace checks and tests are run.
- [ ] Screenshots or a recording accompany visible changes, if applicable.
- [ ] Relevant media player, timing and display-session scenarios are tested.
- [ ] Untested scenarios and known limitations are reported.
- [ ] No credentials, private lyrics, copyrighted artwork or local settings are committed.
- [ ] Generated caches, local paths and personal metadata are excluded.

</details>

<details>
<summary><strong>Reporting a reproducible bug</strong></summary>

Include the Verselyr version, Linux distribution, Wayland or X11, media player, steps to reproduce, expected behavior and any relevant logs or screenshots. Remove private information before sharing.

</details>

For vulnerabilities, use the [security policy](SECURITY.md) instead of public issue details. Review [safe local configuration](SECURE_CONFIGURATION.md) before working with optional credentials.

Contributions are submitted under the repository's [MIT license](LICENSE.md). See the [open-source license guide](OPEN_SOURCE.md) for a plain-language overview.

---

<div align="center">
  <img src="packaging/appimage/verselyr.svg" width="42" height="42" alt="Verselyr" />
  <p><strong>Every contribution adds a little rhythm.</strong></p>
  <sub>Made for Linux. Built with Rust. Open to everyone.</sub>
  <p><a href="README.md">Back to Verselyr</a> · <a href="https://github.com/KaiX-Jr/verselyr/issues">Issues</a> · <a href="https://github.com/KaiX-Jr/verselyr/pulls">Pull requests</a></p>
</div>
