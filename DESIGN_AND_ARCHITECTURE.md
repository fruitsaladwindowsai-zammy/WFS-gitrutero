# GitRutero — Complete Research, Product Specification & Modern Rust UI/UX Design

> [README](README.md) · [Architecture Internals](ARCHITECTURE.md) · [Configuration & Schema](CONFIGURATION.md) · [UI Layouts](UI_LAYOUTS_AND_PAGES.md) · [Contributing](CONTRIBUTING.md)

> **Project Vision:** A cross-platform (Windows, macOS, Linux), 100% Rust-native desktop replacement for GitHub Desktop that combines **GitHub Desktop's approachability** with **every standout capability of modern Git & GitHub tools**—wrapped in a GPU-accelerated, smoothly animated, deeply interactive interface where Git concepts are visual, reversible, and effortless to understand.

> **STATUS — Core product DELIVERED (v0.1.0).** The 7-crate workspace builds with 0 errors / 0 warnings, the full test suite passes, and Phases 0–5 of the roadmap (§13) are shipped. Two framework substitutions were made versus the original research: **iced 0.13 + wgpu** instead of GPUI, and **async `git` CLI subprocesses** instead of gix/git2/rusqlite — both to keep the build pure-Rust with zero C-compiler dependencies (§4). This document is the original product specification; sections marked **DELIVERED** reflect what shipped, and aspirational sections remain as the Phase 6 backlog.

---

