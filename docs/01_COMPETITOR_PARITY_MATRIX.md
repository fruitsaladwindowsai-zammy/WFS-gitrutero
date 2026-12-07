# 01 — Competitor Parity Matrix (All Competing Git, GitHub & Multi-Forge Tools)

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

Claude Code MUST ensure **every signature capability** across all competing tools listed below is implemented cleanly in GitRutero, surfaced under the appropriate complexity mode (`Easy/Simple`, `Flow`, `Pro`).

---

## 1. Complete Competitor Landscape (20 Tools Analyzed)

### Group A — Official & GitHub Ecosystem Tools
1. **GitHub Desktop** — Beginner-friendly staging, co-author tags, branch safety prompts, create PR, open in editor/terminal, discard changes.
2. **GitHub CLI (`gh`)** — Full PR lifecycle (`create`, `checkout`, `review`, `merge`), Issues (`list`, `create`, `close`), Actions (`run list`, `jobs`, `rerun`, `workflow_dispatch`), Releases (`list`, `create`), Repo clone/fork/view.
3. **DevHub** — Multi-column activity streams (My PRs, Review Requests, Mentions, Watched Repos, Releases), advanced label/repo filters.
4. **Gitify** — Always-available unread notification badge, filter by reason (`review_requested`, `mention`, `ci_activity`), mark-read & mute/unsubscribe thread.
5. **GitHub Web UI** — Inline line-by-line PR diff review, `suggestion` code blocks, pending review batches, Merge / Squash / Rebase / Auto-merge, Releases asset download stats, Repo Traffic Insights.

### Group B — Native & Power Desktop Git Clients
6. **Fork** — Ultra-fast UI, Interactive Rebase builder, visual Blame, 3-Way Merge Conflict solver, Named Stashes, Cherry-pick, Revert, Tags, Custom Commands.
7. **Sublime Merge** — High-speed virtualized diff & commit list, **word/char-level inline diff highlighting**, `Ctrl/Cmd+K/P` Command Palette, hunk/line staging, built-in 3-way merge.
8. **GitKraken Desktop** — Colorful Bezier Metro Commit Graph, drag-and-drop rebase/squash, visual conflict editor, GitHub Issues panel, **AI/Smart Commit Message Drafting**, Git-Flow.
9. **Tower** — **Single-line staging**, Quick Actions palette, multi-account/multi-host profiles, universal undo, **Submodules manager**, Git-Flow.
10. **SmartGit** — 3-way merge assistant, **Reflog & dangling commit recovery**, log graph filtering, multi-host support.
11. **SourceTree** — **Git-Flow wizard** (`init`, `feature/release/hotfix start/finish`), **Git LFS tracking & pull/status**, **`.patch` export & apply**.
12. **GitExtensions** — **Live raw CLI command preview (`Command X-Ray`)**, external editor/terminal/explorer shell hooks, custom user command runner with stdout/stderr console.
13. **Gittyup** *(ex-GitAhead)* — Fast semantic commit graph, **instant full-text & diff content search (`git log -S` pickaxe + `--grep`)**.
14. **Gitnuro** — Clean minimalist interactive rebase (`Pick / Reword / Squash / Fixup / Drop`, move up/down).
15. **GitUp** — **Time-Machine Universal Undo** (reverses commits, resets, rebases, deleted branches via pre-op snapshots + reflog) & live repository topology map.

### Group C — Next-Gen Workflow & Multi-Forge Innovators
16. **GitButler** — **Virtual Branches** (assign files/hunks to parallel colored lanes without `git checkout`, turn any lane into a real branch & PR).
17. **Graphite (`gt`)** — **Stacked PRs** (visual dependency chain `1/3 -> 2/3 -> 3/3`, detect out-of-sync bases, 1-click **Cascade Restack**).
18. **Jujutsu (`jj`)** — **Non-Blocking Conflict Bookmarks** & Operation Log (bookmark a conflicted state, switch context cleanly, resume resolution later).
19. **GitLens (VS Code)** — **Line-by-line inline Blame**, **File History Timeline slider**, **Authorship Heatmap**, **Visual Worktree Manager**, **Compare Any Two Refs** (`Branch/Tag/SHA A vs B`).
20. **Lazygit (TUI)** — **Keyboard-First Single-Key Mode** (`j/k` move, `Space` stage, `a` stage all, `c` commit, `p` push, `f` fetch, `s` squash, `?` help bar) & **Hunk Splitting**.

---

## 2. Master Feature Implementation Checklist

Every row below maps a competitor feature to its exact target crate and UI location.

