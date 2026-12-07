<div align="center">

![GitRutero Logo](docs/images/logo.svg)

![GitRutero Banner](docs/images/banner.svg)

**A 100% Rust, GPU-accelerated Git & GitHub Desktop replacement — GitHub Desktop's simplicity, every power tool from Fork/Sublime Merge/Lazygit/GitButler/Graphite, and the full GitHub ecosystem in one native app.**

</div>

---

## 🏷️ Badges

![Language: Rust](https://img.shields.io/badge/Language-Rust-orange?logo=rust) ![GUI: iced 0.13](https://img.shields.io/badge/GUI-iced%200.13-00D7FF?logo=rust) ![Platforms: Windows | macOS | Linux](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey) ![No Electron](https://img.shields.io/badge/No-Electron-1f1f1f) ![No libgit2 — Pure Rust](https://img.shields.io/badge/No%20libgit2-Pure%20Rust-DEA584)

---

## 🎯 Why GitRutero?

- ⚡ **Pure Rust native speed** — Zero Electron/Chromium overhead, 60 FPS GPU rendering via `iced 0.13` + `wgpu`, 0% idle CPU when static
- 🎛️ **Three adaptive modes** — `Easy` (zero-jargon GitHub Desktop replacement) → `Flow` (everyday power) → `Pro` (every competitor feature unlocked)
- 🛡️ **Git Without Fear** — Visual blast-radius preview before risky ops + universal `Ctrl/Cmd+Z` undo across commits, rebases, resets, deleted branches
- 🐙 **Full GitHub hub in-app** — PRs, Issues, Releases, Actions CI with live logs, DevHub multi-column activity stream, and **permanent traffic analytics** that outlive GitHub's 14-day purge

---

## 🎬 Interactive Demos

| Onboarding | Metro Graph | Side-by-Side Diff |
|:----------:|:-----------:|:-----------------:|
| ![Onboarding](docs/images/demo-onboarding.svg) | ![Graph](docs/images/demo-graph.svg) | ![Diff](docs/images/demo-diff.svg) |
| *Illustrative animated demo (SVG)* | *Illustrative animated demo (SVG)* | *Illustrative animated demo (SVG)* |

| Sync Center | | |
|:-----------:|:-:|:-:|
| ![Sync](docs/images/demo-sync.svg) | | |
| *Illustrative animated demo (SVG)* | | |

> **Honesty note:** The four SVGs above are **illustrative animated demos** — stylized design animations, not screen captures of the running app.

---

## 🎨 Design Mockups

| Home / Daily Pulse | Changes & Hunk Workbench | Metro Graph & Stacked PRs |
|:------------------:|:------------------------:|:-------------------------:|
| ![Home](ui-mockups/01-home-daily-pulse.jpg) | ![Changes](ui-mockups/02-changes-hunk-workbench.jpg) | ![Graph](ui-mockups/03-graph-and-stacked-prs.jpg) |
| *Design mockup* | *Design mockup* | *Design mockup* |

| Pull Requests Review | Actions CI Console | Repo Sync & Auth |
|:--------------------:|:------------------:|:----------------:|
| ![PRs](ui-mockups/04-pull-requests-review.jpg) | ![Actions](ui-mockups/05-actions-ci-console.jpg) | ![Sync](ui-mockups/06-repo-sync-and-auth.jpg) |
| *Design mockup* | *Design mockup* | *Design mockup* |

| 3-Way Merge Lab | Time-Machine & Worktrees | |
|:---------------:|:------------------------:|:-:|
| ![Merge](ui-mockups/07-three-way-merge-lab.jpg) | ![Time-Machine](ui-mockups/08-time-machine-worktrees.jpg) | |
| *Design mockup* | *Design mockup* | |

---

## 🚀 Quick Start

### Prerequisites
- **Rust stable** (`rustup default stable`)
- **Git** on `PATH`
- **Windows:** `stable-x86_64-pc-windows-gnu` toolchain + **MSYS2 MinGW64** bin (`C:\msys64\mingw64\bin`) on `PATH` for `raw-dylib` crates (`windows-sys`, `chrono`, `libloading`)

### Install & Run
```bash
git clone https://github.com/your-org/gitrutero.git
cd gitrutero

# Windows PowerShell — add MinGW binutils to PATH for this session
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH

# Build and run (release binary)
cargo run --release -p gitrutero-app
```

### Open a Repo Directly
```bash
gitrutero [PATH]          # Open repo at PATH (or current dir if omitted)
gitrutero --help          # CLI help
```

---

## 🎛️ The 3 Modes

| Feature Area | `Easy` (Beginner) | `Flow` (Default) | `Pro` (Zero Compromise) |
|:---|:---|:---|:---|
| **Navigation** | Home, Changes, History, PRs, Sync | + Graph, Actions, Stashes, 3-Way Merge | + Time-Machine, Reflog, Compare Refs, Submodules/LFS, DevHub |
| **Diff & Staging** | File checkboxes, unified diff, commit | + Hunk staging, side-by-side diff, named stashes | + **Single-line staging**, **split hunk**, virtual lanes, `.patch` export |
| **History & Branching** | Linear list, switch/create branch | + Metro graph, stacked PR rail, cherry-pick, tags | + Interactive rebase builder, blast-radius preview, blame, Git-Flow |
| **GitHub & CI** | Create/view PR, clone any source | + Inline PR review, merge modes, live Actions logs | + DevHub stream, workflow dispatch, batch org mirroring |
| **Conflict & Recovery** | Guided banner (ours/theirs) | + 3-Way Merge Lab (both), `Ctrl+Z` undo | + Non-blocking conflict bookmarks, Time-Machine timeline, reflog rescue |
| **Keyboard** | Standard (`⌘K`, `⌘↵`) | + Command X-Ray footer | + **Lazygit single-key mode** (`j/k/s/u/c/p/f/b/d/g/h/r`) |

> **Switching modes never destroys data** — it only adapts visible navigation, toolbars, and power controls.

---

## 🗺️ Feature Tour

### 🏠 Home / Daily Pulse
**What:** Real-time engineering summary — today's commits, WIP cards, PR review queue, failed CI alerts, and permanent traffic/clones archive.
- **How to use:** Launch app → land on Home. Click any day on the heatmap to inspect that day's work. Click `[📋 Copy Standup]` for Markdown standup export.
- **Mode:** All (analytics depth grows: Easy=7D/30D overview → Flow=full ranges → Pro=language/time-of-day/anomaly spikes + CSV/JSON export)

### ☰ Changes & Hunks
**What:** Ultra-fast diff workbench with file/hunk/line staging, hunk splitting, virtual lanes, and smart commit composer.
- **How to use:** `Changes` tab → toggle `[Classic Staging]` / `[Virtual Lanes]`. Click file to see diff. Hover hunk → `[+ Stage Hunk]` / `[✂ Split Hunk]` / `[↺ Discard]`. Click line number for **single-line staging** (Pro). `[✨ Draft Commit]` generates Conventional Commit from diff. `[Export .patch]` saves unified diff.
- **Mode:** Easy (file staging, unified diff) → Flow (hunk staging, side-by-side, named stashes) → Pro (single-line, split hunk, virtual lanes, `.patch`, secret scan warning)

### ⎇ Graph & Stacks
**What:** 120 FPS Metro commit graph with stacked PR rail, interactive rebase, blame, compare refs, stashes, submodules/LFS, Git-Flow wizard.
- **How to use:** `Graph` tab → filter by `[All Branches]`, `[My Branches]`, `[Stacked PRs]`. Drag commits to reorder/squash/fixup. Right-click commit → `[Cherry-Pick]` / `[Revert]` / `[Tag]`. `[Compare Refs]` modal for `A..B` diff. `[Blame]` opens file timeline. `[Stashes]` panel save/apply/pop/drop. `[Git-Flow]` wizard.
- **Mode:** Flow (graph, stacked PRs, search, cherry-pick, revert, tag, stashes) → Pro (interactive rebase builder, blast-radius preview, compare refs, blame, submodules/LFS, Git-Flow)

### ⇅ Pull Requests
**What:** Full PR lifecycle — browse, checkout locally/in worktree, inline code review with suggestions, merge (merge/squash/rebase/auto).
- **How to use:** `Pull Requests` tab → filter `Needs Review` / `Mine` / `All Open`. Click PR → `[Checkout Locally]` or `[Open in Worktree]`. `Files Changed` tab → click `+` on diff line → write review → `[Insert Suggestion]` → `[Finish Review]` → `Approve` / `Request Changes`. `[Merge PR ▾]` picks strategy.
- **Mode:** All (Easy: create/view/merge; Flow: review, merge modes; Pro: full DevHub integration)

### ⚡ Actions / CI
**What:** Live workflow runs, expandable job/step tree with durations, re-run failed, manual dispatch.
- **How to use:** `Actions` tab → select run → expand jobs → click step for live ANSI log stream. `[Re-run Failed Jobs]`. `[Dispatch Workflow]` for `workflow_dispatch` triggers.
- **Mode:** Flow / Pro only

### ☁ Sync Center (Universal Clone + Profile Health)
**What:** Unified control plane for multi-account auth, background auto-sync, universal clone from **any source**, batch org mirror, 8-point profile health checklist with 1-click fixes.
- **How to use:** `Sync Center` → `[Download / Clone Any Repo]` → paste URL (`owner/repo`, `https://...`, `git@...`, `file://`, `.zip/.tar.gz`) → set Depth/Submodules/LFS → `[Clone]`. `[Batch Org Mirror]` → enter org/user URL → preview → `[Download Selected]`. `[Profile Health Checklist]` → `[⟳ Re-Check]` → per-item `[Fix]`.
- **Mode:** All (Easy: simplified clone modal; Flow: full options + health checklist; Pro: batch mirror, custom auth override, CLI command runner)
- **Sources supported:** GitHub/GHES, GitLab (nested groups), Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, SourceHut, SSH/HTTPS/file URLs, `.zip`/`.tar.gz` archives

### ⑂ 3-Way Merge Lab
**What:** Visual conflict resolver with Base/Ours/Theirs per-block actions (Accept Current / Incoming / Both / Edit).
- **How to use:** On conflict → auto-opens Merge Lab. Select file from left list. Per-block toolbar: `[Accept Current]` `[Accept Incoming]` `[Accept Both]` `[Edit]`. Bottom live result editor shows resolved state. `[Continue Rebase]` / `[Abort]`.
- **Mode:** Flow / Pro (Pro adds non-blocking conflict bookmarks)

### ⟲ Time-Machine & Worktrees
**What:** Universal undo log (reflog + pre-op snapshots) + visual worktree manager for parallel branch directories.
- **How to use:** `Time-Machine` tab → scroll operation log (`"3m ago: Rebased feat/auth"`, `"1h ago: Deleted branch"`). Click `[Restore This State]` for non-destructive rewind. Dangling commits section → `[Create Branch Here]`. `Worktrees` sub-tab → `[+ New Worktree]` → pick branch → path → `[Open in Editor]`.
- **Mode:** Pro only

### 📊 Profile Analytics
**What:** Permanent traffic/clones archive (>14 days), 52-week heatmap, coding rhythm (time-of-day), language distribution, anomaly spikes, CSV/JSON/standup/brag-doc export.
- **How to use:** `Home` (summary) → `Profile Analytics` tab (Pro) → select range `7D|14D|30D|90D|1Y|All`. Click heatmap day → updates work summary. `[Export CSV]` / `[Export JSON]` / `[📋 Copy Standup]` / `[📝 Export Weekly Brag Doc]`.
- **Mode:** Easy (Home summary) → Flow (full ranges, heatmap, referrers) → Pro (language bar, time-of-day histogram, anomaly spikes, exports)

### 🐙 GitHub Hub Tabs
**What:** Four tabs — **PRs** | **Issues** | **Releases** | **DevHub Stream** (multi-column: My PRs, Review Requests, Mentions, Watched, Releases).
- **How to use:** Top-right notifications bell → `DevHub Stream` or `Sync Center` → GitHub Hub. PRs: list/create/checkout/merge. Issues: filter/create/close. Releases: list/create with assets + download counts. DevHub: filter by label/repo/reason.
- **Mode:** Flow (PRs, Issues, Releases) → Pro (DevHub stream)

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
|:---|:---|
| `Ctrl/Cmd+K` | Command Palette |
| `Ctrl/Cmd+I` | Toggle Context Inspector |
| `Ctrl/Cmd+Z` | Universal Undo (Time-Machine) |
| `Esc` | Close overlays / modals |
| `Ctrl/Cmd+B` | Collapse/expand sidebar |
| `Ctrl/Cmd+Enter` | Commit (in composer) |

### Lazygit Single-Key Mode (Pro only)
Toggle with `[Lazygit Mode]` in footer or `Message::ToggleLazygitMode`.

| Key | Action |
|:---|:---|
| `q` | Quit Lazygit mode |
| `s` | Stage file/hunk |
| `u` | Unstage file/hunk |
| `c` | Commit |
| `p` | Push |
| `f` | Pull (fetch + fast-forward) |
| `b` | Branch switcher |
| `d` | Discard (with confirm) |
| `g` | Go to Graph |
| `h` | Go to Home |
| `r` | Sync (TriggerFullSync) |
| `?` | Show key hint strip |

---

## 💻 CLI & Credential Helper

```bash
# Open repo directly
gitrutero [PATH]

# Git credential helper protocol (speaks git's stdin/stdout protocol)
gitrutero credential-helper get
gitrutero credential-helper store
gitrutero credential-helper erase
```

### Recommended Git Config
The helper installs itself globally while preserving existing helpers (like `manager`):

```bash
git config --global credential.helper "gitrutero credential-helper"
```

**What it actually configures** (from `crates/gitrutero-git/src/lib.rs:1618-1652`):
- Reads existing `credential.helper` values via `git config --global --get-all credential.helper`
- Unsets all, then prepends `gitrutero credential-helper` (resolved to absolute exe path)
- Re-adds previous helpers as fallbacks
- Result: `git config --global --get-all credential.helper` shows `gitrutero credential-helper` first, then your previous helper(s)

The helper speaks Git's credential protocol: on `get` it emits `username=...` + `password=...` from the OS keyring vault; `store`/`erase` write/delete tokens in the vault keyed by `host:username`.

---

## 🏗️ Architecture

### 7-Crate Workspace

| Crate | Responsibility |
|:---|:---|
| **`gitrutero-core`** | Domain models, atomic JSON store (`store.json`), cross-OS keyring vault (Windows Credential Manager, macOS Keychain, Linux Secret Service) |
| **`gitrutero-diff`** | Pure-Rust diff parser, word-level spans, hunk splitter, single-line patches, side-by-side alignment, secret scanner |
| **`gitrutero-git`** | Git CLI wrapper: status/diff, staging (file/hunk/line), commits, fetch/pull/push, branch/rebase/worktree/stash/reflog/blame/compare, universal clone, SSH keygen, credential-helper |
| **`gitrutero-github`** | Async GitHub + multi-forge REST client: OAuth Device Flow, PAT/GHES, PRs/Reviews/Merge, Actions/Jobs/Logs, Issues, Releases, Notifications, traffic collector, SSH key upload |
| **`gitrutero-sync`** | Bounded-concurrency background sync daemon, ETag 304 cache preservation, safe AutoFastForward, batch download, traffic archival & aggregation |
| **`gitrutero-ui`** | `iced 0.13.1` GPU UI (`app.rs`), interactive charts & Metro Graph (`charts.rs`), GitHub Primer Dark theme |
| **`gitrutero-app`** | CLI entrypoint (`gitrutero [path]`, `gitrutero credential-helper`) and desktop GUI launcher |

### Design Guarantees
- **Single-writer `store.json`** — Only the UI actor thread calls `store.save()`; background sync returns deltas in `SyncCycleReport`, never writes directly
- **ETag 304 cloud-repo preservation** — On `304 Not Modified`, `run_full_sync_cycle` reuses `cached_cloud_repos` so `CloudOnly` repos never vanish after first sync
- **Pure-Rust dependencies** — Zero C toolchain required (`reqwest` with `native-tls`/`schannel`, `iced`/`wgpu`, `tokio`, `serde`); no `libgit2-sys`, `git2`, `ring`, or `tree-sitter` C builds

---

## 📚 Documentation Index

| Doc | Description |
|:---|:---|
| [docs/01_COMPETITOR_PARITY_MATRIX.md](docs/01_COMPETITOR_PARITY_MATRIX.md) | Every competitor tool & exact feature parity checklist (20 tools analyzed) |
| [docs/02_MODES_SIMPLE_FLOW_PRO.md](docs/02_MODES_SIMPLE_FLOW_PRO.md) | Exact behavior of `Easy`, `Flow`, and `Pro` modes with gating matrix |
| [docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md](docs/03_MULTI_SOURCE_CLONE_AND_SYNC.md) | Profile sync health (8 checks) & universal downloader from any source |
| [docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md](docs/04_PROFILE_ANALYTICS_DEEP_DIVE.md) | Detailed Profile Analytics, >14-day retention, exports |
| [docs/05_CLAUDE_CODE_IMPLEMENTATION_PLAN.md](docs/05_CLAUDE_CODE_IMPLEMENTATION_PLAN.md) | Ordered milestones, file-by-file tasks, verification gates |
| [docs/06_FEATURES_AND_USAGE.md](docs/06_FEATURES_AND_USAGE.md) | **Deep reference manual** — every feature: what, UI steps, CLI equivalent, mode gating |
| [DESIGN_AND_ARCHITECTURE.md](DESIGN_AND_ARCHITECTURE.md) | Architecture diagrams, data flow, crate boundaries, persistence invariants |
| [UI_LAYOUTS_AND_PAGES.md](UI_LAYOUTS_AND_PAGES.md) | Page-by-page visual spec with layout grids, component states, data bindings |

---

## 🔨 Building from Source & Verification Gates

```bash
# Windows PowerShell — ensure MinGW binutils on PATH
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH

# 1. Type-check all crates & tests
cargo check --offline --workspace --tests

# 2. Run full workspace unit tests
cargo test --offline --workspace

# 3. Build release binary
cargo build --offline -p gitrutero-app
```

**Verification checklist after every change:**
- ✅ `cargo check --offline --workspace --tests` → 0 errors, 0 warnings
- ✅ `cargo test --offline --workspace` → all tests pass
- ✅ `cargo build --offline -p gitrutero-app` → clean binary
- ✅ `gitrutero-app.exe --help` exits 0
- ✅ No regressions: `Easy` mode simplicity, 304/ETag cloud sync persistence, single-writer `store.json` safety

---

## 🗺️ Roadmap

- [ ] Milestone 1: Diff & Local Git parity (single-line staging, hunk split, `.patch`, rebase builder, blame, compare)
- [ ] Milestone 2: Universal download + Profile sync health (8 checks, batch org mirror)
- [ ] Milestone 3: Full GitHub Hub + Deep analytics (PR review, Actions jobs, Issues/Releases, DevHub, exports)
- [ ] Milestone 4: Mode-aware UI polish (animations, Lazygit mode, virtual lanes, merge lab, onboarding wizard)
- [ ] Milestone 5: Final verification gates & cross-platform packaging

---

## 📄 License

**Not yet licensed — all rights reserved by the author.**

---

<div align="center">

*Built with ❤️ in Rust • `iced` + `wgpu` + `tokio` + `reqwest` • Zero Electron • Zero libgit2*

</div>