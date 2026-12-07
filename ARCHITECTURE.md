# Architecture Internals

**WFS GitRutero** is engineered around one non-negotiable goal: **deliver a full-featured, 60 FPS GPU-accelerated Git & GitHub workstation in pure Rust without Electron/Chromium RAM bloat, frozen UI threads, or C/C++ build friction (`libgit2`/`OpenSSL` native toolchains).**

> For the complete 13-section product specification and competitor research background, see [`DESIGN_AND_ARCHITECTURE.md`](DESIGN_AND_ARCHITECTURE.md). For page-by-page UI wireframes, see [`UI_LAYOUTS_AND_PAGES.md`](UI_LAYOUTS_AND_PAGES.md).

---

## 1. Non-Blocking Actor + Bounded Async Architecture

```text
  [ gitrutero-ui (`iced 0.13` / `wgpu` + `tiny-skia`) ]  <== Sole owner of PersistentStore::save()
                    │
        Iced Task::perform(async move { ... }, Message::...)
        (Never mutates store.json directly from worker tasks)
                    ▼
  [ Tokio Multi-Thread Runtime (`gitrutero-sync`) ]
       ├── ETag 304 Conditional Fetch  (Preserves cached CloudOnly repos on 304)
       ├── Semaphore-Bounded Git Pull  (Runs `git` CLI subprocesses concurrently)
       ├── GitHub + Multi-Forge REST   (`reqwest` + OS TLS / `schannel`)
       └── Traffic & Clones Archiver   (Merges 14-day snapshots into store.json)
                    ▼
  [ Local OS Surfaces ]
       ├── %LocalAppData%\gitrutero\store.json   (Atomic .tmp -> rename)
       ├── OS Keyring Vault                      (Win CredMgr / macOS Keychain / Secret Service)
       └── gitrutero credential-helper           (Prepending global Git helper)
```

1. **UI Actor Thread (`crates/gitrutero-ui/src/app.rs`):**
   - Owns application state (`store: PersistentStore`, active repository, active complexity mode `Easy`/`Flow`/`Pro`, diff buffers, animation phase).
   - Dispatches network and Git subprocess work asynchronously via `iced::Task::perform` and reconciles returned deltas on the main thread.
2. **Background Sync & API Runtime (`crates/gitrutero-sync`, `crates/gitrutero-github`, `crates/gitrutero-git`):**
   - Clones lightweight read inputs, runs bounded concurrent `tokio` jobs (`Semaphore`), and returns deltas inside `SyncCycleReport`.
   - Zero UI stalls during `git fetch`, multi-source cloning, or paginated GitHub REST calls.

---

## 2. 7-Crate Workspace Isolation

| Crate | Path | Responsibility |
| :--- | :--- | :--- |
| **`gitrutero-core`** | [`crates/gitrutero-core`](crates/gitrutero-core/src/lib.rs) | Domain models (`models.rs`), atomic JSON store (`store.rs`), cross-OS keyring vault (`vault.rs`). |
| **`gitrutero-diff`** | [`crates/gitrutero-diff`](crates/gitrutero-diff/src/lib.rs) | Pure-Rust unified diff parser, word-level spans, hunk splitter, single-line/single-hunk patch builders, side-by-side aligner, pre-commit secret scanner. |
| **`gitrutero-git`** | [`crates/gitrutero-git`](crates/gitrutero-git/src/lib.rs) | Zero-C Git CLI wrapper: workspace scanner, status/diff, file/hunk/line staging, interactive rebase, stashes, worktrees, reflog, blame, compare, submodules/LFS/Git-Flow, universal clone, Ed25519 SSH keygen, `credential-helper`. |
| **`gitrutero-github`** | [`crates/gitrutero-github`](crates/gitrutero-github/src/lib.rs) | Async REST client (`reqwest` + native TLS): OAuth Device Flow auto-poller, PAT/GHES verification, ETag paginated repo discovery, PRs/Reviews/Merge, Actions/Jobs/Logs, Issues, Releases, Notifications, 14-day Traffic/Clones collector, SSH key upload. |
| **`gitrutero-sync`** | [`crates/gitrutero-sync`](crates/gitrutero-sync/src/lib.rs) | Bounded-concurrency sync cycle (`run_full_sync_cycle`), ETag `304 Not Modified` cache preservation, safe fast-forward (`pull_ff_only`), multi-source batch download, permanent traffic archival. |
| **`gitrutero-ui`** | [`crates/gitrutero-ui`](crates/gitrutero-ui/src/lib.rs) | `iced 0.13.1` GPU application (`app.rs`), `canvas::Program` Metro Graph & analytics charts (`charts.rs`), GitHub Primer Dark theme (`theme.rs`). |
| **`gitrutero-app`** | [`crates/gitrutero-app`](crates/gitrutero-app/src/main.rs) | Binary entrypoint handling CLI launch (`gitrutero [PATH]`) and Git credential protocol (`gitrutero credential-helper <get\|store\|erase>`). |

