<p align="center">
  <img src="docs/images/banner.svg" alt="WFS GitRutero — Pure-Rust GPU Git & GitHub Workstation • Zero Electron Bloat" width="100%" />
</p>

<p align="center">
  <img src="docs/images/logo.svg" alt="WFS GitRutero Emblem" width="110" />
</p>

<h1 align="center">WFS GitRutero</h1>

<p align="center">
  <strong>Because your codebase deserves native 60 FPS GPU speed — not a 500 MB Electron tab burning battery just to run <code>git status</code>.</strong>
</p>

<p align="center">
  <a href="#-quick-start-build-test--launch-from-source">
    <img src="https://img.shields.io/badge/Build%20From%20Source-Rust%20Stable-f74c00?style=for-the-badge&logo=rust&logoColor=white" alt="Build From Source" />
  </a>
  <a href="ARCHITECTURE.md">
    <img src="https://img.shields.io/badge/Architecture-7--Crate%20Workspace-38bdf8?style=for-the-badge&logo=diagramsdotnet&logoColor=white" alt="7-Crate Architecture" />
  </a>
  <a href="docs/06_FEATURES_AND_USAGE.md">
    <img src="https://img.shields.io/badge/Manual-Features%20%26%20Usage-00f5d4?style=for-the-badge&logo=readthedocs&logoColor=0b0e17" alt="Features & Usage Manual" />
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-0f172a?style=flat-square" alt="Platforms: Windows, macOS, Linux" />
  <img src="https://img.shields.io/badge/GUI-iced%200.13.1%20%2B%20wgpu-00D7FF?style=flat-square&logo=rust&logoColor=white" alt="GUI: iced 0.13.1 + wgpu" />
  <img src="https://img.shields.io/badge/modes-Easy%20%7C%20Flow%20%7C%20Pro-a855f7?style=flat-square" alt="Modes: Easy, Flow, Pro" />
  <img src="https://img.shields.io/badge/zero%20bloat-No%20Electron%20%E2%80%A2%20No%20libgit2-10b981?style=flat-square" alt="No Electron, No libgit2" />
  <a href="https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/fruitsaladwindowsai-zammy/WFS-gitrutero/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status" />
  </a>
  <a href="https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero/graphs/contributors">
    <img src="https://img.shields.io/github/contributors/fruitsaladwindowsai-zammy/WFS-gitrutero?style=flat-square&color=00f5d4" alt="Contributors" />
  </a>
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-22c55e?style=flat-square" alt="License: MIT OR Apache-2.0" />
</p>

---

## Pick Your Vibe: 3 Adaptive Complexity Modes (`Easy` · `Flow` · `Pro`)

Whether you want zero-jargon GitHub Desktop calm (`Easy`), everyday power with visual graphs and PR reviews (`Flow`), or **every single workflow from 20+ competing Git/GitHub tools unlocked side by side** (`Pro`), switch modes in one click from the top bar without restarting or losing state:

| Mode | Philosophy | What Is Surfaced |
| :--- | :--- | :--- |
| **`Easy`** *(Simple)* | Zero-jargon GitHub Desktop calm | Home Daily Pulse, Changes & Hunks (Commit / Sync / Undo), Safe Defaults, Sync Center, Basic PR actions |
| **`Flow`** *(Default)* | Balanced daily engineering velocity | Adds Visual Metro Graph, Full Inline PR Review, Actions CI Console, 3-Way Merge Lab, Stashes, Time-Machine Undo |
| **`Pro`** | Zero-ceiling power workstation | Unlocks Single-Line Staging, Hunk Splitting, `.patch` Export, Interactive Rebase Builder, Virtual Lanes, Stacked PRs, Blame Inspector, Ref Compare, Worktrees, Profile Analytics (>14d archive + JSON/CSV/Standup exports), Lazygit Single-Key Mode, and Command X-Ray |

<details>
<summary><strong>Universal Multi-Source Cloning, Profile Health & Competitor Parity Spec</strong></summary>

