# 02 — Expanded Complexity Modes (`Easy / Simple`, `Flow`, `Pro`)

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

GitRutero uses **progressive disclosure** via a 1-click mode selector (`Easy` | `Flow` | `Pro`) in the top omnibar (`ComplexityMode::Easy`, `ComplexityMode::Flow`, `ComplexityMode::Pro`). Switching modes **never destroys or migrates data**—it simply adapts visible navigation items, toolbars, and power controls.

> **Implementation Note:** In `crates/gitrutero-core/src/models.rs`, the simple preset variant is named `ComplexityMode::Easy` (replacing earlier `"Simple"` naming while representing the zero-jargon Easy mode in `Easy | Flow | Pro`).

---

## 1. Mode Comparison Matrix

| Area | `Easy` (Beginner / GitHub Desktop Replacement) | `Flow` (Default Everyday Developer) | `Pro` (100% of All Competitor Features) |
| :--- | :--- | :--- | :--- |
| **Navigation Rail** | `Home / Pulse`, `Changes`, `History`, `Pull Requests`, `Sync & Clone` | + `Graph & Stacks`, `Actions / CI`, `3-Way Merge Lab`, `Stashes` | + `Time-Machine & Worktrees`, `Reflog Rescue`, `Compare Refs`, `Submodules & LFS`, `DevHub Stream` |
| **Home / Daily Pulse** | Today's Work summary, Resume WIP cards, Copy Standup, Views & Clones overview, Local + Cloud list | + Full 7D/30D/90D/1Y/All analytics, Heatmap click-filter, Referrers & Paths, Top Repos | + Full **Profile Analytics** deep dive (Release downloads, Language breakdown, PR turnaround, Anomaly spikes, CSV/JSON export) |
| **Changes & Diff** | Checkboxes to stage/unstage files, Stage All, Unified diff, Commit + Amend + Push, Secret guardrail, Discard confirm | + Stage Hunk, Side-by-Side diff columns, Smart `[✨ Draft Commit]`, Named Stash quick-save | + **Single-Line Staging**, **Split Hunk**, **Virtual Lanes (`GitButler`)** with `[Branch from Lane]`, **`.patch` Export & Apply**, Word-level token highlights |
| **History & Branching** | Clean linear commit list, Switch/Create branch, Fetch/Pull/Push | + **Metro Commit Graph**, Stacked PR Rail, Cherry-pick, Revert, Create Tag, Graph Search (`--grep`) | + **Interactive Rebase Builder** (`Pick/Reword/Squash/Fixup/Drop`, reorder), **Blast-Radius Dry-Run**, **Diff Search (`-S`)**, **Compare Any 2 Refs**, **Visual Blame & File Timeline**, **Git-Flow Wizard**, **Graphite Cascade Restack** |
| **GitHub / Multi-Forge** | Create PR, View PR, Clone from Any Source, Auto-Sync check | + **Inline PR Review** + `[Suggest Change]`, Merge/Squash/Rebase PR, **Live Actions CI Logs + Re-run**, Issues & Releases | + **DevHub Multi-Column Activity Stream**, Workflow Dispatch (`workflow_dispatch`), Batch Org/Profile Mirroring, Custom External Commands |
| **Conflict & Recovery** | Guided Conflict Banner (`Accept Current` / `Accept Incoming`) | + Full **3-Way Merge Lab** (`Accept Both`), `Ctrl+Z` Undo latest | + **Non-Blocking Conflict Bookmarks (`jj`-style)**, **Time-Machine Snapshot Timeline**, **Reflog Dangling Commit Rescue**, **Visual Worktrees Manager** |
| **Keyboard & X-Ray** | Standard shortcuts (`⌘K` Palette, `⌘↵` Commit) | + Collapsible `Command X-Ray` footer (`git`/`gh` commands) | + **Lazygit Single-Key Mode** (`j/k`, `Space`, `a`, `s`, `c`, `p`, `f`, `?` key-hint strip) + Custom CLI command runner |

---

## 2. Detailed UX Rules Per Mode

### 2.1 `Easy` Mode Rules (Zero Intimidation)
1. **Plain English Labels:** Replace jargon with human clarity (`"Save Staged Snapshot"` -> `"Commit to <branch>"`, `"FF Pull"` -> `"Update from Origin"`, `"Fetch"` -> `"Check for Updates"`).
2. **Safe Defaults Only:**
   - Hide `Force Push`, `Reset --hard`, `Interactive Rebase`, `Reflog`, `Virtual Lanes`, and `Worktrees`.
   - Switching branches with dirty changes automatically prompts: `[Bring Changes]` / `[Stash & Switch]`.
   - Pre-commit secret guardrail (`scan_diff_for_secrets`) remains **always active** even in `Easy` mode.
3. **Clone Any Repo Modal:** Simplified 1-field URL/Slug input (`github.com/user/repo`, `gitlab.com/...`, `https://...`, `.zip`) + Destination folder picker.

### 2.2 `Flow` Mode Rules (Recommended Default)
1. Unlocks the full **Metro Commit Graph**, **In-App PR Review** (files diff + inline suggestions + merge), **GitHub Actions** live jobs/logs, **Issues & Releases** tabs, **Named Stashes**, **3-Way Merge Lab**, and **Hunk Staging**.
2. Keeps **Command X-Ray** visible in the footer so users passively learn the underlying `git` and `gh` commands.

### 2.3 `Pro` Mode Rules (Zero Compromise — All Competitor Features)
1. Unlocks **every single power feature** in [docs/01_COMPETITOR_PARITY_MATRIX.md](01_COMPETITOR_PARITY_MATRIX.md).
2. Exposes an expandable **Pro Toolstrip** inside `Changes`, `Graph`, and `Sync Center` plus a toggleable **Lazygit Keymap Strip** (`[j/k] Navigate  [Space] Stage  [l] Line Stage  [x] Split  [r] Rebase  [b] Blame  [?] Help`) in the footer.
3. Exposes **Inspector Tabs** in the Right Context Inspector (`Details` | `Blame & File History` | `Compare Refs` | `Submodules & LFS` | `Custom Commands`).