## Table of Contents
1. [Executive Summary & Design Philosophy](#1-executive-summary--design-philosophy)
2. [Comprehensive Research: All GitHub & Git Applications](#2-comprehensive-research-all-github--git-applications)
3. [Unified Feature Matrix (Embedding All Competitor Strengths)](#3-unified-feature-matrix-embedding-all-competitor-strengths)
4. [Rust Technology Stack Evaluation (GUI, Git, GitHub, Diff, Storage)](#4-rust-technology-stack-evaluation)
5. [Modern UI & Visual Design System](#5-modern-ui--visual-design-system)
6. [GitHub Authentication, User Credentials & Automatic Multi-Repo Sync](#6-github-authentication-user-credentials--automatic-multi-repo-sync)
7. [First-Page Account Command Center, Today's Work & Persistent Traffic Analytics](#7-first-page-account-command-center-todays-work--persistent-traffic-analytics)
8. [Screen-by-Screen Interactive UX & Wireframes](#8-screen-by-screen-interactive-ux--wireframes)
9. [Motion & Smooth Animation Choreography (60–120 FPS)](#9-motion--smooth-animation-choreography-60120-fps)
10. [Signature Interactive & "Git Without Fear" Mechanics](#10-signature-interactive--git-without-fear-mechanics)
11. [System Architecture & Crate Blueprint](#11-system-architecture--crate-blueprint)
12. [Cross-Platform OS Integration & Packaging](#12-cross-platform-os-integration--packaging)
13. [Phased Delivery Roadmap](#13-phased-delivery-roadmap)

---

## 1. Executive Summary & Design Philosophy

### Why Replace GitHub Desktop?
GitHub Desktop lowered the barrier for Git beginners, but it suffers from three major structural limitations:
1. **Heavy Electron Runtime:** High RAM usage, sluggish diff scrolling on large repositories, and non-native feel.
2. **Shallow Power & GitHub Coverage:** No visual commit graph, no interactive rebase, no 3-way merge tool, no stacked PR management, no in-app PR line-by-line code review/approvals, no GitHub Actions log streaming, and no worktree/submodule ergonomics.
3. **Lack of Linux Official Support:** Leaves Linux developers relying on forks or fragmented tools.

### Core Design Pillars of GitRutero
| Pillar | Meaning in Practice |
| :--- | :--- |
| **Pure Rust, Native Speed** | Zero Electron/Chromium. GPU-rendered UI (`iced 0.13` on `wgpu`), native Rust diffing (`gitrutero-diff`), and async `git` CLI subprocesses for sub-16ms frame times and instant cold starts. |
| **Progressive Disclosure** | Beginners see a clean 3-button workflow (*Simple Mode*); intermediate users get visual graphs & PR reviews (*Flow Mode*); experts unlock interactive rebase, reflog time-travel, worktrees, and virtual branches (*Pro Mode*). |
| **Git Without Fear** | Every destructive or history-rewriting action previews its **visual blast radius** on the graph before execution and is backed by a **Time-Machine Universal Undo** (`Ctrl/Cmd+Z`). |
| **Full GitHub Ecosystem Inside** | PR creation & inline review, stacked PR restacking, live GitHub Actions logs, notification inbox, releases, and issues—no constant alt-tabbing to the browser. |
| **Living, Tactile Animations** | Animations are *functional*, not decorative: staging glides hunks into the commit card, fetching cascades new commits onto the metro graph, and rebasing animates nodes moving cleanly to their new parent. |

---

## 2. Comprehensive Research: All GitHub & Git Applications

To ensure GitRutero embeds every valuable feature from the ecosystem, we researched **16 major Git and GitHub applications** across four categories.

### Category A: Official & GitHub-Centric Tools

| Application | Form Factor & OS | Core Strengths | Gaps / What Users Complain About |
| :--- | :--- | :--- | :--- |
| **GitHub Desktop** | Electron (Win, macOS) | Zero-config GitHub auth, clean Changes/History split, co-author attribution, safe branch switching prompts, beginner-friendly copy. | No commit graph, no interactive rebase, no in-app PR review/commenting, no Actions viewer, no stacked PR UI, no named stashes/selective stash apply, no Linux build. |
| **GitHub CLI (`gh`)** | Terminal CLI (All OS) | Full GitHub lifecycle: `gh pr`, `gh issue`, `gh run` (Actions logs & reruns), `gh release`, `gh stack`, Codespaces, extensions. | Text-only; hard to visualize branch topologies, diffs, or multi-file reviews. |
| **DevHub** | Desktop/Mobile (All OS) | TweetDeck-style multi-column GitHub streams, saved search columns, bot/label filtering, real-time maintainer activity feed. | Doesn't manage local Git repositories, diffs, or commits. |
| **Gitify** | Tray / Menu Bar (All OS) | Lightweight always-on tray icon, instant native OS notifications for PRs/mentions/CI, quick mark-read/unsubscribe, GitHub Enterprise support. | Notifications only; clicking anything bounces you out to a browser. |
| **GitHub Web UI** | Browser | Inline PR reviews & "Suggest a change", CI check annotations, merge queues, Releases, Security/Dependabot alerts, Projects/Issues. | High context-switch cost from local code; slow on huge diffs; disconnected from local working tree & worktrees. |

### Category B: Traditional & High-Speed Desktop Git Clients

| Application | Tech & OS | Core Strengths | Gaps |
| :--- | :--- | :--- | :--- |
| **Fork** | Native Swift/C# (macOS, Win) | Universally praised speed, clean UI, interactive rebase drawer, visual blame, 3-way merge conflict solver, custom commands, one-time price. | **No Linux version**; limited GitHub PR review / Actions integration. |
| **Sublime Merge** | Custom C++ GPU Engine (Win, macOS, Linux) | Unmatched rendering speed on 100k+ commit repos, char-level diff highlighting, keyboard command palette (`Ctrl+P`), JSON customization, built-in 3-way merge. | Utilitarian/sparse aesthetic; steep learning curve for beginners; no GitHub PR/Actions/Notifications hub; paid license. |
| **GitKraken Desktop** | Electron (Win, macOS, Linux) | Gorgeous metro-style commit graph, drag-and-drop merge/rebase, visual conflict editor, Jira/GitHub Issues panels, AI commit messages. | Heavy Electron memory footprint; advanced features locked behind paid subscription. |
| **Tower** | Native (macOS, Win) | Enterprise polish, single-line staging, quick actions (`Cmd+Shift+A`), deep multi-host integrations, undo stack, submodule ergonomics. | Expensive annual subscription; **no Linux version**. |
| **SmartGit** | Java/SWT (Win, macOS, Linux) | Power-user 3-way merge assistant with auto-conflict hints, deep Reflog & dangling commit recovery, SVN/Hg bridge, log graph filtering. | Dated UI feel; commercial license cost. |
| **SourceTree** | Native (Win, macOS) | Free, built-in Git-Flow wizard, Git LFS native controls, hunk/patch staging. | Slow/buggy on large repos; **no Linux version**; cluttered legacy UI. |
| **GitExtensions** | .NET (Win primary) | Shows exact raw CLI command equivalents in real time, shell integration, deep plugin system. | Windows-centric UI; dated visual design. |
| **Gittyup** *(ex-GitAhead)* | C++/Qt (Win, macOS, Linux) | FOSS, blazing-fast semantic commit graph, instant full-text search across diffs and commit messages. | Lacks modern GitHub PR/Actions integration and fluid UX polish. |
| **Gitnuro** | Kotlin/Compose (Win, macOS, Linux) | FOSS, minimalist modern UI, clean drag/context interactive rebase, low footprint. | Younger ecosystem; lacks deep GitHub cloud features. |
| **GitUp** | Native Obj-C (macOS) | **"Time-Machine" Universal Undo** (undo any Git command including hard resets/rebases), live-updating repo topology map, instant working-dir snapshots. | **macOS only**; sparse diff/PR tooling. |

### Category C: Next-Gen Workflow Innovators

| Tool | Innovation | How It Changes Developer Workflows |
| :--- | :--- | :--- |
| **GitButler** | **Virtual Branches** | Work on 3 features simultaneously in *one* working directory; drag-and-drop individual file hunks into parallel virtual lanes without `git checkout` or stashing. Auto-snapshot commits. |
| **Graphite** | **Stacked PRs** | Breaks massive features into small, dependent PR stacks (`A -> B -> C`). Editing PR `A` automatically restacks `B` and `C` and updates their GitHub PR bases & stack comment tables. |
| **Jujutsu (`jj`)** | **DAG-First / Non-Blocking Conflicts** | Treats working copy as an automatic commit; conflicts are stored *inside* commits so rebases never abort halfway—you resolve conflicts cleanly later. Operation log tracks every state transition. |

### Category D: IDE & Terminal Powerhouses

| Tool | Innovation | What We Must Borrow |
| :--- | :--- | :--- |
| **GitLens (VS Code)** | **Contextual Code Intelligence** | Inline line blame, file history timeline, authorship heatmaps, visual Worktree manager, and "Compare Branch A vs Tag B" view. |
| **Lazygit (TUI)** | **Zero-Friction Keyboard Speed** | Single-key staging (`space`), instant hunk splitting, interactive rebase in seconds (`e` edit, `s` squash, `f` fixup, `d` drop, `Ctrl+J/K` move), and discoverable key-hint footer. |

---

## 3. Unified Feature Matrix (Embedding All Competitor Strengths)

GitRutero unifies **100% of the competitive landscape** into cohesive, non-cluttered modules:

### 3.1 Core Local Git & Staging (Surpassing GitHub Desktop + Sublime Merge + Fork)
* **Interactive Staging Workbench:**
  * Stage/unstage **entire files**, **individual hunks**, or **individual lines** (with range-select shift-click).
  * **Hunk Splitting** (inspired by Lazygit): Break a large hunk into smaller logical hunks cleanly.
  * **Word-level & Character-level Diffs** (using pure-Rust `gitrutero-diff`) with line-level color coding.
  * **Side-by-Side & Unified Diff Modes** + whitespace ignore toggle + context-line expander ("Show 10 more lines").
  * **Patch Export / Apply:** Create `.patch` files from working changes or commits and drag-and-drop `.patch` files onto the window to apply.
* **Smart Commit Composer:**
  * Conventional Commits quick-pills (`feat`, `fix`, `refactor`, `docs`, `chore`) + scope autocomplete from repo history.
  * **Co-Author Tagging** (`@username` autocomplete from repo contributors & GitHub org).
  * **Commit Templates & `.gitmessage` support**, plus **Amend**, **Fixup (`--fixup`)**, and **Squash** toggles.
  * **GPG / SSH Commit Signing** indicator badge (Verified / Unverified) with 1-click key setup wizard.
  * **Pre-Commit Secret & Large-File Guardrail:** Warns before committing `.env` secrets, API keys, or >50MB binaries (offers 1-click Git LFS tracking or `.gitignore`).

### 3.2 Visual Topology, History & Search (Surpassing GitKraken + Gittyup + GitLens)
* **60–120 FPS Metro Commit Graph:**
  * Color-coded Bézier branch lanes, clear merge/rebase connectors, tag/PR/CI-status pills directly on commit nodes.
  * **Graph Filtering & Focus Mode:** Filter to current branch, specific author, date range, or "My Branches + Main".
  * **Compare Any Two Refs** (Branch vs Branch, Tag vs Tag, Commit vs Commit) with aggregated file diff + commit delta list.
* **Instant Full-Text & Semantic Search:**
  * Search across **commit messages**, **commit SHAs**, **authors**, **file paths**, and **diff contents (`git -S` / pickaxe)** in milliseconds using a local index.
* **File History & Visual Blame Inspector:**
  * Click any file to scrub through a **timeline slider** of its history (GitLens-style), view **authorship heatmaps**, and inspect line-by-line blame with hover commit cards.

### 3.3 History Surgery & Time-Machine Safety (Surpassing GitUp + Tower + SmartGit)
* **Time-Machine Universal Undo (`Ctrl/Cmd+Z`):**
  * Inspired by **GitUp**: Every repository operation (commit, amend, branch delete, merge, rebase, hard reset, stash pop) writes a lightweight local operation snapshot + tracks Git Reflog. Pressing Undo smoothly reverses the repo *and* working tree safely.
* **Visual Interactive Rebase Canvas:**
  * Drag-and-drop commits to **reorder**; click pills to **Pick / Reword / Edit / Squash / Fixup / Drop**; live conflict prediction badges before running!
* **Visual Reflog & Lost-Commit Recovery:**
  * Dedicated "Rescue Center" displaying dangling commits and recent HEAD movements so nothing is ever truly lost.
* **3-Way Visual Merge & Conflict Lab:**
  * 4-pane or unified 3-way view (**Base | Local (Ours) | Remote (Theirs) | Live Editable Output**).
  * One-click *Accept Ours*, *Accept Theirs*, *Accept Both (Orderable)*, plus full Tree-sitter syntax highlighting and manual editing inside the result pane.
  * **Non-Blocking Conflict Mode (inspired by `jj`):** Option to bookmark a paused rebase/merge in the sidebar and inspect another branch without losing conflict state.

### 3.4 Next-Gen Parallel Workflows (Embedding GitButler + Graphite)
* **Virtual Branches (Parallel Lanes):**
  * Work on multiple independent features in the same working directory simultaneously. Drag-and-drop modified hunks between *Virtual Lane A* and *Virtual Lane B*, then turn either lane into a real Git branch & PR in one click.
* **First-Class Stacked PRs:**
  * Visual dependency tree (`feat/auth-api` -> `feat/auth-ui` -> `feat/auth-tests`).
  * Editing a lower branch triggers **1-Click Cascade Restack** (rebases child branches smoothly, detects conflicts early, and updates GitHub PR base pointers & stack navigation comments automatically).
* **Visual Git Worktrees Manager:**
  * Create, open in IDE, check dirty status, and clean up multiple Git worktrees without leaving the app—ideal for reviewing a PR while keeping your main working tree untouched.

### 3.5 Complete Embedded GitHub Hub (Embedding GitHub Web + `gh` + DevHub + Gitify)
* **In-App Pull Request Workbench:**
  * Browse open/draft/assigned/review-requested PRs.
  * Read PR description, linked issues, reviewers, mergeability, and **perform full inline code reviews** (click any diff line to leave comments, start a review batch, use **"Suggest Change"** blocks, Approve, or Request Changes).
  * **Checkout PR locally** (or spin up a temporary Worktree for zero disruption) in 1 click.
  * Merge options (**Merge Commit**, **Squash & Merge**, **Rebase & Merge**, **Enable Auto-Merge / Merge Queue**).
* **GitHub Actions & CI Live Console:**
  * Real-time workflow run tree (Workflow -> Job -> Step) with live streaming logs, step duration bars, failure line jump-links, **Re-run Failed Jobs**, and **Dispatch Workflow (`workflow_dispatch`)** form UI.
* **Unified Notifications & DevHub Activity Columns:**
  * Built-in **System Tray Icon** (Gitify-style) with unread badge + native OS notifications filtered by *Mentions*, *Review Requests*, *CI Failures*, or *Watched Repos*.
  * Optional **Multi-Column Activity Stream** (DevHub-style) for maintainers tracking issues, PRs, and releases across multiple organizations.
* **Issues, Releases & Submodules/LFS:**
  * Quick-create/triage Issues (`#123` autocomplete in commit messages), draft & publish GitHub Releases with auto-generated changelogs, and manage Git Submodules & Git LFS objects visually.

### 3.6 Interactive Power & Productivity Features (Embedding Lazygit + GitExtensions + VS Code)
* **Global Command Palette (`Ctrl/Cmd+K`):** Execute any Git action, switch repos, checkout branches, search PRs, or jump to files via keyboard.
* **Lazygit Keyboard-First Mode:** Optional single-key bindings (`j/k`, `space`, `c`, `p`, `r`) with a live contextual keymap strip at the bottom.
* **Git Command X-Ray (Learning Bridge):** Expandable footer showing the exact underlying `git` / `gh` CLI commands executed in real time, with "Copy Command" and "Why this works" tooltips.
* **Custom External Commands & Hooks:** Define custom buttons/shortcuts (e.g., `cargo test`, `pnpm lint`, open in Zed/VS Code/Cursor/Neovim/Terminal).

---

## 4. Rust Technology Stack Evaluation

### 4.1 GUI Framework Selection — **DECIDED: `iced 0.13` on `wgpu`** ✅

| Framework | Rendering & Architecture | Cross-OS Support | Animation Fluidity | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **`GPUI` + `gpui-component`** | Hybrid immediate/retained GPU engine (Metal / DX12 / Vulkan), built for Zed. | macOS, Linux, Windows (Windows support least mature). | Best-in-class, but API churns with Zed's internal needs. | Rejected for production risk: unstable API, weakest Windows story at decision time. |
| **`Iced` 0.13** ✅ | Pure Rust Elm-architecture (MVU) over `wgpu`. | Win, macOS, Linux, WASM. | Excellent via subscription-driven tick interpolation; custom `canvas::Program` widgets give full GPU control for charts & graphs. | **CHOSEN & SHIPPED.** Predictable MVU state model keeps the entire 250-message app deterministic; `canvas` feature powers the Metro graph, traffic charts, heatmap, and animated sync bars. |
| **`Slint`** | Proprietary `.slint` DSL + Rust backend. | All + embedded. | Declarative `animate` blocks. | Rejected: dual licensing (GPL/Commercial) and a UI DSL that separates views from Rust generics. |
| **`egui`** | Immediate-mode (`eframe`/`wgpu`). | Everywhere. | Manual per-frame interpolation. | Rejected for flagship consumer UX polish. |

> **How it shipped:** `iced 0.13.1` with the `canvas`, `tokio`, and `wgpu` features. The app is a strict Elm loop — a `Message` enum (~250 variants) → `update()` → `view()` — with two tick cadences (16 ms while animating/syncing, 33 ms static) so idle frames cost zero CPU. Interactive charts (Metro commit graph, traffic area chart, contribution heatmap, animated sync bars) are hand-written `canvas::Program` widgets in `gitrutero-ui/charts.rs`, GPU-rendered via `wgpu`.

### 4.2 Git Engine Strategy — **DECIDED: Async `git` CLI Subprocesses** ✅

No Rust crate (`gix`, `git2`) provided 100% coverage without a C toolchain (`libgit2-sys`) or unstable APIs. The winning strategy is a **thin async wrapper around the system `git` CLI** inside `gitrutero-git`, with the `git2`/`gix` crates explicitly excluded to keep the build pure-Rust and MSYS2-MinGW-only.

| Layer | Tool | Responsibilities |
| :--- | :--- | :--- |
| **All Git Operations** | **System `git` CLI** *(async subprocess via `tokio::process::Command`)* | `status`, `diff`, `log --graph`, `fetch`, `pull`, `push`, `branch`, `checkout`, `switch`, `rebase -i`, `merge`, `stash`, `reflog`, `blame`, `worktree`, `submodule`, `lfs`, `config`, `credential-helper`. |
| **Credential Helper** | **`gitrutero credential-helper`** (this binary) | Registered globally via `git config --global credential.helper "!gitrutero credential-helper"`; resolves tokens from OS keyring for any HTTPS clone/fetch/push. |
| **Pure-Rust Helpers** | **`gitrutero-diff`** (in-crate) | Histogram/Myers diff, word-level spans, hunk split, single-line/single-hunk patch builders, side-by-side alignment, secret scanning — all used by the UI for instant diff rendering without shelling out. |

> **Why not `gix` or `git2`?** `gix` is excellent but its high-level porcelain (rebase, merge, worktree) was incomplete at v0.68; `git2` forces `libgit2-sys` which needs `gcc`/`cl.exe` and defeats the pure-Rust/zero-C-compiler goal. Calling the system `git` (already on every developer's PATH) gives instant 100% compat, all credential helpers, LFS, hooks, SSH agents, and GPG/SSH signing — no re-implementation needed. The overhead is sub-millisecond per call on warm repos.

### 4.3 Actual Workspace Dependencies — **SHIPPED** ✅

The workspace is intentionally minimal. All dependencies are pure-Rust; zero C-compiler requirements. MSYS2 MinGW provides only `dlltool.exe`/`as.exe` for `windows-sys` `raw-dylib` bindings.

| Crate | Purpose | Version (workspace) |
| :--- | :--- | :--- |
| **`iced`** | GPU UI (Elm MVU, `canvas`, `tokio`, `wgpu` features) | `0.13.1` |
| **`tokio`** | Async runtime (API, background sync, subprocess) | `1.54` (full features) |
| **`reqwest`** | HTTP client (GitHub REST, `native-tls`/`schannel`, no `openssl`) | `0.12` |
| **`serde` / `serde_json`** | (De)serialization for store, models, API | `1.0` |
| **`chrono`** | Date/time with `serde` support | `0.4` |
| **`clap`** | CLI argument parsing (`derive` feature) | `4.6` |
| **`dirs`** | Cross-platform config/data directories | `5.0` |
| **`sha2`** | Hashing (ETag keys, token integrity) | `0.10` |
| **`base64`** | Encoding (OAuth, SSH keys) | `0.22` |

> **Intentionally NOT used (kept pure-Rust, zero C):**
> - `gix` / `git2` / `libgit2-sys` → system `git` CLI subprocesses
> - `rusqlite` → JSON store (`store.rs`) with atomic tmp+rename; >14-day analytics in `cached_cloud_repos` (in-memory + persisted)
> - `tree-sitter` → diff rendering uses `gitrutero-diff` word spans; no syntax highlighting yet
> - `keyring` → custom vault via Windows `CredWriteW`/`CredReadW`, macOS `security`, Linux `secret-tool` in `gitrutero-core/vault.rs`
> - `notify` → manual refresh on repo switch; no background file watcher yet
> - `tray-icon` / `notify-rust` → not yet implemented
> - `pulldown-cmark` / `comrak` → PR/issue markdown rendering is plain text for now
> - `octocrab` → hand-rolled `reqwest` client with ETag pagination in `gitrutero-github`
> - `rayon` → not needed; diffing is fast enough single-threaded; sync uses `tokio` semaphore

---

## 5. Modern UI & Visual Design System

To feel unmistakably modern, calm, and intuitive (blending the clarity of **Linear**, **Raycast**, **Zed**, and **GitHub's Primer**):

### 5.1 Design Tokens & Visual Language
* **Surface Hierarchy (Layered Depth without Heavy Shadows):**
  * `bg-canvas` (Window frame / Left Rail): Deep slate `#0D1117` (Dark) / `#F6F8FA` (Light)
  * `bg-surface` (Primary Cards & Graph): `#161B22` (Dark) / `#FFFFFF` (Light)
  * `bg-elevated` (Popovers, Command Palette, Floating Action Pill): `#1F242C` with subtle 1px inner highlight `rgba(255,255,255,0.06)`
  * `border-hairline`: Crisp `1px` structural dividers (`#30363D` Dark / `#D0D7DE` Light)
* **Semantic Accents & Colorblind-Safe Diff Palette:**
  * Primary Action / Active Focus: Electric Indigo-Blue (`#3B82F6` / `#58A6FF`)
  * Added / Staged / Passing CI: Emerald (`#2EA043` with `#2EA04322` line tint)
  * Modified / Rebase / Pending: Amber (`#D29922` with `#D2992222` line tint)
  * Deleted / Conflict / Failed CI: Coral Red (`#F85149` with `#F8514922` line tint)
  * *Accessibility Toggle:* High-contrast & Deuteranopia-safe **Blue / Orange** diff mode (`#3B82F6` added / `#F97316` removed) + gutter `+`/`-`/`~` icons so color is never the sole indicator.
* **Typography:**
  * **UI & Headers:** `Inter` or `Geist Sans` (tabular numerals `tnum` for commit counts, file sizes, timestamps).
  * **Code, Diffs, SHAs, Branch Names:** `JetBrains Mono` or `Geist Mono` with ligatures optional and crisp subpixel rendering.

### 5.2 Complexity Mode Switcher (Progressive Disclosure)
A clean pill toggle in the top-right status bar (or `Ctrl/Cmd+Shift+M`) lets users choose their comfort level without restarting or migrating data:
1. **`Simple` (GitHub Desktop Parity):** Shows *Changes*, *History*, *Branch Picker*, *Sync*, and *Create PR*. Hides rebase canvases, worktrees, and virtual lanes.
2. **`Flow` (Recommended Default):** Unlocks the *Visual Metro Graph*, *In-App PR Review*, *Stacked PR Rail*, *GitHub Actions Console*, and *Notifications Inbox*.
3. **`Pro` (Full Power):** Unlocks *Virtual Branches (GitButler mode)*, *Interactive Rebase Canvas*, *Time-Machine Reflog Rescue*, *Worktree Switcher*, *Submodules/LFS*, and *Command X-Ray*.

---

## 6. GitHub Authentication, User Credentials & Automatic Multi-Repo Sync

A true GitHub Desktop replacement must feel **zero-config** for beginners while eliminating every credential prompt, multi-account mix-up, and manual `git fetch` across dozens of repositories.

### 6.1 Multi-Method GitHub Authentication & Multi-Account Binding

| Auth Method | How It Works | Best For |
| :--- | :--- | :--- |
| **OAuth 2.0 Device Flow** *(Default)* | App displays a short 8-char code (`ABCD-1234`), copies it on 1 click, opens system browser to `github.com/login/device`, and polls cleanly until authorized. | All OSes, headless/Wayland Linux, zero embedded browser needed. |
| **OAuth 2.0 PKCE + Deep Link** | Launches browser auth and catches callback via local `127.0.0.1` loopback listener or `gitrutero://auth/callback` URI scheme. | Instant 1-click browser sign-in without typing codes. |
| **Fine-Grained / Classic PAT** | Paste token with automatic scope validator (`repo`, `read:org`, `workflow`, `notifications`, `admin:public_key`, `admin:ssh_signing_key`). | Restricted corporate environments or custom permission scopes. |
| **GitHub Enterprise Server (GHES)** | Custom host URL (`https://github.mycompany.com`) with custom CA certificate trust support. | Enterprise / self-hosted teams. |

* **Simultaneous Multi-Account Profiles:** Users can stay signed into **Personal**, **Work**, and **GHES** accounts at the same time.
* **Automatic Per-Org / Per-Folder Identity Binding:** Rules such as *"Any repo under `github.com/acme-corp/*` or `~/Work/**` automatically uses Work Account + `work@acme.com`"* prevent accidentally pushing or committing with the wrong email or token.

### 6.2 User Credentials, Git Credential Helper & SSH Lifecycle

GitRutero manages both **GitHub API authentication** and **Git transport authentication (HTTPS & SSH)** seamlessly:

1. **Encrypted OS Keyring Vault (`keyring` crate):**
   * OAuth access/refresh tokens, PATs, and SSH key passphrases are stored exclusively in **Windows Credential Manager**, **macOS Keychain**, or **Linux Secret Service / KWallet**—never in plaintext JSON/TOML config files.
2. **Integrated Git Credential Helper (`gitrutero credential-helper`):**
   * On onboarding (opt-in 1-click), GitRutero registers itself as a Git credential helper (`git config --global credential.helper "!gitrutero credential-helper"`).
   * Whenever Git (inside GitRutero *or* in the user's external terminal/IDE) performs `clone`, `fetch`, or `push` over HTTPS, Git calls the helper, which resolves the matching account from the remote URL (`owner/repo`) and injects the fresh OAuth/PAT token silently from the OS keyring.
3. **1-Click SSH Key Discovery, Generation & Upload:**
   * Scans `~/.ssh` for existing `id_ed25519` / `id_rsa` keys and checks `ssh-agent` (Windows OpenSSH Service, macOS Keychain agent, Linux `ssh-agent`).
   * Offers a **1-Click Generate & Register SSH Key** button: generates an `Ed25519` keypair locally, adds it to the OS SSH agent, and uploads the public key to GitHub via `POST /user/keys`.
4. **Author Identity & 1-Click SSH Commit Signing:**
   * Pulls verified emails from `/user/emails` to auto-configure `user.name` and `user.email` per repo or workspace directory.
   * Supports 1-click **SSH Commit Signing** (`gpg.format = ssh`, `user.signingkey`) and auto-uploads the signing key to GitHub (`/user/ssh_signing_keys`) so commits show the green **Verified** badge immediately.

### 6.3 Automatic Multi-Repo Discovery & Sync Engine

```mermaid
sequenceDiagram
    participant User
    participant UI as Onboarding & Sync Center
    participant Daemon as Auto-Sync Daemon
    participant GitHub as GitHub GraphQL/REST API
    participant Local as Local Git Engine (System git)

    User->>UI: Signs in + selects Workspace Roots (e.g. ~/Projects)
    UI->>GitHub: Fetch accessible repos (Owned, Org, Collaborator) with ETag
    UI->>Local: Scan workspace roots for .git directories & remotes
    Daemon->>UI: Reconcile status (Synced / Cloud-Only / Local-Only / Diverged)
    loop Adaptive Background Cycle
        Daemon->>GitHub: Conditional poll (If-None-Match ETag -> 0 rate cost on 304)
        Daemon->>Local: Bounded parallel `git fetch --prune` (Semaphore = 4)
        Daemon-->>UI: Stream updated ahead/behind badges & PR/CI counts
    end
```

* **3-Way Repository Reconciliation:**
  * **Synced:** Matched by remote URL (`github.com/<owner>/<repo>`) between local folder and GitHub.
  * **Cloud Only (Ready to Clone):** Accessible on GitHub (personal, org, or collaborator) but not yet on disk; shown with a 1-click `[Clone]` or batch `[Clone Selected]` action.
  * **Local Only:** Local `.git` repo with no GitHub remote; offers a 1-click `[Publish to GitHub]` flow (Private/Public, Org selector).
* **Safe-by-Default Auto-Sync Policies (Configurable Globally or Per-Repo):**
  1. **`Fetch Only` *(Safe Default)*:** Periodically runs `git fetch --all --prune` in the background. Updates remote refs, ahead/behind pills (`↓3 ↑1`), PR statuses, and branch divergence warnings without ever modifying local files.
  2. **`Auto Fast-Forward`:** Automatically fast-forwards the checked-out branch *only when* the working tree is completely clean and no rebase/merge conflict is possible. If dirty or diverged, it smoothly falls back to `Fetch Only` and flags the repo.
  3. **`Auto-Clone New Repos` *(Opt-in per Account/Org)*:** Newly created or newly joined GitHub repos are automatically cloned into `<WorkspaceRoot>/<owner>/<repo>` (supports shallow/treeless clone `--filter=blob:none` option for massive monorepos).
* **Bandwidth, Battery & Rate-Limit Guardrails:**
  * **ETag / GraphQL Batching:** Conditional HTTP headers (`If-None-Match`) return `304 Not Modified` with **zero GitHub API rate-limit consumption**.
  * **Bounded Concurrency:** `tokio::sync::Semaphore` caps concurrent fetches/clones (default `4`) to avoid saturating CPU, disk I/O, or VPN links.
  * **Smart Scheduling:** Prioritizes the active/pinned repos first (`every 2 min`), background repos less frequently (`every 15 min`), and throttles automatically on battery/metered networks or pause toggle.

### 6.4 Interactive Auth Onboarding & Multi-Repo Sync Center UI

```text
+---------------------------------------------------------------------------------------------------+
|  REPO SYNC CENTER   [Account: @zaman (Personal) v]  [Workspace: ~/Projects]   [⟳ Sync All Now]    |
|  Filter: [All (42)] [Needs Attention (3)] [Cloud Only (14)] [Auto-Sync On (25)]   [Search repos]  |
+---------------------------------------------------------------------------------------------------+
| REPOSITORY                  | STATE            | BRANCH        | SYNC POLICY      | ACTION        |
|-----------------------------|------------------|---------------|------------------|---------------|
| ● zaman/WFS-gitrutero       | ✓ Synced (12s)   | feat/auth [↑2]| Auto Fast-Fwd ▾  | [Open] [Push] |
| ◐ acme/backend-api          | ⟳ Fetching 64%   | main      [↓4]| Fetch Only    ▾  | [Open]        |
| ▲ acme/design-system        | ! Dirty + Behind | ui/tokens [↓2]| Fetch Only    ▾  | [Review]      |
| ☁ zaman/rust-sandbox        | Cloud Only       | main          | Auto-Clone: Off  | [Clone 1-Click|
| 📁 local/prototype-cli      | Local Only       | main          | Local Only       | [Publish GH]  |
+---------------------------------------------------------------------------------------------------+
| Credential Health: [✓ Keyring Encrypted] [✓ git-credential-helper Active] [✓ Ed25519 SSH Verified]|
+---------------------------------------------------------------------------------------------------+
```

---

## 7. First-Page Account Command Center, Today's Work & Persistent Traffic Analytics

Instead of opening to an empty screen or a single disconnected diff, GitRutero opens to the **Home / Daily Pulse** page—an interactive, animated overview of **your day's engineering work**, **account health**, and **long-term repository traffic & clone analytics** saved permanently beyond GitHub's 14-day window.

### 7.1 Overcoming GitHub's 14-Day Traffic Retention Limit
GitHub's API only retains repository **Views** and **Clones** for the past **14 rolling days**—meaning older spike data disappears forever unless archived. GitRutero solves this automatically:
* **Automatic Daily Snapshot Collector:** On app startup and during `gitrutero-sync` background cycles, GitRutero fetches (using `ETag` conditional headers):
  * `GET /repos/{owner}/{repo}/traffic/views` (daily views & unique visitors)
  * `GET /repos/{owner}/{repo}/traffic/clones` (daily clones & unique cloners)
  * `GET /repos/{owner}/{repo}/traffic/popular/referrers` (top referral sources & counts)
  * `GET /repos/{owner}/{repo}/traffic/popular/paths` (most-visited files/routes)
  * Repo growth & release metrics: stars Δ, forks Δ, release asset download counts, open PR/issue counts, and CI pass rate.
* **Permanent Local JSON Archive (in `StoreData.analytics`):** Every daily UTC bucket `(repo_id, date)` is upserted locally with `MAX()`/latest reconciliation so partial "today" counts stay accurate and **never expire after 14 days**. Users can inspect **7D, 14D, 30D, 90D, 1Y, or All-Time** charts cleanly.
* **Portable Backup & Export:** Export historical analytics to **CSV / JSON**, or optionally mirror encrypted/compressed daily snapshots to a private GitHub Gist or private dot-repo so history stays synced across Windows, macOS, and Linux machines.
* *(Permission Note: GitHub restricts `/traffic/*` endpoints to repositories where the authenticated user has `push` or `admin` access; public/read-only repos gracefully display stars, forks, releases, and commit velocity instead.)*

### 7.2 "Today's Work" Summary & Resume-Flow Cards
At the top of the first page, GitRutero synthesizes **all local + GitHub activity for today** (plus any selectable past day from the heatmap):
* **Daily Engineering Pulse:**
  * Commits authored today across all repos (`14 commits • +642 / -218 lines`)
  * PRs opened, reviewed, or merged today (`2 PRs merged • 3 reviews given`)
  * **Active WIP / Dirty Repos ("Resume Where You Left Off"):** Cards showing repos with uncommitted changes or unpushed commits, with 1-click `[Jump to Changes]` or `[Push ↑2]`.
  * **Attention Queue:** PRs awaiting your review, failed CI runs on your branches, and `@mentions`.
* **1-Click Daily Standup / End-of-Day Report:** Generates a clean, editable Markdown bullet list of today's commits, merged PRs, and open WIP branches—ready to copy to Slack/Teams/Linear.

### 7.3 Interactive & Animated First-Page Layout

```text
+---------------------------------------------------------------------------------------------------+
|  GOOD MORNING, @zaman  •  TODAY'S WORK & ACCOUNT PULSE      [Range: 14D | 30D | 90D | 1Y | All]   |
|  [Account: All Accounts (2) v]   [Last Synced: Just now ⟳]   [📋 Copy Today's Standup Summary]    |
+---------------------------------------------------------------------------------------------------+
|  KPI STRIP (Rolling Odometer Numbers + Sparklines)                                                |
|  [Commits Today: 14 (+4)]  [Views (30D): 18.4K ↑22%]  [Clones (30D): 3,910 ↑15%]  [Stars: 1,248]  |
+---------------------------------------------------------------------------------------------------+
|  TODAY'S WORK & RESUME FLOW                  |  INTERACTIVE TRAFFIC & CLONES TIMELINE             |
|  ▸ WFS-gitrutero (feat/auth) [4 uncommitted] |    Views & Clones (Saved History >14d shaded)      |
|    └ 3 commits today • CI ✓ • [Open Changes] |    ╭──╮      ╭────╮  <-- 14d GitHub cutoff marker  |
|  ▸ acme/api (fix/rate-limit) [↑2 unpushed]   |  ──╯  ╰──╮───╯    ╰──╮  (Hover crosshair = exact   |
|    └ PR #88 awaiting review  • [Open PR]     |         ╰───────────╯   daily views/clones/refs)   |
|  ▸ Pending Reviews (2) • Failed CI (1)       |  Top Referrers: github.com (48%), news.ycombinator |
+----------------------------------------------+----------------------------------------------------+
|  ACTIVITY HEATMAP (Click any day to filter Today's Summary)    |  TOP REPOS BY CLONES & VIEWS     |
|  Mon ■ □ ■ ■ ■ ■ □ ■ ■ ■ ■ ■   (Staggered smooth cell reveal)  |  1. zaman/WFS-gitrutero  1.9K cln|
|  Wed ■ ■ □ ■ ■ ■ ■ □ ■ ■ ■ □   Selected: Dec 6 (14 commits)    |  2. acme/rust-cli        1.1K cln|
+----------------------------------------------------------------+----------------------------------+
```

### 7.4 First-Page Interactive Animations
* **Rolling Odometer KPI Counters:** On launch or range switch (`7D -> 90D`), numeric metrics roll smoothly over `240ms` with tabular numerals (`tnum`) so layout width never jitters.
* **Animated Chart Path & Area Reveal:** Views and Clones curves sweep smoothly left-to-right (`220ms` ease-out); switching time ranges morphs points fluidly and highlights the **14-day GitHub boundary** with a subtle vertical pill (`"Archived locally beyond 14d"`).
* **Crosshair Hover & Linked Highlighting:** Scrubbing the chart crosshair highlights the matching day cell on the Activity Heatmap and updates the side breakdown with exact **Views, Unique Visitors, Clones, Unique Cloners, and Top Referrer**.
* **Staggered Heatmap & Card Entrance:** Activity cells and repo cards cascade cleanly (`12ms` stagger, capped under `200ms`), and clicking any repo card smoothly transitions directly into that repo's `Changes` or `Analytics` view.

---

## 8. Screen-by-Screen Interactive UX & Wireframes

### 8.1 Primary Shell & Spatial Layout

```text
+---------------------------------------------------------------------------------------------------+
| [Repo Switcher v] [Branch: feat/ui-anim v] [Sync: ↓0 ↑2 ⟳]   [@zaman (Personal) v] [Bell (3)] [⚙] |
|                                            [Cmd+K Search...]  [Mode: Flow v]  [Auto-Sync: Active] |
+----+-------------------------+-------------------------------------------------+------------------+
|    | WORKSPACE NAV           |                                                 | CONTEXT INSPECTOR|
| ⌂  | ▸ Home / Daily Pulse ★  |   CENTER DYNAMIC CANVAS                         |                  |
|    | ▸ Changes       (4)     |   (Defaults to Home Pulse on launch; adapts     |  Day Summary /   |
| ☰  |   Virtual Lanes (2)     |    to Diff Workbench, Metro Graph, PR Review,   |  Commit / PR /   |
| ⎇  | ▸ Graph & History       |    3-Way Merge Lab, Sync Center, or Analytics)  |  Traffic Details |
|    | ▸ Branches & Stacks     |                                                 |                  |
| ⇅  | ▸ Pull Requests (5)     |                                                 |  • Checks (4/4)  |
|    | ▸ Actions / CI  (●)     |                                                 |  • Top Referrers |
| ☁  | ▸ Repo Sync Center (42) |                                                 |  • Identity Rule |
| ⚑  | ▸ Stashes (2) & Rescue  |                                                 |                  |
+----+-------------------------+-------------------------------------------------+------------------+
| [⟲ Undo: Amend Commit (Ctrl+Z)]   [X-Ray: git commit --amend --no-edit]   [Synced • 120 FPS]      |
+---------------------------------------------------------------------------------------------------+
```

### 8.2 View 1: Interactive Changes & Hunk Workbench
* **Left Split (Changed Files + Virtual Lanes):**
  * Toggle between **Classic Tree / Flat List** and **Virtual Branch Lanes** (colored drop zones).
  * Checkbox per file for quick full-file staging, *plus* drag handles to drag a file or individual hunk directly onto a Virtual Lane or Stash bucket.
* **Center Split (Interactive Diff Viewer):**
  * Floating **Hunk Action Pill** appears smoothly on hover over each hunk: `[+ Stage Hunk]` `[✂ Split Hunk]` `[↺ Discard Hunk]` `[→ Move to Virtual Lane]`.
  * Line numbers are clickable/draggable to stage exact line ranges (`L42–L47`).
  * Word-level background highlights pinpoint the exact changed variable or token inside a modified line.
* **Bottom-Left / Right Commit Composer:**
  * Conventional commit type chips (`feat`, `fix`, `refactor`) expand smoothly; `@` triggers contributor autocomplete; `Cmd+Enter` triggers the animated Commit Launch.

### 8.3 View 2: Visual Metro Commit Graph & Stacked PR Canvas
* **Interactive Metro Lanes:**
  * Smooth Bézier tracks for `main`, `develop`, and active feature branches.
  * Each commit row displays: `[Graph Node] [Commit Title] [PR #412 Pill] [CI ✓/✗ Dot] [Author Avatar] [Relative Time]`.
* **Direct Manipulation on the Graph:**
  * **Drag Commit A onto Commit B** -> Live magnetic dropzone asks: *"Squash into B"*, *"Fixup into B"*, or *"Reorder before B"*.
  * **Drag Branch Pill onto `main`** -> Live **Blast Radius Preview** animates where commits will land for *Rebase* vs *Merge* vs *Squash* before you confirm.
  * **Stacked PR Rail:** Connected child branches show a vertical stack connector (`1/3`, `2/3`, `3/3`). Editing branch `1/3` highlights downstream branches with a subtle `"Needs Restack (2)"` badge and a single `[Restack All]` button.

### 8.4 View 3: Embedded GitHub PR Review & Actions Console
* **PR Split Workbench:**
  * Left: PR list with instant filter pills (`Needs My Review`, `My PRs`, `Ready to Merge`, `Drafts`).
  * Center: Tabbed **Conversation**, **Files Changed (Unified/Split Diff)**, and **Checks (Actions)**.
  * **Inline Code Review:** Click `+` on any diff line to open an animated inline comment card with Markdown preview and `[Insert Suggestion]` button (pre-filled with that line's code). Queue multiple comments into a single *Pending Review* and submit with `Approve` / `Request Changes` / `Comment`.
* **Live GitHub Actions Console:**
  * Left tree of Jobs & Steps with animated progress spinners and duration bars (`1m 14s`).
  * Right virtualized ANSI-colored log stream with search, `"Jump to First Error"` button, and collapsible log groups.

### 8.5 View 4: 3-Way Merge & Conflict Lab
* Automatically opens when a merge/rebase hits conflicts, displaying a clean progress ring (`2 of 5 conflicts resolved`).
* Top-to-bottom **Next Conflict (`Alt+Down`)** jumper.
* Shows **Incoming (Theirs)** and **Current (Ours)** side-by-side above a live **Tree-sitter-highlighted Result Editor**, with instant 1-click resolution pills (`Accept Current`, `Accept Incoming`, `Accept Both`) that collapse the conflict block cleanly upon click.

### 8.6 View 5: Time-Machine Undo & Blast-Radius Preview
* Pressing `Ctrl/Cmd+Z` (or opening **Rescue Center**) reveals a chronological visual feed of operations (e.g., *"3m ago: Rebased `feat/login` onto `main` (3 commits moved)"*).
* Hovering an entry highlights the exact before/after graph state and modified files; clicking **Restore State** rewinds Git refs and working files cleanly.

---

## 9. Motion & Smooth Animation Choreography (60–120 FPS)

Animations in GitRutero follow two strict rules: **under 220ms** so they never slow down fast typists, and **physically meaningful** so users intuitively grasp what Git is doing. All animations respect OS `prefers-reduced-motion` (falling back to instant 80ms crossfades).

### 9.1 Motion Curves
* **Micro-interactions (hover pills, checkboxes, buttons):** `ease-out-cubic`, `90–120ms`.
* **Panel transitions & drawers (Inspector, Command Palette, Diff switch):** Critical-damped spring (`stiffness: 380, damping: 32`), `160–200ms`.
* **Graph topology mutations (commit launch, rebase restack, fetch cascade):** Staggered spring (`20ms` stagger per node, capped at `180ms` total).

### 9.2 Five Signature Animated Flows

```mermaid
sequenceDiagram
    participant User
    participant DiffView as Changes Workbench
    participant Composer as Commit Composer
    participant Graph as Metro Commit Graph

    User->>DiffView: Clicks "Stage Hunk"
    DiffView-->>Composer: Hunk card smoothly slides & counts up (+12 -4)
    User->>Composer: Presses Cmd+Enter (Commit)
    Composer-->>Graph: Card condenses into glowing node & slots onto active lane
    Graph-->>User: Branch pill glides smoothly up to new HEAD commit
```

1. **Staging Glide & Hunk Collapse:** Staging a hunk animates its header badge from Amber (`Unstaged`) to Emerald (`Staged`), smoothly collapses or transfers it to the Staged section (`140ms`), and updates the `+Added / -Removed` bar proportionally.
2. **Commit Launch to Metro Graph:** Committing morphs the Commit Composer summary into a compact commit node that slides into the top of the current branch lane while pushing older commits down smoothly.
3. **Sync / Fetch / Push Packet Pulse:** The top Sync pill expands smoothly to show real-time object compression & transfer progress (`Receiving 42 objects • 1.2 MB/s`). Newly fetched commits cascade onto remote lanes with a subtle highlight glow that fades over `1.5s`.
4. **Visual Drag-and-Drop Rebase & Squash:** Dragging a commit node lifts it with subtle elevation; target commits magnetically expand a drop halo (`Squash`, `Fixup`, `Reorder`). Dropping smoothly re-routes Bézier branch curves to their new topology.
5. **Command Palette & Toast Micro-Physics:** `Ctrl/Cmd+K` scales in from `0.97 -> 1.0` with backdrop blur (`120ms`); action toasts stack neatly at bottom-right with an undo button and subtle countdown progress hairline.

---

## 10. Signature Interactive & "Git Without Fear" Mechanics

What truly separates GitRutero from every other client is **interactive clarity**:

1. **Interactive "Blast Radius" Dry-Run Previews:**
   * Before executing risky actions (`Reset --hard`, `Force Push`, `Rebase`, `Delete Branch`), hovering or opening the confirmation dialog renders a **ghosted preview directly on the Commit Graph** showing:
     * Green nodes = commits kept/created
     * Amber ghost nodes = commits rewritten with new SHAs
     * Red dotted nodes = commits detached/dropped (with *"Recoverable via Rescue Center"* reassurance)
     * Exact count of uncommitted working-tree files affected.
2. **Interactive Git Command X-Ray (Learning Mode):**
   * An optional live ticker in the bottom status bar translates every GUI click into the exact equivalent `git` or `gh` CLI command (e.g., `git add -p`, `git rebase -i main`, `gh pr review --approve`). Clicking it opens a popover explaining each flag in plain English.
3. **Contextual Hover Cards Everywhere:**
   * Hover any **Commit SHA** -> Instant mini-diff summary + CI status.
   * Hover any **PR `#123` link** -> Instant PR state, author, review badges, and merge status.
   * Hover any **Contributor avatar** -> Author stats, recent commits in this repo, and timezone/GitHub handle.
4. **Smart Dirty-Tree Guardrail:**
   * Trying to checkout another branch with uncommitted changes never throws an ugly CLI error. Instead, a smooth inline bar offers 3 one-click options: **[Bring Changes With Me]**, **[Auto-Stash & Switch]**, or **[Open in New Worktree]**.
5. **Interactive Guided Tours & Repo Onboarding:**
   * First-time repo open shows non-intrusive visual hotspots (dismissible permanently) explaining staging hunks, branches, and PR sync in 30 seconds.

---

## 11. System Architecture & Crate Blueprint

### 11.1 Workspace Crate Structure — **AS BUILT** ✅

```text
gitrutero/
├── Cargo.toml                  # Workspace manifest (7 members, pure-Rust deps only)
└── crates/
    ├── gitrutero-core/         # Domain models (models.rs), atomic JSON store (store.rs), OS vault (vault.rs — custom, no keyring crate)
    ├── gitrutero-git/          # Git engine: async `git` CLI subprocesses + `gitrutero-diff`; credential-helper binary
    ├── gitrutero-diff/         # Pure-Rust diff: Histogram/Myers, word spans, hunk split, side-by-side align, secret scan
    ├── gitrutero-github/       # Hand-rolled `reqwest` REST client with ETag pagination; OAuth Device/PAT/GHES; no octocrab
    ├── gitrutero-sync/         # Bounded-concurrency sync daemon (Semaphore), ETag 304 cache, traffic archival in JSON
    ├── gitrutero-ui/           # `iced 0.13` GPU views (app.rs), canvas charts/graphs (charts.rs), Primer Dark theme (theme.rs)
    └── gitrutero-app/          # Binary entry: CLI (`gitrutero [path]`, `credential-helper`), GUI launcher
```

### 11.2 Threading & Non-Blocking Data Flow — **AS BUILT** ✅

```mermaid
flowchart LR
    UI["Iced UI Thread (60/120 FPS)"] -->|Message / Intents| Bus["Async Action Dispatcher"]
    Sync["Adaptive Auto-Sync Daemon"] -->|Scheduled Fetches & ETag Polls| Bus
    Bus --> GitPool["Tokio Git Worker Pool (git CLI subprocesses)"]
    Bus --> GHPool["Tokio GitHub API Worker (reqwest)"]
    GitPool --> CoreState["Immutable Snapshots + JSON Store"]
    GHPool --> CoreState
    CoreState -->|Reactive Diffs / Events| UI
```

* **Zero UI Blocking:** Git status/graph calculation and GitHub network calls all run off the UI thread — Git via async `tokio::process::Command` subprocesses, GitHub via `tokio` workers on `reqwest`. The UI thread only merges returned deltas and re-renders (Single-Writer Persistence: only the UI actor saves the store).
* **Virtualized Rendering:** Only visible commit rows (approx. 30–50) and visible diff lines (approx. 60–100) are laid out at any frame—allowing **100,000+ commit repos** and **50,000-line diffs** to scroll smoothly. Iced's layout + `canvas` keep GPU frames under budget.
* **Offline-First Cache & Persistent Analytics Store:** PR lists, Actions statuses, avatar thumbnails, and **long-term daily Traffic/Clones/Referrer snapshots** (bypassing GitHub's 14-day retention limit) are persisted in the atomic JSON store (`StoreData.cached_cloud_repos`, `analytics`, `undo_history`). No SQLite; the JSON store with `#[serde(default)]` evolution handles schema growth automatically.

---

## 12. Cross-Platform OS Integration & Packaging

| Capability | Windows | macOS | Linux |
| :--- | :--- | :--- | :--- |
| **GPU Backend** | DirectX 12 / Vulkan | Metal | Vulkan (Wayland & X11) |
| **Window Chrome** | Custom frameless titlebar with native Snap Layouts | Native macOS traffic lights + unified toolbar | CSD / SSD adaptive headerbar |
| **Credential Storage** | Windows Credential Manager (custom `vault.rs` `CredWriteW`) | macOS Keychain (custom `vault.rs` `security`) | Linux Secret Service / KWallet (custom `vault.rs` `secret-tool`) |
| **URI Scheme & CLI** | `gitrutero://` + `gitrutero.exe` in PATH + Explorer context menu | `gitrutero://` + `/usr/local/bin/gitrutero` | `.desktop` URI handler + `gitrutero` CLI |
| **System Tray** | Phase 6 backlog | Phase 6 backlog | Phase 6 backlog |
| **Distribution** | Phase 6 backlog | Phase 6 backlog | Phase 6 backlog |

---

## 13. Phased Delivery Roadmap — **STATUS: Phases 0–5 of the Core Plan DELIVERED** ✅

The original five-phase plan below has been executed with two framework substitutions (iced instead of GPUI, async `git` CLI instead of gix/git2/rusqlite — see §4). Milestones were tracked and gated in `docs/05_CLAUDE_CODE_IMPLEMENTATION_PLAN.md`; every gate (0 warnings, all tests passing, clean release build, `--help` exit 0) is green.

### Phase 0: Foundation, Auth & Credential Vault — **DELIVERED** ✅
* Cargo workspace (7 crates), `iced 0.13` GPU shell with GitHub Primer Dark tokens, `Ctrl/Cmd+K` Command Palette, OS keyring vault (`gitrutero-core/vault.rs`: Windows `CredWriteW`, macOS `security`, Linux `secret-tool`), OAuth Device Flow (auto-polling) + PAT + GHES verification, multi-account store, `gitrutero credential-helper get|store|erase` (globally installable), Ed25519 SSH keygen & upload, SSH commit-signing setup, CLI opener (`gitrutero .`).

### Phase 1: Core Local Git, Auto-Sync Daemon, Home Pulse & Diff Workbench — **DELIVERED** ✅
* `gitrutero-sync` bounded-concurrency sync daemon with ETag 304 cache preservation (CloudOnly repos never vanish) and safe `AutoFastForward`, JSON-store traffic archiver with **>14-day permanent history**, Home / Daily Pulse (today's work, animated KPIs, Views/Clones chart, heatmap, standup export), Sync Center with 8-point profile health check, unified & side-by-side diff viewer (`gitrutero-diff` word spans), file/hunk/line staging, Conventional-Commit composer, animated commit launch bar.

### Phase 2: Visual Metro Graph, Time-Machine Undo & Merge Lab — **DELIVERED** ✅
* GPU Metro Commit Graph (`canvas::Program`, lane assignment, PR/CI badges), Time-Machine Universal Undo (`Ctrl/Cmd+Z`) with command X-Ray records, reflog Rescue view, interactive rebase plan editor (pick/reword/squash/fixup/drop), 3-way Visual Merge Conflict Lab with per-block Ours/Theirs/Both resolution.

### Phase 3: Embedded GitHub Hub (*PRs, Actions, Notifications*) — **DELIVERED** ✅
* Hand-rolled `reqwest` REST client with ETag pagination, PR list + files + patch review, live Actions run/job/step log viewer, Issues & Releases triage, notification inbox, DevHub activity columns.

### Phase 4: Next-Gen Workflows (*Virtual Branches, Stacked PRs, Worktrees*) — **DELIVERED** ✅
* Virtual-lane working-tree tagging (ChangedFile.virtual_lane), stacked-PR rail, worktree manager (create/list/open), submodule listing, blame gutter view, compare-any-two-refs.

### Phase 5: Polish, Extensibility & Multi-OS Release — **DELIVERED** ✅
* Lazygit keyboard-first mode with contextual key-hint strip, Command X-Ray footer (exact `git`/`gh` commands executed), universal multi-source clone (GitHub/GHES/GitLab/Bitbucket/Gitea/Codeberg/Azure/SourceHut/any URL/zip-tarball), interactive onboarding wizard, Apple-style motion system (easing curves, spring animations, overlay transitions), branding assets, and README/docs refresh.

### Phase 6: Backlog (not yet built)
* System tray with unread badge (`tray-icon`), native OS toast notifications, background file watcher (`notify`), markdown rendering for PR/issue bodies (`comrak`), Light & colorblind-safe diff themes, packaging/installers (`.msi`/`.dmg`/AppImage), GraphQL PR review threads, in-app inline comment posting.