| Feature | Inspiration | Target Crate(s) | UI Location | Mode | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| File & Hunk Staging + Split Hunk | GitHub Desktop, Lazygit | `gitrutero-diff`, `gitrutero-git` | Changes | Easy / Pro | Implemented (enhance UI) |
| **Single-Line Staging (`build_single_line_patch`)** | Tower, Sublime Merge | `gitrutero-diff`, `gitrutero-git` | Changes (Diff lines) | **Pro** | Model/Diff ready -> Wire Git & UI |
| **True Side-by-Side Diff Columns + Word Highlight** | Sublime Merge, Fork | `gitrutero-diff`, `gitrutero-ui` | Changes, PRs | Easy / Flow / Pro | `side_by_side_rows` ready -> Wire UI |
| **Discard File / Discard Hunk (with confirm)** | GitHub Desktop, Fork | `gitrutero-git`, `gitrutero-ui` | Changes | Easy / Flow / Pro | **To Implement** |
| **Pre-Commit Secret & Large-File Guardrail** | GitRutero / GitKraken | `gitrutero-diff`, `gitrutero-ui` | Changes (Composer) | Easy / Flow / Pro | `scan_diff_for_secrets` ready -> Wire UI |
| **Smart Draft Commit Message (`[✨ Draft]`)** | GitKraken | `gitrutero-git`, `gitrutero-ui` | Changes (Composer) | Flow / Pro | **To Implement** |
| **`.patch` Export & Apply** | SourceTree, GitHub Desktop | `gitrutero-git`, `gitrutero-ui` | Changes | **Pro** | **To Implement** |
| **Virtual Branches -> Create Branch & PR** | GitButler | `gitrutero-git`, `gitrutero-ui` | Changes (Virtual Lanes) | **Pro** | Partial -> Complete branch creation |
| **Metro Commit Graph + Blast-Radius Preview** | GitKraken, GitUp | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | Flow / Pro | Implemented |
| **Graph Search (`--grep` + `-S` diff pickaxe)** | Gittyup, Sublime Merge | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | Flow / Pro | **To Implement** |
| **Interactive Rebase Builder (Pick/Squash/Fixup/Drop/Move)** | Fork, Gitnuro, Lazygit | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | **Pro** | **To Implement** |
| **Cherry-Pick, Revert, Tag Creation** | Fork, Tower | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | Flow / Pro | **To Implement** |
| **Compare Any Two Refs (`A..B` commits + diff)** | GitLens, Fork | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | **Pro** | **To Implement** |
| **Visual Blame & File History Timeline** | GitLens, Fork | `gitrutero-git`, `gitrutero-ui` | Graph / File Drawer | **Pro** | **To Implement** |
| **Named Stashes (Save/Apply/Pop/Drop)** | Fork, Tower, SourceTree | `gitrutero-git`, `gitrutero-ui` | Graph / Stashes | Flow / Pro | **To Implement** |
| **Reflog & Dangling Commit Rescue** | SmartGit, GitUp | `gitrutero-git`, `gitrutero-ui` | Time-Machine | **Pro** | **To Implement** |
| **Time-Machine Universal Undo (`Ctrl+Z`)** | GitUp | `gitrutero-core`, `gitrutero-git` | Footer & Time-Machine | Flow / Pro | Implemented (expand coverage) |
| **Stacked PRs Detection & Cascade Restack** | Graphite | `gitrutero-git`, `gitrutero-ui` | Graph & Stacks | Flow / Pro | Partial -> Wire restack engine |
| **3-Way Merge Lab + Non-Blocking Conflict Bookmark** | SmartGit, Fork, Jujutsu | `gitrutero-git`, `gitrutero-ui` | 3-Way Merge Lab | Flow / Pro | Implemented (add Base + Bookmark) |
| **Visual Worktrees Manager (Create/Open/Remove)** | GitLens | `gitrutero-git`, `gitrutero-ui` | Time-Machine & Worktrees | **Pro** | Partial -> Add Remove/Prune/Open |
| **Git-Flow Wizard, Submodules & Git LFS Controls** | SourceTree, Tower | `gitrutero-git`, `gitrutero-ui` | Graph / Pro Drawer | **Pro** | **To Implement** |
| **In-App PR Files Diff, Create PR, Checkout PR, Merge PR** | GitHub Web, `gh` | `gitrutero-github`, `gitrutero-ui` | Pull Requests | Easy / Flow / Pro | **To Implement** |
| **Real Actions Jobs/Steps, Re-run Failed & Dispatch** | GitHub Web, `gh` | `gitrutero-github`, `gitrutero-ui` | Actions / CI | Flow / Pro | **To Implement** |
| **Issues & Releases Management** | GitHub Web, `gh` | `gitrutero-github`, `gitrutero-ui` | GitHub Hub Tabs | Flow / Pro | **To Implement** |
| **DevHub Multi-Column Stream & Gitify Inbox Controls** | DevHub, Gitify | `gitrutero-github`, `gitrutero-ui` | Inbox / Hub Stream | Flow / Pro | **To Implement** |
| **Universal Clone/Download From Any Source** | All + GitLab/Bitbucket/Gitea | `gitrutero-git`, `gitrutero-github` | Sync Center / Clone Modal | Easy / Flow / Pro | **To Implement** |
| **Profile Sync Health & Deep Analytics (>14d)** | GitRutero Signature | `gitrutero-core`, `gitrutero-sync`, `gitrutero-ui` | Home & Profile Analytics | Easy / Flow / Pro | **Expand in Detail** |
| **Lazygit Keyboard Mode (`j/k/Space/c/p/f/?`)** | Lazygit | `gitrutero-ui` | Global | **Pro** | **To Implement** |
| **Open in IDE/Terminal & Custom User Commands** | GitExtensions, Fork, GH Desktop | `gitrutero-git`, `gitrutero-ui` | Top Bar & Pro Drawer | Easy / Flow / Pro | **To Implement** |