---

## 3. Single-Writer Persistence & ETag `304` Preservation

Two strict architectural invariants prevent data loss and disappearing cloud repositories:

1. **Single-Writer `store.json` (`crates/gitrutero-core/src/store.rs`):**
   - Every write serializes pretty JSON to `%LocalAppData%\gitrutero\store.json.tmp` and atomically renames over `store.json` (`fs::rename`).
   - Background tasks (including `run_full_sync_cycle`) return updated ETags, cloud repo summaries, and traffic deltas inside `SyncCycleReport` rather than calling `store.save()` off-thread, preventing race overwrites on `accounts` or `workspace_roots`.
2. **ETag `304 Not Modified` Cloud Repo Preservation (`crates/gitrutero-sync/src/lib.rs`):**
   - `gitrutero-github` sends `If-None-Match` on `/user/repos`.
   - When GitHub returns `304 Not Modified`, `run_full_sync_cycle` explicitly reuses `store.data.cached_cloud_repos` for that account/host key so `RepoSyncStatus::CloudOnly` repositories never vanish after the initial sync cycle.
3. **Permanent >14-Day Analytics Archival:**
   - GitHub purges view and clone traffic arrays after 14 days. Each sync merges incoming `TrafficDay` buckets by date into `StoreData.analytics[repo]` inside `store.json`, accumulating `30D`, `90D`, `1Y`, and `AllTime` history locally.

---

## 4. Pure-Rust Diff Engine & Pre-Commit Secret Guardrails (`crates/gitrutero-diff`)

- Parses `git diff` unified output in pure Rust with zero `tree-sitter` or C library bindings.
- Computes **word-level inline highlight spans**, **split/unified hunk alignment**, and **synthetic surgical patches** for single-line staging (`StageSingleLine`) and split hunks (`SplitHunk`) piped cleanly to `git apply --cached`.
- Runs pre-commit secret pattern scanning before commit submission to catch accidental API keys or tokens before they touch history.

---

## 5. Zero-C Git CLI Execution & Credential Helper (`crates/gitrutero-git`)

- Rather than linking `libgit2-sys` (which adds C compiler overhead and historically lags behind native Git features like sparse checkout, partial clone filters, worktrees, and OS credential managers), `gitrutero-git` wraps the user's installed `git` binary with structured parsers and porcelain flags.
- Supports **Universal Clone** across GitHub, GHES, GitLab, Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, SourceHut, raw HTTPS/SSH URLs, shallow (`--depth`), and treeless (`--filter=blob:none`) clones.
- Implements Git's native `credential-helper` protocol (`get`, `store`, `erase`) inside [`gitrutero-app`](crates/gitrutero-app/src/main.rs), prepending itself in `~/.gitconfig` while preserving existing system helpers (such as Windows Git Credential Manager) as fallbacks.

---

## 6. Cross-Platform OS Credential Vault (`crates/gitrutero-core/src/vault.rs`)

| Platform | Native Backend | Storage Key Format |
| :--- | :--- | :--- |
| **Windows** | Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`) | `gitrutero.github:<host>:<username>` |
| **macOS** | macOS Keychain (`security add-generic-password`) | Service `gitrutero.github`, account `<host>:<username>` |
| **Linux** | Secret Service (`secret-tool store`) | Attributes `service=gitrutero.github`, `account=<host>:<username>` |
| **Headless / Fallback** | Machine-keyed SHA-256 sealed local vault | `%LocalAppData%\gitrutero\vault.dat` |

---

## 7. Adaptive Complexity UI & Canvas Animations (`crates/gitrutero-ui`)

- Built on **`iced 0.13.1`** (`wgpu` + `tiny-skia` software fallback) using the GitHub Primer Dark visual palette (`theme.rs`).
- Renders custom high-FPS visualizations via `iced::widget::canvas::Program` (`charts.rs`), including Bezier-lane Metro Commit Graphs, Traffic/Clone time-series curves, Commit Heatmaps, and Language breakdowns.
- **Zero Idle CPU When Static:** Animations (`ease_out_cubic`, sync pulses, modal transitions) run smoothly on active transitions and drop subscriptions cleanly when idle.
- **Mode Gating (`ComplexityMode`):** Filters navigation, diff controls, command palette actions, and destructive guardrails progressively across `Easy` (GitHub Desktop simplicity), `Flow` (balanced daily power), and `Pro` (all 20 competitor workflows unlocked, including Lazygit single-key bindings and Command X-Ray). See [`docs/02_MODES_SIMPLE_FLOW_PRO.md`](docs/02_MODES_SIMPLE_FLOW_PRO.md).