- **Universal Clone & Archive Downloader:** Clone from GitHub, GHES, GitLab, Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, SourceHut, custom HTTPS/SSH/`file://` URLs, shallow (`--depth`) or treeless (`--filter=blob:none`) clones, and batch org/profile mirroring. See [`docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md`](docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md).
- **8-Check Profile Sync Health:** Live verification across OAuth scopes, API rate limits, Ed25519 SSH auth, commit signing (`gpg.format=ssh`), global credential helper integrity, and organization bindings.
- **20-Tool Competitor Parity Matrix:** Every signature feature mapped from GitHub Desktop, `gh`, DevHub, Gitify, Fork, Sublime Merge, GitKraken, Tower, SmartGit, SourceTree, GitExtensions, Gittyup, Gitnuro, GitUp, GitButler, Graphite (`gt`), Jujutsu (`jj`), GitLens, and Lazygit. See [`docs/01_COMPETITOR_PARITY_MATRIX.md`](docs/01_COMPETITOR_PARITY_MATRIX.md).

</details>

---

## Interactive Demos & UI Design Mockups

> **Transparency note:** The SVGs below are illustrative vector animations, and the JPG cards are high-resolution UI design mockups from [`ui-mockups/`](ui-mockups/) — not live runtime screen captures.

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/demo-onboarding.svg" alt="Interactive Onboarding Wizard Demo" width="100%" />
      <br />
      <strong>4-Step Onboarding &amp; Keyring Auth</strong><br />
      <sub>Device Flow / PAT / GHES setup, Ed25519 SSH keygen &amp; upload, workspace auto-discovery, and mode picker.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/demo-graph.svg" alt="Metro Commit Graph & Stacked PRs Demo" width="100%" />
      <br />
      <strong>GPU Metro Commit Graph &amp; Stacks</strong><br />
      <sub>Bezier commit rails rendered via <code>iced::canvas</code> with Stacked PR chain badges and blast-radius previews.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/images/demo-diff.svg" alt="Side-by-Side Diff & Surgical Staging Demo" width="100%" />
      <br />
      <strong>Word-Level Diff &amp; Single-Line Staging</strong><br />
      <sub>Pure-Rust diff parser with word spans, split hunks, pre-commit secret scanner, and <code>.patch</code> export.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/images/demo-sync.svg" alt="Multi-Repo Sync Daemon & 304 Preservation Demo" width="100%" />
      <br />
      <strong>Bounded Auto-Sync &amp; ETag <code>304</code> Cache</strong><br />
      <sub>Concurrent local repo fetches, safe <code>--ff-only</code> updates, and permanent &gt;14-day traffic archival.</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>Browse All 8 Screen Mockups (<code>ui-mockups/*.jpg</code>)</strong></summary>

<table>
  <tr>
    <td width="33%" align="center">
      <img src="ui-mockups/01-home-daily-pulse.jpg" alt="Home / Daily Pulse Mockup" width="100%" /><br />
      <sub><strong>1. Home &amp; Daily Pulse</strong></sub>
    </td>
    <td width="33%" align="center">
      <img src="ui-mockups/02-changes-hunk-workbench.jpg" alt="Changes & Hunk Workbench Mockup" width="100%" /><br />
      <sub><strong>2. Changes &amp; Hunk Workbench</strong></sub>
    </td>
    <td width="33%" align="center">
      <img src="ui-mockups/03-graph-and-stacked-prs.jpg" alt="Metro Graph & Stacked PRs Mockup" width="100%" /><br />
      <sub><strong>3. Metro Graph &amp; Stacks</strong></sub>
    </td>
  </tr>
  <tr>
    <td width="33%" align="center">
      <img src="ui-mockups/04-pull-requests-review.jpg" alt="Pull Requests Inline Review Mockup" width="100%" /><br />
      <sub><strong>4. Pull Requests Review</strong></sub>
    </td>
    <td width="33%" align="center">
      <img src="ui-mockups/05-actions-ci-console.jpg" alt="Actions CI Live Console Mockup" width="100%" /><br />
      <sub><strong>5. Actions / CI Console</strong></sub>
    </td>
    <td width="33%" align="center">
      <img src="ui-mockups/06-repo-sync-and-auth.jpg" alt="Repo Sync Center & Auth Mockup" width="100%" /><br />
      <sub><strong>6. Sync Center &amp; Auth</strong></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="ui-mockups/07-three-way-merge-lab.jpg" alt="3-Way Merge & Conflict Lab Mockup" width="100%" /><br />
      <sub><strong>7. 3-Way Merge &amp; Conflict Lab</strong></sub>
    </td>
    <td width="50%" align="center">
      <img src="ui-mockups/08-time-machine-worktrees.jpg" alt="Time-Machine Undo & Worktrees Mockup" width="100%" /><br />
      <sub><strong>8. Time-Machine &amp; Worktrees</strong></sub>
    </td>
  </tr>
</table>

</details>

---

## How the System Actually Works (Under the Hood, Without the Jargon Headache)

Most modern desktop Git/GitHub tools wrap a browser (`Electron` / `Chromium` / `Node.js`) or lock builds behind C/C++ native libraries (`libgit2-sys`, `ring`, `tree-sitter`). **GitRutero stays clean and responsive with 5 architectural decisions:**

1. **Zero-Electron `iced 0.13` + `wgpu` UI ([`crates/gitrutero-ui`](crates/gitrutero-ui/src/app.rs)):**
   - Renders native GPU frames during animations (`ease_out_cubic`, smooth sync spinners, graph pans) and drops to `0%` idle CPU when static — styled cleanly in GitHub Primer Dark ([`theme.rs`](crates/gitrutero-ui/src/theme.rs)).
2. **Single-Writer `store.json` + Atomic `.tmp` Rename ([`crates/gitrutero-core`](crates/gitrutero-core/src/store.rs)):**
   - Only the UI actor calls `store.save()`, preventing background sync threads from clobbering accounts, ETags, or policies.
3. **Permanent >14-Day Profile & Repo Analytics ([`docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md`](docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md)):**
   - GitHub drops views/clones data after 14 days. Every sync merges incoming traffic buckets by date into `store.json` so you keep `30D` / `90D` / `1Y` / `All` history locally with standup Markdown, JSON, and CSV exports.
4. **ETag `304 Not Modified` Cloud Preservation ([`crates/gitrutero-sync`](crates/gitrutero-sync/src/lib.rs)):**
   - Polling `/user/repos` with `If-None-Match` saves rate limit quota and preserves `cached_cloud_repos` on `304`, so cloud-only repositories never vanish after sync #1.
5. **Zero-C Git CLI + Native OS Keyring ([`crates/gitrutero-git`](crates/gitrutero-git/src/lib.rs), [`vault.rs`](crates/gitrutero-core/src/vault.rs)):**
   - Uses pure-Rust HTTP (`reqwest` + OS TLS) and native `git` subprocesses + OS keyrings (**Windows Credential Manager** `CredWriteW`/`CredReadW`, **macOS Keychain**, **Linux Secret Service**), plus built-in `gitrutero-app.exe credential-helper`.

### How It Stacks Up

| Capability / Architecture | **WFS GitRutero** | **GitHub Desktop** | **GitKraken** | **Fork / Sublime Merge** |
| :--- | :--- | :--- | :--- | :--- |
| **Core Stack** | **Rust + `iced 0.13` (`wgpu`)** | Electron + Chromium + Dugite | Electron + Node/Native | Native C++/Obj-C |
| **C Compiler Required?** | **No (Pure Rust + Git CLI)** | N/A | N/A | N/A |
| **Adaptive Simplicity Modes** | **Easy · Flow · Pro** *(live toggle)* | Simple only | Fixed density | Fixed density |
| **In-App GitHub Hub** | **PR Review, Actions CI Logs, Issues, Releases, DevHub** | Basic PR link/check | Limited / paid tiers | Minimal |
| **>14-Day Traffic Archive** | **Automatic local archival** | None | None | None |
| **Universal Multi-Source Clone** | **GitHub, GHES, GitLab, Bitbucket, Gitea, AzDO, SourceHut** | GitHub primarily | Major forges | URL-based |
| **Git Without Fear** | **Blast-radius preview + Time-Machine Undo** | Basic Undo commit | Undo | Reflog / Undo |

---

## Quick Start: Build, Test & Launch From Source

### Prerequisites
- **Rust stable** (`rustup default stable`)
- **Git** installed on `PATH`
- **Windows:** `stable-x86_64-pc-windows-gnu` toolchain + **MSYS2 MinGW64** binutils (`C:\msys64\mingw64\bin` for `dlltool.exe` & `as.exe`) on `PATH` for `raw-dylib` crates (`windows-sys`, `chrono`, `libloading`)

```powershell
# Clone repository
git clone https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero.git
cd WFS-gitrutero

# Windows PowerShell — ensure MinGW binutils on PATH before cargo test/build
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH

# 1. Type-check all 7 workspace crates and test targets
cargo check --offline --workspace --tests

# 2. Run workspace unit tests
cargo test --offline --workspace

# 3. Build & launch GUI binary (optional path argument)
cargo run --offline -p gitrutero-app
```

<details>
<summary><strong>CLI Invocation, Git Credential Helper & Continuous Integration</strong></summary>

```powershell
# Open GitRutero directly inside a repository
gitrutero-app.exe C:\Users\You\Documents\Projects\my-repo

# Git credential helper protocol (`get`, `store`, `erase`)
gitrutero-app.exe credential-helper get
```

- **CI Pipeline ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)):** Runs `cargo check --workspace --tests`, `cargo test --workspace`, `cargo build --release -p gitrutero-app`, `cargo clippy --workspace -- -D warnings`, and `cargo fmt --check` on every push and pull request targeting `main`.
- **Feature & Keyboard Reference:** See [`CONFIGURATION.md`](CONFIGURATION.md) and [`docs/06_FEATURES_AND_USAGE.md`](docs/06_FEATURES_AND_USAGE.md).

</details>

---

## Documentation & Module Map

| Document / Module | What's Inside |
| :--- | :--- |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | System internals, actor + async boundary, single-writer `store.json`, ETag `304`, pure-Rust diff, and OS keyring pipeline |
| [`CONFIGURATION.md`](CONFIGURATION.md) | Complete schemas for `store.json`, OS Credential Vault targets, `ComplexityMode`/`SyncPolicy` enums, CLI & `.gitconfig` setup |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | PR workflow against `main`, Windows MSYS2 setup, formatting/Clippy gates, and architectural invariants |
| `CLAUDE.md` *(local gitignored AI guide)* | Engineering & feature implementation guide with crate ownership and Windows build rules |
| [`DESIGN_AND_ARCHITECTURE.md`](DESIGN_AND_ARCHITECTURE.md) | Full 13-section product specification, 16+ tool research notes, visual system, and delivery roadmap |
| [`UI_LAYOUTS_AND_PAGES.md`](UI_LAYOUTS_AND_PAGES.md) | Page-by-page layout grids, component states, and data bindings for all 8 core views |
| [`docs/01_COMPETITOR_PARITY_MATRIX.md`](docs/01_COMPETITOR_PARITY_MATRIX.md) | Master 20-tool feature parity checklist mapping every capability to crates & UI |
| [`docs/02_MODES_SIMPLE_FLOW_PRO.md`](docs/02_MODES_SIMPLE_FLOW_PRO.md) | Mode gating matrix and adaptive UX rules for `Easy`, `Flow`, and `Pro` |
| [`docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md`](docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md) | 8-point Profile Sync Health verification and multi-forge Universal Downloader spec |
| [`docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md`](docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md) | Deep Profile & Repo Analytics (>14-day local retention, heatmaps, standup/CSV/JSON exports) |
| [`docs/05_CLAUDE_CODE_IMPLEMENTATION_PLAN.md`](docs/05_CLAUDE_CODE_IMPLEMENTATION_PLAN.md) | Phased milestone breakdown, file-by-file tasks, and verification checklist |
| [`docs/06_FEATURES_AND_USAGE.md`](docs/06_FEATURES_AND_USAGE.md) | Deep user & developer reference manual mapping every UI `Message` variant |
| [`crates/`](crates/) | 7-crate Rust workspace (`core`, `diff`, `git`, `github`, `sync`, `ui`, `app`) |
| [`LICENSE`](LICENSE) | Dual license (`MIT OR Apache-2.0`) |

---

## Author & Contributors

- **HAZK** ([@fruitsaladwindowsai-zammy](https://github.com/fruitsaladwindowsai-zammy)) — Creator & Maintainer (`fruitsaladzammywindowsai@gmail.com`)

Contributions are welcome — see [`CONTRIBUTING.md`](CONTRIBUTING.md) and the live [GitHub Contributors graph](https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero/graphs/contributors).

<p align="center">
  Built in pure Rust for people who love clean Git history — and still want 500 MB of their RAM back.<br />
  <sub>MIT OR Apache-2.0 © 2026 HAZK (<a href="https://github.com/fruitsaladwindowsai-zammy">@fruitsaladwindowsai-zammy</a>) — see <a href="LICENSE">LICENSE</a>.</sub>
</p>
