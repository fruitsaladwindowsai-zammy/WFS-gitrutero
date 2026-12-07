# GitRutero — Real-World UI Layout & Page-by-Page Visual Specification

> [README](README.md) · [Architecture Internals](ARCHITECTURE.md) · [Configuration & Schema](CONFIGURATION.md) · [Product Spec](DESIGN_AND_ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

> This document specifies **every screen, layout grid, component, interactive state, and real-world data layout** of GitRutero across desktop viewports (minimum `1120×720`, optimal `1440×900+`, adaptive compact collapse `< 960px`). Note: references to `GPUI` below reflect the original design draft; the shipped UI uses **`iced 0.13.1` (`wgpu` + `tiny-skia`)**.
> Companion mockups: see [`ui-mockups/*.jpg`](ui-mockups/).

---

## 1. Global Application Shell (Persistent Chrome)

Every page lives inside a unified, frameless GPU-rendered shell (`GPUI`) with four fixed structural zones:

```text
+---------------------------------------------------------------------------------------------------+
| TOP OMNIBAR (48px height, border-b 1px)                                                           |
| [Repo: zaman/WFS-gitrutero v] [Branch: feat/auth-sync v] [Sync: ↓0 ↑2 ⟳]                          |
| [🔍 Cmd+K Search repos, PRs, commits, commands...]      [Mode: Simple|Flow|Pro] [@zaman v] [🔔3][⚙]|
+------+-------------------+---------------------------------------------------+--------------------+
| RAIL | SUB-NAV / LIST    | MAIN WORKSPACE CANVAS                             | CONTEXT INSPECTOR  |
| 56px | 240px (collapsible| (Fluid flex-1, min 480px)                         | 300px (collapsible)|
|      |                   |                                                   |                    |
+------+-------------------+---------------------------------------------------+--------------------+
| STATUS & X-RAY FOOTER (30px height, border-t 1px)                                                 |
| [⟲ Undo: Rebased feat/auth (Ctrl+Z)]   [X-Ray: git fetch --all --prune]   [Auto-Sync On • 120 FPS]|
+---------------------------------------------------------------------------------------------------+
```

### Shell Dimensions & Behavior
* **Top Omnibar (`48px`):**
  * Left: Repo Switcher dropdown (fuzzy filter + recent + starred), Branch/Worktree picker (shows ahead/behind + dirty indicator), and animated **Sync Pill** (`Fetch / Pull / Push`).
  * Center: `Cmd/Ctrl+K` Command Palette trigger pill.
  * Right: **Complexity Mode Pill** (`Simple` | `Flow` | `Pro`), **Account & Identity Pill** (`@zaman • Personal` with active credential dot), **Notifications Bell** (with unread counter + slide-over inbox), and **Settings Gear**.
* **Primary Icon Rail (`56px`) + Secondary Sidebar (`240px`, collapsible with `Cmd+B`):**
  * Automatically adapts to Complexity Mode:
    * `Simple`: *Home*, *Changes*, *History*, *Pull Requests*, *Sync Center*.
    * `Flow`: Adds *Graph & Stacks*, *Actions / CI*, *Stashes*.
    * `Pro`: Adds *Virtual Lanes*, *3-Way Merge Lab*, *Time-Machine & Rescue*, *Worktrees*, *X-Ray Footer*.
* **Context Inspector (`300px`, collapsible with `Cmd+I`):** Shows contextual details for whatever is selected (Commit metadata + changed files, PR reviewers + checks, Traffic referrer breakdown, or Identity binding rule).
* **Status & X-Ray Footer (`30px`):** Displays the latest **Time-Machine Undo** action on the left, live **Git Command X-Ray** (`git ...` / `gh ...` equivalent with copy button) in the center, and **Auto-Sync / FPS / Keyring health** on the right.

---

## 2. Page 1 — Home / Daily Pulse *(Default Launch Screen)*

**Purpose:** Greet the user with a real-world summary of today's engineering work, "Resume Where You Left Off" WIP cards, and persistent GitHub Traffic & Clones analytics saved past GitHub's 14-day cutoff.

### Layout Grid
1. **Greeting & Action Header (`56px`):**
   * Left: `"Good morning, @zaman"` + date + active account filter (`All Accounts (2)` / `Personal` / `Work`).
   * Right: Time-Range Segmented Control (`7D` | `14D` | `30D` | `90D` | `1Y` | `All Time`) + `[📋 Copy Standup Summary]` button (copies Markdown report of today's commits, PRs, and WIP).
2. **KPI Strip (4 Equal Cards, `92px` height):**
   * Card 1: **Commits Today** (`14`, `+4 vs avg`, emerald sparkline)
   * Card 2: **Total Views (30D)** (`18,420`, `↑ 22%`, unique visitors `6,890`)
   * Card 3: **Total Clones (30D)** (`3,910`, `↑ 15%`, unique cloners `1,420`)
   * Card 4: **Stars & Releases** (`1,248 ★`, `+34 this month`, `412 release downloads`)
3. **Middle 2-Column Split (`5fr / 7fr`):**
   * **Left — Today's Work & Attention Queue:**
     * *Resume WIP Cards:* Repo name, branch pill, dirty file count or unpushed commits, CI badge, and 1-click `[Open Changes]` / `[Push ↑2]`.
     * *Attention Queue:* PRs requesting your review, failed CI runs, and unread `@mentions`.
   * **Right — Interactive Views & Clones Timeline Chart:**
     * Dual-series smooth area chart (`Views` + `Clones`) rendered in SVG/GPU canvas.
     * **14-Day GitHub Cutoff Line:** Vertical dashed marker separating GitHub's live 14-day window (right) from GitRutero's **SQLite Archived History** (left, shaded subtly with badge `"Saved locally beyond 14d"`).
     * Interactive crosshair tooltip showing exact date, views, unique visitors, clones, unique cloners, and top referrer for that day.
     * Bottom mini-bar: Top Referrers (`github.com 48%`, `news.ycombinator.com 21%`, `reddit.com 14%`, `google.com 11%`).
4. **Bottom 2-Column Split (`7fr / 5fr`):**
   * **Left — Clickable Activity Heatmap:** 16-week / 52-week contribution matrix; clicking any day updates the Today's Work card to inspect that day's commits & PRs.
   * **Right — Top Repos by Clones & Views:** Ranked list with progress bars and 1-click jump into each repo's workspace.

---

## 3. Page 2 — Changes & Interactive Hunk Workbench

**Purpose:** Replace GitHub Desktop's basic diff list with ultra-fast hunk/line staging, hunk splitting, Virtual Branch lanes, and a smart commit composer.

### Layout Grid (3-Column Workbench)
1. **Left Panel (`290px`) — Changed Files / Virtual Lanes + Commit Composer:**
   * **Top Mode Toggle:** `[Classic Staging]` vs `[Virtual Lanes (GitButler)]`.
   * *Classic Mode:* Grouped into **Staged Changes (2)** and **Unstaged Changes (4)** with file status badges (`M`, `A`, `D`, `R`), `+line/-line` pills, and checkboxes.
   * *Virtual Lanes Mode:* Colored drop-zone lanes (e.g., `Lane 1: feat/auth-ui` [indigo], `Lane 2: fix/scroll-perf` [amber], `Unassigned` [neutral]). Users drag files or hunks directly into a lane and click `[Create Branch & PR]` on any lane independently.
   * **Bottom Sticky Commit Composer (`210px`):**
     * Conventional Commit quick-chips (`feat`, `fix`, `refactor`, `docs`, `chore`).
     * Summary input (`72-char` soft counter ring) + Description box with `#123` Issue & `@user` Co-Author autocomplete.
     * Pre-commit safety banner (e.g. `"✓ No secrets or >50MB binaries detected"`).
     * Author & Signing pill (`@zaman • SSH Verified ✓`) + `[Commit to feat/auth (Cmd+Enter)]` + `[Amend]` toggle.
2. **Center Canvas (`flex-1`) — Interactive Diff Viewer:**
   * **Diff Header:** File path breadcrumb, `[Unified | Side-by-Side]` toggle, `[Ignore Whitespace]`, `[Expand Context ↕]`, and file-level `[Stage File]` / `[Discard]`.
   * **Code Diff Body (`Tree-sitter` + `imara-diff`):**
     * Line numbers (`old | new`) clickable/shift-clickable for **individual line staging**.
     * **Word-level / char-level highlight** inside modified lines so exact token edits pop immediately.
     * Floating **Hunk Toolbar** on hover (`[+ Stage Hunk]`, `[✂ Split Hunk]`, `[↺ Discard]`, `[→ Lane]`).

---

## 4. Page 3 — Visual Metro Commit Graph & Stacked PR Rail

**Purpose:** Make branch history, merges, rebases, and PR dependency stacks tactile and risk-free.

### Layout Grid
1. **Top Graph Toolbar (`44px`):**
   * Filter pills: `[All Branches]`, `[My Branches + Main]`, `[Stacked PRs]`, author filter, and instant **Full-Text + Diff Search (`git -S`)**.
   * **Blast-Radius Preview Toggle:** Simulate `[Rebase onto main]` or `[Reset --hard]` visually on the graph before committing to it.
2. **Left Collapsible Rail (`220px`) — Branches & Stacked PR Tree:**
   * Tree view of Local Branches, Remotes, Tags, and **PR Stack Groups**:
     * e.g., `Stack: Auth Redesign` -> `1/3 feat/auth-core (#410 ✓)` -> `2/3 feat/auth-ui (#411 ⟳)` -> `3/3 feat/auth-tests (Draft)`.
     * Downstream branches whose parent changed display `[Needs Restack]` + a 1-click `[Restack Stack]` button.
3. **Center Canvas (`flex-1`) — 120 FPS Metro Graph:**
   * Leftmost `120px` gutter: Color-coded Bézier lanes with glowing `HEAD` ring, merge connectors, and tag/branch badges.
   * Commit row: `[Commit Subject] [PR #411 Pill] [CI ✓/✗] [Author Avatar] [Time] [7-char SHA]`.
   * **Direct Drag-and-Drop:** Dragging Commit A onto Commit B highlights a magnetic action halo (`Squash`, `Fixup`, `Reorder`).
4. **Right Inspector (`300px`) — Selected Commit / Compare Ref Details:**
   * Full message, GPG/SSH signature verification box, parent SHAs, and list of changed files (click any file to slide open inline diff).

---

## 5. Page 4 — Pull Requests & Inline Code Review Workbench

**Purpose:** Full GitHub PR lifecycle inside the desktop app—browse, checkout, review line-by-line, suggest changes, and merge without opening a browser.

### Layout Grid
1. **Left PR List (`280px`):**
   * Filter tabs: `Needs Review (3)`, `Mine (2)`, `All Open (12)`.
   * Cards show PR `#number`, title, author, CI status dot, review badge (`Approved` / `Changes Requested`), and stack badge (`2/3`).
2. **Center PR Workbench (`flex-1`):**
   * **PR Sticky Header:** Title, `#411`, `feat/auth-ui -> feat/auth-core`, `[Checkout Locally]` / `[Open in Worktree]` buttons, and `[Merge PR ▾]` (`Squash & Merge`, `Rebase & Merge`, `Auto-Merge`).
   * **Sub-tabs:** `[Conversation]` | `[Files Changed (8)]` | `[Checks (4/4)]` | `[Commits (3)]`.
   * **Inline Review Mode (`Files Changed`):**
     * Clicking `+` on any diff line opens an inline review card with Markdown editor, `[Insert Suggestion]` (pre-fills selectable code block), and `[Add to Pending Review]`.
     * Top bar shows `[Finish Review (2 pending) ▾]` -> `Approve`, `Comment`, `Request Changes`.

---

## 6. Page 5 — GitHub Actions / CI Live Console

**Purpose:** Real-time workflow monitoring, log inspection, and job re-runs directly alongside your branches.

### Layout Grid
1. **Left Workflow Runs List (`270px`):** Filter by branch/workflow (`CI Build & Test`, `Release Multi-OS`, `Clippy & Audit`), showing status icons (`✓`, `✗`, `⟳`), trigger (`push`, `pull_request`), and duration.
2. **Middle Job & Step Tree (`240px`):** Expandable jobs (`ubuntu-latest`, `windows-latest`, `macos-14`) -> individual steps with proportional duration bars (`cargo test — 1m 14s`).
3. **Right Live Log Stream (`flex-1`):** Virtualized ANSI-colored terminal output with `[Jump to First Error]`, line search, `[Re-run Failed Jobs]`, and `[Dispatch Workflow]`.

---

## 7. Page 6 — Repo Sync Center, Auth & Credential Health

**Purpose:** Unified control plane for multi-account GitHub authentication, OS credential helpers, SSH keys, and automatic background sync across all repositories.

### Layout Grid
1. **Top Credential & Auth Health Strip (`76px`):**
   * Active Accounts: `@zaman (Personal • OAuth Device)` + `@zaman-work (Acme Corp • GHES)` + `[+ Add Account]`.
   * Health Badges: `[✓ OS Keyring Vault]` `[✓ git-credential-helper Active]` `[✓ Ed25519 SSH + Commit Signing]` `[Rate Limit: 4,912 / 5,000 (ETag 304)]`.
2. **Filter & Bulk Action Bar:**
   * Filter pills: `[All (42)]`, `[Needs Attention (3)]`, `[Cloud Only (14)]`, `[Auto-Sync On (25)]`, plus Workspace Roots selector (`~/Projects`, `~/Work`) and `[⟳ Sync All Now]`.
3. **Interactive Multi-Repo Table:**
   * Columns: `Repository`, `Account Binding`, `Sync State` (`Synced 12s ago`, `⟳ Fetching 64%`, `! Dirty + Behind ↓2`, `☁ Cloud Only`, `📁 Local Only`), `Branch & Ahead/Behind`, `Auto-Sync Policy` dropdown (`Fetch Only` | `Auto Fast-Forward` | `Auto-Clone` | `Paused`), and `Action` (`[Open]`, `[Clone 1-Click]`, `[Publish to GitHub]`).

---

## 8. Page 7 — 3-Way Merge & Conflict Lab

**Purpose:** Turn stressful merge/rebase conflicts into a calm, guided, visual editor.

### Layout Grid
1. **Top Conflict Banner (`52px`):**
   * `"Resolving Rebase Conflict: feat/auth onto main"` + Progress Ring (`2 of 3 conflicts resolved`) + `[Next Conflict (Alt+↓)]` + `[Abort Rebase]` / `[Continue Rebase ✓]`.
2. **Left Conflicted Files List (`240px`):** Lists conflicted files with remaining conflict block counts (`src/auth/oauth.rs (2)`, `Cargo.toml (1)`).
3. **Center 3-Way Editor (`flex-1`):**
   * Top Split: **Current (`Ours` — `feat/auth`)** on left vs **Incoming (`Theirs` — `main`)** on right, with shared **Base** diff toggle.
   * Per-conflict action strip: `[Accept Current]` `[Accept Incoming]` `[Accept Both]` `[Edit Manually]`.
   * Bottom Full-Width **Live Result Editor** (`Tree-sitter` syntax highlighted) with resolved blocks collapsing cleanly with green checkmarks.

---

## 9. Page 8 — Time-Machine Undo, Rescue Center & Worktrees

**Purpose:** Total safety net for history surgery plus parallel branch directories without stashing.

### Layout Grid (2 Tabs / Split)
1. **Time-Machine Operation Log & Reflog Rescue:**
   * Chronological feed of every Git & GitRutero action (`"3m ago: Rebased feat/auth onto main"`, `"18m ago: Hard reset src/ui.rs"`, `"1h ago: Deleted branch exp/test"`).
   * Selecting any historical state previews the exact before/after commit graph and file diffs; clicking `[Restore This State]` performs a non-destructive rewind.
   * **Dangling Commits Section:** Lists unreachable commits recovered from reflog with 1-click `[Create Branch Here]`.
2. **Visual Git Worktrees Manager:**
   * Lists active worktrees (`~/Projects/WFS-gitrutero` on `feat/auth`, `~/Projects/WFS-gitrutero-pr411` on `PR #411`), dirty status, disk usage, and 1-click `[+ New Worktree]`, `[Open in Zed/VS Code]`, or `[Prune Clean]`.

---

## 10. Global Overlays & Interactive Modals

1. **`Cmd/Ctrl+K` Command Palette:** Centered floating glass modal (`640px` wide) searching across Repositories, Branches, Commits, PRs, Actions, and Git Commands with keyboard shortcut badges.
2. **Onboarding & GitHub Auth Wizard:** 4-step guided flow (*1. Sign in via Device Code / PKCE / PAT* -> *2. Enable OS Keyring & Credential Helper / Ed25519 SSH* -> *3. Pick Local Workspace Folders* -> *4. Initial Auto-Discovery & Traffic Archive Sync*).
3. **Notification Drawer (`Bell`):** Slide-over inbox grouping *Review Requests*, *CI Failures*, *Mentions*, and *New Releases* with `[Mark Read]`, `[Mute Thread]`, and `[Open PR]` actions.
