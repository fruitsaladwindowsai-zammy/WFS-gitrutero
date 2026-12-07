# Configuration, Storage & CLI Reference

## Data Directory & Keyring Paths

By default, **WFS GitRutero** stores local application state inside the OS user local-data directory (`dirs::data_local_dir()/gitrutero/`):

| OS | Default Data Directory |
| :--- | :--- |
| **Windows** | `%LocalAppData%\gitrutero\` (`store.json`, `vault.dat` fallback) |
| **macOS** | `~/Library/Application Support/gitrutero/` |
| **Linux** | `~/.local/share/gitrutero/` |

Files & OS storage locations:
- `store.json` — Atomic persistent state for connected account metadata, workspace scan roots, per-repo sync policies, ETag caches, cached cloud repositories, permanent >14-day analytics archives, undo snapshots, UI complexity mode, and onboarding state (`crates/gitrutero-core/src/store.rs`).
- `store.json.tmp` — Transient atomic write staging file renamed cleanly over `store.json` on save.
- `vault.dat` — Machine-keyed sealed fallback vault used only when an OS native keyring is unavailable.
- **OS Keyring Entries** — Tokens are stored under service prefix `gitrutero.github` keyed by `<host>:<username>` (e.g. `github.com:your-handle`) in:
  - **Windows:** Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`)
  - **macOS:** Keychain (`security`)
  - **Linux:** Secret Service (`secret-tool`)

---

## `store.json` Schema (`StoreData`)

All fields reflect `StoreData` in [`crates/gitrutero-core/src/store.rs`](crates/gitrutero-core/src/store.rs):

| Field | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `accounts` | `AccountProfile[]` | `[]` | Connected GitHub / GHES account profiles (`id`, `username`, `display_name`, `email`, `host`, `auth_kind`, `org_bindings`, `scopes`, `rate_limit_remaining`, `rate_limit_limit`, `ssh_verified`, `signing_enabled`, `active`) |
| `workspace_roots` | `string[]` | `[~/Documents/Projects]` *(or `~/Documents`)* | Local parent directories scanned recursively for `.git` repositories |
| `repo_policies` | `map<string, SyncPolicy>` | `{}` | Per-repo sync policy keyed by `owner/name` |
| `etags` | `map<string, string>` | `{}` | Conditional HTTP `ETag` values per account/endpoint for zero-cost `304 Not Modified` polling |
| `cached_cloud_repos` | `map<string, CloudRepoSummary[]>` | `{}` | Cached cloud repo lists preserved whenever GitHub returns `304 Not Modified` |
| `analytics` | `map<string, RepoAnalyticsArchive>` | `{}` | Permanent local >14-day archive of views, clones, top referrers, popular paths, and daily commit summaries |
| `undo_history` | `UndoRecord[]` | `[]` | Recorded pre-operation commit/branch/reset snapshots for Time-Machine Undo |
| `complexity_mode` | `ComplexityMode` | `"Flow"` *(Rust `Default` = `Easy`, `StoreData::default()` initializes `Flow`)* | Active adaptive UI complexity mode |
| `auto_sync_enabled` | `bool` | `true` | Enables background fetch / traffic archival / safe fast-forward cycles |
| `credential_helper_installed` | `bool` | `false` | Tracks whether global Git credential helper registration succeeded |
| `onboarding_complete` | `bool` | `false` | Controls whether the 4-step Onboarding Wizard opens on startup |

---

## Enums & Mode Values

Defined in [`crates/gitrutero-core/src/models.rs`](crates/gitrutero-core/src/models.rs):

### `ComplexityMode`
| Value | UI Scope |
| :--- | :--- |
| `Easy` | Simplified GitHub Desktop-style experience (Home Pulse, Changes, Sync, basic PR view, zero jargon). |
| `Flow` | Balanced everyday power (adds Metro Graph, Pull Requests review, Actions CI, 3-Way Merge Lab, Stashes, Time-Machine Undo). |
| `Pro` | Unlocks every power feature across all 20 competitors (single-line staging, hunk split, interactive rebase builder, virtual lanes, stacked PRs, blame, ref compare, Lazygit single-key mode, Command X-Ray, Profile Analytics exports). |

### `SyncPolicy`
| Value | Label | Behavior During Background Sync |
| :--- | :--- | :--- |
| `FetchOnly` | `Fetch Only` | Runs `git fetch --prune` without modifying local branches. |
| `AutoFastForward` | `Auto Fast-Fwd` | Fetches and runs `git pull --ff-only` when local working tree is clean. |
| `AutoClone` | `Auto-Clone` | Marks repository for automated cloning into the primary workspace root. |
| `Paused` | `Paused` | Skips automated background sync for this repository. |

### `AuthKind`
- `OAuthDevice` — Browser GitHub OAuth Device Flow (`github.com` or GHES).
- `PersonalAccessToken` — Classic or fine-grained GitHub PAT.
- `EnterprisePat` — Custom host GitHub Enterprise Server (GHES) PAT.

### `TimeRange` & `PageId`
- **`TimeRange`:** `Days7` (`"7D"`), `Days30` (`"30D"`, default), `Days90` (`"90D"`), `Year1` (`"1Y"`), `AllTime` (`"All"`).
- **`PageId`:** `Home` (default), `Changes`, `Graph`, `PullRequests`, `Actions`, `SyncCenter`, `MergeLab`, `TimeMachine`, `ProfileAnalytics`.

---

## CLI & Git Credential Helper

Defined in [`crates/gitrutero-app/src/main.rs`](crates/gitrutero-app/src/main.rs) and [`crates/gitrutero-git/src/lib.rs`](crates/gitrutero-git/src/lib.rs):

```powershell
# Launch the desktop GUI directly on the current directory
gitrutero-app.exe

# Launch GUI focused on a specific repository path
gitrutero-app.exe C:\Users\You\Documents\Projects\my-repo

# Git credential protocol handler (`get`, `store`, `erase` on stdin/stdout)
gitrutero-app.exe credential-helper get
```

### Global `.gitconfig` Credential Helper Registration
Using **Sync Center → Profile Health → `[Install Credential Helper]`** calls `install_global_credential_helper()`, which reads existing `credential.helper` entries, prepends `"<exe_path>" credential-helper`, and re-appends prior helpers (e.g., `manager`) as fallbacks.

> **Tip for manual `.gitconfig` editing:** When configuring external commands containing spaces in `.gitconfig`, Git executes helpers via shell when prefixed with `!` (for example `!"C:/path/to/gitrutero-app.exe" credential-helper`). Leave `manager` registered afterward as fallback if using non-GitRutero remotes.

---

## Windows Build Environment Configuration

On Windows hosts configured with **`stable-x86_64-pc-windows-gnu`**, ensure MSYS2 MinGW64 binutils (`dlltool.exe`, `as.exe`) are on `PATH` for `raw-dylib` crates (`windows-sys`, `chrono`, `libloading`):

```powershell
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH
cargo check --offline --workspace --tests
cargo test --offline --workspace
```

---

## Keyboard Shortcuts Reference

See [`docs/06_FEATURES_AND_USAGE.md#️-keyboard-shortcuts`](docs/06_FEATURES_AND_USAGE.md#️-keyboard-shortcuts) for the full table of Global shortcuts (`Ctrl/Cmd+K` Command Palette, page switches, quick sync), Diff/Staging shortcuts, and **Pro-only** Lazygit Single-Key bindings (`j/k`, `Space`, `a`, `c`, `p`, `f`, `s`, `?`).
