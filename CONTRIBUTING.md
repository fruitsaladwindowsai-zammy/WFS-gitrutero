# Contributing to WFS GitRutero

First off, thank you for taking the time to contribute! **WFS GitRutero** is built to give developers a fast, GPU-accelerated Git & GitHub workstation in pure Rust without sacrificing 500+ MB of RAM to Electron wrappers or fighting C compiler toolchains (`libgit2`).

Whether you're fixing a diff parser edge case, refining UI animations, expanding multi-forge support, or improving documentation, your help is deeply appreciated.

---

## Code of Conduct

By participating in this project, you agree to maintain a welcoming, respectful, and constructive environment for everyone.

---

## How Can I Contribute?

### 1. Reporting Bugs & Suggesting Features
- **Search existing issues** first to avoid duplicates.
- Open a GitHub Issue describing steps to reproduce, your OS (Windows 10/11, macOS, or Linux distro), `git --version`, active mode (`Easy` / `Flow` / `Pro`), and whether the issue involves local Git or a GitHub/GHES account.

### 2. Proposing New Features or Architecture Changes
- For major changes, please open an issue first to discuss where the capability fits in the adaptive mode matrix (`Easy` / `Flow` / `Pro`) documented in [`docs/02_MODES_SIMPLE_FLOW_PRO.md`](docs/02_MODES_SIMPLE_FLOW_PRO.md).

---

## Development Setup

### Prerequisites
- **Rust stable** (`rustup default stable`, Rust 2021 edition)
- **Git** on `PATH`
- **Windows:** `stable-x86_64-pc-windows-gnu` + **MSYS2 MinGW64** (`C:\msys64\mingw64\bin`) on `PATH` for `raw-dylib` crates (`windows-sys`, `chrono`, `libloading`)
- **Linux:** Standard desktop system libraries for `iced` / `wgpu` rendering and `secret-tool` (`libsecret`) for native keyring storage

### Cloning & Building Locally
```powershell
git clone https://github.com/fruitsaladwindowsai-zammy/WFS-gitrutero.git
cd WFS-gitrutero

# Windows PowerShell — ensure MSYS2 MinGW binutils are on PATH
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH

# Type-check all 7 workspace crates and test targets
cargo check --offline --workspace --tests

# Run full workspace unit test suite
cargo test --offline --workspace

# Check lints and formatting (matches CI)
cargo clippy --workspace -- -D warnings
cargo fmt --check

# Run the desktop application
cargo run --offline -p gitrutero-app
```

---

## Repository Structure

- [`crates/gitrutero-core`](crates/gitrutero-core/src/lib.rs) — Domain models (`ComplexityMode`, `SyncPolicy`, analytics archives), atomic `store.json` persistence, and cross-OS keyring vault (`vault.rs`).
- [`crates/gitrutero-diff`](crates/gitrutero-diff/src/lib.rs) — Pure-Rust unified diff parser, word-level highlight spans, split hunks, synthetic single-line patches, and pre-commit secret scanner.
- [`crates/gitrutero-git`](crates/gitrutero-git/src/lib.rs) — Zero-C Git CLI wrapper covering staging, interactive rebase, stashes, worktrees, reflog, blame, compare, universal clone, Ed25519 SSH keygen, and `credential-helper`.
- [`crates/gitrutero-github`](crates/gitrutero-github/src/lib.rs) — Async REST client (`reqwest` + native TLS) for OAuth Device Flow, PAT/GHES auth, PR review, Actions CI logs, Issues, Releases, Notifications, and 14-day traffic metrics.
- [`crates/gitrutero-sync`](crates/gitrutero-sync/src/lib.rs) — Bounded-concurrency background sync daemon, ETag `304 Not Modified` cache preservation, safe fast-forward (`--ff-only`), and >14-day traffic archival.
- [`crates/gitrutero-ui`](crates/gitrutero-ui/src/lib.rs) — `iced 0.13.1` GPU UI (`app.rs`), `canvas::Program` charts & Metro Graph (`charts.rs`), and GitHub Primer Dark palette (`theme.rs`).
- [`crates/gitrutero-app`](crates/gitrutero-app/src/main.rs) — CLI (`gitrutero [PATH]`, `gitrutero credential-helper`) and desktop GUI launcher.
- [`docs/`](docs/) & [`ui-mockups/`](ui-mockups/) — Specification matrices, engineering plans, interactive SVG demos, and screen mockups.

---

## Architecture & Coding Standards

### Non-Negotiable Invariants
1. **Single-Writer Persistence (`store.json`):** Never call `store.save()` from background async tasks. Return changes inside `SyncCycleReport` and commit on the UI actor thread.
2. **ETag `304` Cache Preservation:** When GitHub responds `304 Not Modified` on `/user/repos`, reuse `store.data.cached_cloud_repos` so `CloudOnly` repos never vanish.
3. **Pure-Rust Dependencies Only:** Do **not** introduce C-compiler crates (`libgit2-sys`/`git2`, `rusqlite` `bundled`, `ring`, `tree-sitter` C builds) without maintainer approval.
4. **Adaptive Complexity Respect:** Keep `Easy` mode uncluttered and jargon-free while surfacing advanced workflows progressively in `Flow` and `Pro`.

### Code Quality & Formatting
- Keep `cargo fmt --check` clean and `cargo clippy --workspace -- -D warnings` warning-free.
- Keep functions small, cohesive, and well-tested; never use `unwrap()` in UI or async sync paths where user state or network errors can occur.
- Never commit tokens, PATs, or credential blobs.

---

## Pull Request Process

1. **Fork the repo** and create your branch from `main` (`git checkout -b feature/my-new-feature`).
2. **Make your changes** respecting the crate boundaries (`ARCHITECTURE.md`) and mode rules (`docs/02_MODES_SIMPLE_FLOW_PRO.md`).
3. **Run all verification gates** (`cargo check --workspace --tests`, `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`).
4. **Commit your changes** with clear, scoped commit messages.
5. **Push to your fork** and submit a Pull Request against `main` describing the problem solved and test verification performed.

---

<p align="center">
  <sub>MIT OR Apache-2.0 © 2026 HAZK (<a href="https://github.com/fruitsaladwindowsai-zammy">@fruitsaladwindowsai-zammy</a>) — see <a href="LICENSE">LICENSE</a>.</sub>
</p>
