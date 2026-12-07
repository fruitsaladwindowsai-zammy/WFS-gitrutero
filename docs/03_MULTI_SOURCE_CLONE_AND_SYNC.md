# 03 — Profile Sync Health Check & Universal Repository Downloader

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

This specification covers two core user requirements:
1. **"Need to sync check the profile"** — Deep verification of authenticated user profiles, tokens, scopes, SSH keys, commit signing, credential helpers, and org bindings.
2. **"Need to download repositories from any source"** — Universal cloning/downloading from GitHub, GitHub Enterprise, GitLab, Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, generic Git SSH/HTTPS/`file://` URLs, archive URLs (`.zip` / `.tar.gz`), and batch org/profile mirroring.

---

## 1. Profile Sync & Health Check (`ProfileHealthReport`)

### 1.1 What "Sync Check Profile" Must Verify
Whenever the user launches GitRutero, adds/switches an account, or clicks **`[⟳ Sync Check Profile]`** in the Auth Modal or Sync Center, run an async diagnostic pipeline producing a `ProfileHealthReport`:

| Check ID | What Is Checked | Implementation Details | Pass / Warn / Fail UI |
| :--- | :--- | :--- | :--- |
| **`token_valid`** | Token validity & user identity | `GET /user` (or provider equivalent) + `GET /user/emails`; refreshes `username`, `display_name`, verified primary `email`, avatar URL, and `followers` / `public_repos` / `owned_private_repos`. | Green `✓ Token Valid (@user)` or Red `✗ Token Expired — Re-auth` |
| **`scopes_check`** | OAuth / PAT permission scopes | Inspect `X-OAuth-Scopes` header (classic/OAuth) or test endpoint capabilities for fine-grained PAT (`repo`, `read:org`, `workflow`, `notifications`, `admin:public_key`, `admin:ssh_signing_key`). | Green `✓ All 6 Scopes` or Amber `⚠ Missing workflow/admin:public_key` with 1-click `[Upgrade Token]` |
| **`rate_limit`** | API Rate Limit budget | Read `X-RateLimit-Remaining`, `X-RateLimit-Limit`, `X-RateLimit-Reset` on REST calls (or `/rate_limit`). | `4,920 / 5,000 (Resets in 42m)` + auto-backoff if `< 200` |
| **`vault_sync`** | OS Credential Vault status | Confirm token is stored in Windows Credential Manager (`CredReadW`), macOS Keychain, or Linux Secret Service. | `✓ Stored in Windows Credential Manager` |
| **`git_helper`** | Global Git credential helper chain | Check `git config --global --get-all credential.helper` contains `gitrutero credential-helper`. | `✓ Git Helper Active` or `[1-Click Enable]` |
| **`ssh_auth`** | Live SSH handshake with host | Run `ssh -T -o BatchMode=yes -o ConnectTimeout=5 git@<host>` (exit code `1` with `"successfully authenticated"` on GitHub counts as **Verified**!) + list `~/.ssh/*.pub` keys. | `✓ SSH Auth Verified (Ed25519)` or `[1-Click Setup SSH]` |
| **`commit_signing`** | Git commit signing configuration | Check `git config --global gpg.format`, `user.signingkey`, `commit.gpgsign`, and verify public key is registered in `/user/ssh_signing_keys`. | `✓ Verified Commits Enabled` or `[1-Click Enable Signing]` |
| **`org_bindings`** | Multi-account identity safety | Verify `user.name` and `user.email` in active local repos match the bound account profile (prevent pushing work commits with personal email!). | `✓ Identity Match` or Amber `⚠ Email mismatch in acme/api` with `[Fix Local Config]` |

### 1.2 UI Location for Profile Sync Check
- **Top Omnibar Account Pill:** Shows live health dot (`Green` = all healthy, `Amber` = warning e.g. missing SSH/scope, `Red` = expired token).
- **Auth & Profile Health Modal + Sync Center Header:** Dedicated **`Profile Health Checklist`** card showing all 8 checks above with a **`[⟳ Re-Check Profile]`** button and per-item 1-click fix buttons.

---

## 2. Universal Repository Downloader ("Download From Any Source")

GitRutero MUST be able to clone or download repositories from **any Git or archive source**, not just the currently signed-in GitHub account.

### 2.1 Supported Source Formats (`RepoSourceSpec`)

Create a pure-Rust parser `parse_repo_source(input: &str) -> Result<RepoSourceSpec, String>` in `gitrutero-git`:

| Input Format | Parsed Provider | Resolution Strategy |
| :--- | :--- | :--- |
| `owner/repo` | GitHub (default) or active account host | Expands to `https://<host>/owner/repo.git` |
| `https://github.com/owner/repo` (with or without `.git` or `/tree/branch`) | GitHub / GHES | Strips `/tree/...` or `/blob/...` if pasted from browser; extracts optional branch! |
| `git@github.com:owner/repo.git` or `ssh://git@host/path.git` | Any SSH Git Host | Preserves SSH transport; tests/uses configured SSH key |
| `https://gitlab.com/group/subgroup/repo` (or self-hosted GitLab) | GitLab | Supports nested subgroups (`group/sub/repo.git`) |
| `https://bitbucket.org/workspace/repo` | Bitbucket | Standard HTTPS/SSH Git clone |
| `https://codeberg.org/user/repo` or Gitea/Forgejo URLs | Codeberg / Gitea / Forgejo | Standard HTTPS/SSH Git clone + optional Gitea API discovery |
| `https://dev.azure.com/org/project/_git/repo` | Azure DevOps | Standard HTTPS/SSH Git clone |
| `https://git.sr.ht/~user/repo` | SourceHut | Standard HTTPS/SSH Git clone |
| `file:///path/to/bare.git` or `\\server\share\repo.git` | Local / Network Bare Repo | Local `git clone` |
| `https://.../archive.zip` or `.tar.gz` / `.tgz` | Direct Archive Snapshot | Downloads via `reqwest`, unpacks cleanly into destination folder (pure-Rust `zip` / `flate2` + `tar` or OS `tar` fallback), and optionally runs `git init`! |

### 2.2 Clone & Download Options (`CloneOptions`)
1. **Destination Directory:** Auto-suggests `<WorkspaceRoot>/<owner>/<repo>` (or `<WorkspaceRoot>/<repo>`) with `[Browse...]` native folder picker.
2. **Clone Depth / Speed Presets:**
   - `Full History` (default)
   - `Treeless (--filter=blob:none)` — instant clone for massive monorepos!
   - `Shallow (--depth 1)` — fastest download of latest snapshot
3. **Submodules & LFS Toggles:**
   - `[✓] Recurse Submodules (--recurse-submodules)`
   - `[✓] Pull Git LFS Objects (git lfs pull)`
4. **Custom Auth Override (Optional):** For private third-party GitLab/Bitbucket/Gitea URLs, allow entering username + token/password (saved in `CredentialVault` keyed by `host:username` for `gitrutero credential-helper`!).
5. **Live Progress Streaming:** Spawn `git clone --progress ...` reading stderr `\r` progress lines (`Receiving objects: 64%`, `Resolving deltas: 88%`) and streaming real-time progress bars into the Clone Modal & Sync Center row!

### 2.3 Batch / Profile / Organization Mirror Download
In **Sync Center -> `[Download From Any Source]` -> `Batch / Org Mirror` tab**:
- **From Signed-In Account or Org:** Filter by Owner / Org / Visibility (`Public`, `Private`, `Forks`), check `[Select All Cloud-Only]`, and click **`[Download Selected (N)]`** — executes concurrently with `tokio::sync::Semaphore(4)`!
- **From Public Username / Org / GitLab Group URL:** Enter e.g. `https://github.com/tokio-rs` or `https://gitlab.com/freedesktop` or paste a newline-separated list of arbitrary Git URLs -> previews all discovered repos -> 1-click batch clone!
