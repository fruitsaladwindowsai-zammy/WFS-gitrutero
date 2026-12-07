# 06 — Features & Usage: Deep Reference Manual

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

> **Scope:** Every user-facing feature in GitRutero, derived from the `Message` enum (`crates/gitrutero-ui/src/app.rs:49-246`), sidebar navigation (`app.rs:2746-2790`), footer key hints (`app.rs:5340-5421`), and specification docs (`docs/01..05`). If a feature isn't implemented in code yet, it is **not** documented here.

---

## 🎬 First Run & Onboarding

**What it is:** A 4-step interactive wizard that runs on first launch (or when `store.json` has no accounts). It guides you through GitHub authentication, SSH + signing setup, workspace selection, and initial sync.

**How to use it in the UI:**
1. Launch `gitrutero` (or `gitrutero [path]`). The **Onboarding Wizard** overlay appears.
2. **Step 1 — Connect GitHub:** Choose *Device Flow (OAuth)* or *Personal Access Token (PAT)* or *GitHub Enterprise (GHES)* URL. For Device Flow: click `[Start Device Flow]` → copy code → open browser → authorize → wait for auto-poll completion. For PAT: paste token → `[Verify]`.
3. **Step 2 — Security & Signing:** Enable OS keyring vault (Windows Credential Manager / macOS Keychain / Linux `libsecret`). Click `[Setup SSH & Signing]` → generates Ed25519 key if missing → uploads public key to GitHub via API → configures `git config --global user.signingkey` + `commit.gpgsign=true` + `gpg.format=ssh`.
4. **Step 3 — Workspace Folders:** Pick one or more root folders (e.g., `~/Projects`, `~/Work`). These become *Workspace Roots* for auto-discovery.
5. **Step 4 — Choose Mode:** Select `Easy` / `Flow` / `Pro` (default `Flow`). Click `[Done]` → app runs initial `TriggerFullSync` → lands on **Home / Daily Pulse**.

**Under the hood / CLI equivalent:**
- `StartDeviceFlow` → `gitrutero-github::start_device_flow()` → polls `GET /login/device/code` + `POST /login/oauth/access_token`
- `SetupSshAndSigning` → `gitrutero_git::generate_or_load_ed25519_key()` + `upload_ssh_key()` + `configure_git_identity_and_signing()`
- `AddWorkspaceRoot` → writes to `StoreData.workspace_roots`
- `TriggerFullSync` → `gitrutero_sync::run_full_sync_cycle()` (fetches repos, traffic, PRs, Actions, notifications)

**Which mode shows it:** All modes (runs once per profile).

---

## 🔐 Accounts & Security

### OAuth Device Flow / PAT / GHES
**What it is:** Three authentication paths for GitHub.com, GitHub Enterprise Server, or any compatible forge. Device Flow uses browser authorization (no secret in app); PAT is a classic token; GHES adds a custom hostname.

**How to use it in the UI:**
1. Top omnibar → Account pill (`@username v`) → `[+ Add Account]` or click existing to switch.
2. Auth Modal → pick **Device Flow** / **PAT** / **GHES**.
3. Device Flow: `[Start Device Flow]` → copy user code → browser → authorize → auto-completes.
4. PAT: paste token (scopes: `repo`, `read:org`, `workflow`, `notifications`, `admin:public_key`, `admin:ssh_signing_key`) → `[Verify]`.
5. GHES: enter hostname (e.g., `github.acme.com`) → then Device Flow or PAT.

**Under the hood / CLI equivalent:**
- Device Flow: `gh auth login --web` (similar flow)
- PAT: `gh auth login --with-token < token.txt`
- GHES: `gh auth login --hostname github.acme.com`

**Which mode shows it:** All modes.

### OS Keyring Vault
**What it is:** Cross-platform secret storage. Windows → Credential Manager (`CredWriteW`/`CredReadW`), macOS → Keychain (`security`), Linux → Secret Service (`libsecret` / `secret-tool`). Stores OAuth tokens, PATs, SSH key passphrases, and git credential helper secrets.

**How to use it in the UI:**
- Automatic on first auth. Status visible in **Sync Center** → health badges: `[✓ OS Keyring Vault]`.
- To reset: Auth Modal → `[Import System Credentials]` (detects existing `git-credential-manager` / `gh` tokens).

**Under the hood / CLI equivalent:**
- `gitrutero_core::CredentialVault::default_vault()` → trait impl per OS
- CLI: `gitrutero credential-helper get|store|erase` speaks Git protocol using the vault

**Which mode shows it:** All modes (background).

### SSH Ed25519 Keygen + Upload
**What it is:** Generates or loads `~/.ssh/id_ed25519` (or `id_ed25519_gitrutero`), uploads public key to GitHub via `POST /user/keys` with title `GitRutero @ <hostname>`.

**How to use it in the UI:**
1. Auth Modal or Sync Center → `[Setup SSH & Signing]`.
2. If no key exists → generates Ed25519 with email from GitHub profile.
3. Uploads to GitHub (or GHES) → shows `[✓ SSH Auth Verified]` in health checklist.

**Under the hood / CLI equivalent:**
- `ssh-keygen -t ed25519 -C "email@domain.com" -f ~/.ssh/id_ed25519`
- `gh ssh-key add ~/.ssh/id_ed25519.pub --title "GitRutero @ hostname"`

**Which mode shows it:** All modes (setup), health checklist visible in Flow/Pro.

### Commit Signing Config
**What it is:** Configures Git for SSH commit signing: `git config --global gpg.format ssh`, `user.signingkey ~/.ssh/id_ed25519.pub`, `commit.gpgsign true`, `tag.gpgsign true`. Verifies public key is registered in GitHub (`GET /user/ssh_signing_keys`).

**How to use it in the UI:**
- Part of `[Setup SSH & Signing]` flow (Step 2 of onboarding or manual trigger).
- Status in Sync Center health: `[✓ Verified Commits Enabled]` or `[1-Click Enable Signing]`.

**Under the hood / CLI equivalent:**
```bash
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
git config --global tag.gpgsign true
gh ssh-key add ~/.ssh/id_ed25519.pub --type signing
```

**Which mode shows it:** Flow / Pro (health checklist), Easy (auto-configured if onboarding run).

---

## 🏠 Home / Daily Pulse

**What it is:** Default launch screen. Shows today's engineering summary (commits, churn, PR velocity, CI health), Resume WIP cards, Attention Queue (reviews, failed CI, mentions), interactive traffic/clones timeline with 14-day GitHub cutoff line, clickable 52-week heatmap, top repos by traffic.

**How to use it in the UI:**
1. Launch app → lands here. Or navigate: Rail → `⌂ Home / Daily Pulse`.
2. Top-right: Time-range picker (`7D | 14D | 30D | 90D | 1Y | All Time`) filters charts.
3. `[📋 Copy Standup]` → copies Markdown standup to clipboard (today's commits, PRs, WIP).
4. Click any heatmap day → Today's Work card updates to show that day's commits per repo.
5. Top Repos list → click repo → opens that repo in Changes/Graph.

**Under the hood / CLI equivalent:**
- `gitrutero_git::read_today_work()` → scans local repos for commits authored today
- `gitrutero_github::collect_traffic()` → `GET /repos/{owner}/{repo}/traffic/views` + `/clones` (14-day window)
- `store.upsert_traffic()` → merges into permanent archive (never prunes >14d)
- Heatmap: `git log --all --format=%at --since=...` across all local repos

**Which mode shows it:**
- **Easy:** Today's Work, 7D/30D traffic overview, heatmap, top repos
- **Flow:** + Full ranges (90D/1Y/All), referrers & paths breakdown, streak pill
- **Pro:** + Language distribution bar, time-of-day histogram, anomaly spike badges, CSV/JSON/standup/brag-doc export buttons

---

## ☰ Changes & Hunks

**What it is:** Interactive diff workbench with three staging modes: Classic (file/hunk), Virtual Lanes (GitButler-style parallel lanes), and single-line staging (Pro). Includes side-by-side diff, word-level highlights, hunk splitting, discard with confirm, secret-scan warning, draft commit, `.patch` export.

**How to use it in the UI:**
1. Rail → `☰ Changes & Hunks`.
2. **Top toggle:** `[Classic Staging]` ↔ `[Virtual Lanes]`.
3. **Classic mode:**
   - Left panel: Staged / Unstaged file groups with checkboxes. Click file → diff in center.
   - Center diff: `[Unified | Side-by-Side]` toggle, `[Ignore Whitespace]`, `[Expand Context]`.
   - Hover hunk → floating toolbar: `[+ Stage Hunk]` / `[✂ Split Hunk]` / `[↺ Discard]` / `[→ Lane]`.
   - Click line number (gutter) → `[+ Stage Line]` (Pro only).
   - File-level: `[Stage File]` / `[Discard File]` (confirm modal).
4. **Virtual Lanes mode (Pro):**
   - Lanes shown as colored drop zones (e.g., `Lane 1: feat/auth-ui` [indigo]).
   - Drag files/hunks between lanes. `[Create Branch & PR]` on any lane.
5. **Bottom Composer:**
   - Conventional commit chips (`feat`, `fix`, `refactor`, `docs`, `chore`).
   - Summary (72-char ring) + Description with `#issue` and `@user` autocomplete.
   - `[✨ Draft Commit]` → analyzes diff → suggests `feat(scope): ...` / `fix(scope): ...`.
   - Pre-commit banner: `✓ No secrets or >50MB binaries detected` (or warning).
   - Author pill (SSH verified) + `[Commit to branch (Cmd+Enter)]` + `[Amend]` toggle.
6. **Export:** `[Export .patch]` → saves `git diff` + `git diff --cached` to file.

**Under the hood / CLI equivalent:**
- File staging: `git add <file>` / `git reset HEAD <file>`
- Hunk staging: `git add -p` (interactive) or `git apply --cached <hunk-patch>`
- Single-line staging: `gitrutero_git::stage_single_line()` → `build_single_line_patch` → `git apply --cached --unidiff-zero -`
- Hunk split: `gitrutero_diff::split_hunk()` → produces two hunks → stage individually
- Discard file: `git checkout -- <file>` (tracked) / `rm <file>` (untracked)
- Discard hunk: `git apply -R <hunk-patch>`
- Diff: `git diff` (unstaged) / `git diff --cached` (staged)
- Side-by-side: `gitrutero_diff::side_by_side_rows()` (pure Rust alignment)
- Secret scan: `gitrutero_diff::scan_diff_for_secrets()` (regex for AWS/GH/Slack tokens, keys, etc.)
- Draft commit: `gitrutero_git::draft_commit_message_from_diff()` (heuristic on file paths + added signatures)
- Export patch: `git diff HEAD > changes.patch` + `git diff --cached >> changes.patch`

**Which mode shows it:**
- **Easy:** File checkboxes, unified diff, Stage All, Commit/Amend/Push, secret guardrail, discard confirm
- **Flow:** + Hunk staging, side-by-side diff, `[✨ Draft Commit]`, named stash quick-save
- **Pro:** + **Single-line staging**, **Split hunk**, **Virtual Lanes** with `[Branch from Lane]`, **`.patch` Export & Apply**, word-level token highlights

---

## ⎇ Graph & Stacks

**What it is:** 120 FPS Metro commit graph (Bézier lanes, merge connectors, tag/branch badges) with Stacked PR rail, instant search (`--grep` + `-S`), compare refs, interactive rebase builder, cherry-pick/revert/tag, blame inspector, stashes panel, submodules/LFS, Git-Flow wizard.

**How to use it in the UI:**
1. Rail → `⎇ Graph & Stacks`.
2. **Top toolbar:** Filter pills `[All Branches]`, `[My Branches + Main]`, `[Stacked PRs]`, author filter. Search bar: `[Message]` / `[Diff -S]` (pickaxe).
3. **Blast-Radius Preview:** Toggle → simulate `[Rebase onto main]` or `[Reset --hard]` visually on graph before executing.
4. **Left rail:** Branch tree (Local, Remotes, Tags) + PR Stack groups (e.g., `Stack: Auth Redesign` → `1/3 feat/auth-core (#410 ✓)` → `2/3 feat/auth-ui (#411 ⟳)`). Downstream branches show `[Needs Restack]` + `[Restack Stack]`.
5. **Center graph:** Drag-and-drop commits → magnetic halo for `Squash` / `Fixup` / `Reorder`. Click commit → selects in right inspector.
6. **Right inspector:** Full message, GPG/SSH signature box, parent SHAs, changed files (click → inline diff).
7. **Context actions (right-click commit or toolbar):**
   - `[Cherry-Pick]` → `git cherry-pick <sha>`
   - `[Revert]` → `git revert <sha>`
   - `[Tag]` → `git tag -a <name> <sha> -m <msg>`
   - `[Compare Refs]` modal → enter `base..head` → shows commits + diff
   - `[Blame]` on file → opens Blame Inspector (file timeline slider)
   - `[Stashes]` panel → `[Save Stash]` (name + include untracked) / `[Apply]` / `[Pop]` / `[Drop]`
   - `[Submodules]` panel → list / update / init
   - `[LFS]` panel → list tracked files / `git lfs pull`
   - `[Git-Flow Wizard]` → `git flow init` / `feature/release/hotfix start|finish`

**Under the hood / CLI equivalent:**
- Graph data: `git log --all --graph --format=...` → parsed into `CommitNode` DAG
- Search: `git log --grep="query"` / `git log -S"query" --pickaxe-all`
- Compare refs: `git log base..head --oneline` + `git diff base..head`
- Interactive rebase: `git rebase -i <onto>` (todo script written via `GIT_SEQUENCE_EDITOR`)
- Cherry-pick: `git cherry-pick <sha>`
- Revert: `git revert <sha>`
- Tag: `git tag -a <tag> <sha> -m <msg>`
- Blame: `git blame -L <start>,<end> <file>` + `git log --follow -p -- <file>` for timeline
- Stashes: `git stash list` / `git stash push -m <name> [-u]` / `git stash apply stash@{n}` / `git stash pop` / `git stash drop`
- Submodules: `git submodule status` / `git submodule update --init --recursive`
- LFS: `git lfs ls-files` / `git lfs pull`
- Git-Flow: `git flow init` / `git flow feature start <name>` etc.

**Which mode shows it:**
- **Flow:** Metro graph, stacked PR rail, search (`--grep`/`-S`), cherry-pick, revert, tag, stashes panel, submodules/LFS, Git-Flow wizard
- **Pro:** + Interactive rebase builder (Pick/Squash/Fixup/Drop, reorder), blast-radius preview, compare refs, blame inspector, file timeline

---

## ⇅ Pull Requests

**What it is:** Full PR lifecycle in-app — browse, checkout locally or in worktree, inline code review with suggestions, merge (merge/squash/rebase/auto).

**How to use it in the UI:**
1. Rail → `⇅ Pull Requests`.
2. Left list: Filter tabs `Needs Review (N)` / `Mine (N)` / `All Open (N)`.
3. Click PR → center workbench opens.
4. **Sticky header:** Title, `#num`, `head -> base`, `[Checkout Locally]` / `[Open in Worktree]`, `[Merge PR ▾]` → `Squash & Merge` / `Rebase & Merge` / `Auto-Merge`.
5. **Sub-tabs:**
   - `Conversation`: timeline, review status, CI checks.
   - `Files Changed (N)`: diff per file. Hover line → `[+]` → inline review card → Markdown + `[Insert Suggestion]` (pre-fills code block) → `[Add to Pending Review]`.
   - `Checks (M/M)`: expandable job/step tree with durations (same as Actions tab).
   - `Commits (K)`: commit list with CI badges.
6. **Finish Review:** Top bar `[Finish Review (X pending) ▾]` → `Approve` / `Comment` / `Request Changes`.

**Under the hood / CLI equivalent:**
- List PRs: `gh pr list --state=open --json number,title,author,headRefName,baseRefName,reviewDecision,statusCheckRollup`
- Checkout: `gh pr checkout <num>` (or `git fetch origin pull/<num>/head:pr-<num> && git checkout pr-<num>`)
- Files: `gh pr diff <num>` / `gh pr view <num> --json files`
- Review: `gh api /repos/{owner}/{repo}/pulls/{num}/reviews --method POST -f body=... -f event=APPROVE|REQUEST_CHANGES|COMMENT -f comments=[{path,line,body}]`
- Merge: `gh pr merge <num> --merge|--squash|--rebase|--auto`
- Suggestions: Inline review comments with `suggestion` markdown blocks (GitHub API `POST /repos/{owner}/{repo}/pulls/{num}/comments`)

**Which mode shows it:**
- **Easy:** Create PR, view PR, merge (default strategy)
- **Flow:** + Inline review with suggestions, merge strategy picker, live CI checks
- **Pro:** + DevHub integration, stacked PR awareness (cascade restack)

---

## ⚡ Actions / CI

**What it is:** Live workflow monitoring — runs list, expandable job/step tree with proportional duration bars, virtualized ANSI log stream, re-run failed jobs, manual workflow dispatch.

**How to use it in the UI:**
1. Rail → `⚡ Actions / CI` (Flow/Pro only).
2. Left: Workflow runs list (filter by branch/workflow). Columns: status icon, trigger, duration.
3. Middle: Job tree (expand `ubuntu-latest` → steps with duration bars).
4. Right: Live log stream (virtualized, ANSI colors). `[Jump to First Error]`, line search, `[Re-run Failed Jobs]`, `[Dispatch Workflow]` (for `workflow_dispatch` inputs).

**Under the hood / CLI equivalent:**
- Runs: `gh api /repos/{owner}/{repo}/actions/runs --paginate`
- Jobs: `gh api /repos/{owner}/{repo}/actions/runs/{run_id}/jobs`
- Logs: `gh api /repos/{owner}/{repo}/actions/jobs/{job_id}/logs` (streamed)
- Re-run: `gh api /repos/{owner}/{repo}/actions/runs/{run_id}/rerun --method POST`
- Dispatch: `gh api /repos/{owner}/{repo}/actions/workflows/{workflow_id}/dispatches --method POST -f ref=main -f inputs='{}'`

**Which mode shows it:** Flow / Pro only.

---

## ☁ Sync Center (Universal Clone + Profile Health)

**What it is:** Unified control plane for multi-account auth, background auto-sync, universal clone from any source, batch org/profile mirror, 8-point profile health checklist with 1-click fixes.

**How to use it in the UI:**
1. Rail → `☁ Repo Sync & Auth`.
2. **Top strip:** Active accounts with health dots (green/amber/red). Badges: `[✓ OS Keyring] [✓ git-credential-helper] [✓ SSH+Signing] [Rate Limit: 4912/5000]`.
3. **Filter bar:** Pills `[All] [Needs Attention] [Cloud Only] [Auto-Sync On]`, Workspace Roots selector, `[⟳ Sync All Now]`.
4. **Repo table:** Columns: Repository, Account Binding, Sync State (`Synced 12s ago`, `⟳ Fetching 64%`, `! Dirty + Behind ↓2`, `☁ Cloud Only`, `📁 Local Only`), Branch & Ahead/Behind, Auto-Sync Policy dropdown (`Fetch Only` | `Auto Fast-Forward` | `Auto-Clone` | `Paused`), Action (`[Open]`, `[Clone 1-Click]`, `[Publish to GitHub]`).
5. **Universal Clone Modal:** `[Download / Clone Any Repo]` → paste URL (`owner/repo`, `https://...`, `git@...`, `ssh://...`, `file://...`, `.zip`, `.tar.gz`) → set Depth (`Full` / `Treeless` / `Shallow 1`), Submodules, LFS, Custom Auth (for private GitLab/Bitbucket/Gitea) → `[Clone]` → live progress bar (`Receiving objects: 64%`).
6. **Batch Org Mirror Tab:** `[Batch Org Mirror]` → enter org/user URL (`https://github.com/tokio-rs`, `https://gitlab.com/freedesktop`) or newline-separated URLs → preview discovered repos → `[Select All Cloud-Only]` → `[Download Selected (N)]` (concurrent, semaphore=4).
7. **Profile Health Checklist:** `[Profile Health Checklist]` → 8 checks with `[⟳ Re-Check Profile]` and per-item `[Fix]`:
   - `token_valid` → `[Re-auth]`
   - `scopes_check` → `[Upgrade Token]`
   - `rate_limit` → auto-backoff
   - `vault_sync` → `[Re-import to Vault]`
   - `git_helper` → `[1-Click Enable]` (runs `install_global_credential_helper`)
   - `ssh_auth` → `[1-Click Setup SSH]`
   - `commit_signing` → `[1-Click Enable Signing]`
   - `org_bindings` → `[Fix Local Config]` (sets `user.email` per repo)

**Under the hood / CLI equivalent:**
- Universal clone: `gitrutero_git::parse_repo_source()` → `build_clone_command()` → `git clone --progress ...` (streamed)
- Archive download: `reqwest::get(url)` → `zip::ZipArchive` / `flate2::read::GzDecoder` + `tar::Archive` → extract → `git init`
- Batch mirror: `gitrutero_github::discover_public_org_or_user_repos()` → paginated `/users/{u}/repos` or `/orgs/{o}/repos` (GitHub) + GitLab `/api/v4/groups/{g}/projects` + Gitea `/api/v1/users/{u}/repos`
- Health checks:
  - `token_valid`: `GET /user` + `/user/emails`
  - `scopes_check`: `X-OAuth-Scopes` header or probe endpoints
  - `rate_limit`: `GET /rate_limit`
  - `vault_sync`: `CredentialVault::load_token()`
  - `git_helper`: `git config --global --get-all credential.helper` contains `gitrutero`
  - `ssh_auth`: `ssh -T -o BatchMode=yes -o ConnectTimeout=5 git@<host>` (exit 1 + "successfully authenticated" = OK)
  - `commit_signing`: `git config --global gpg.format` + `user.signingkey` + `commit.gpgsign` + `GET /user/ssh_signing_keys`
  - `org_bindings`: `git config --local user.email` vs `AccountProfile.email` per repo

**Which mode shows it:**
- **Easy:** Simplified clone modal (1-field URL + destination), basic sync table
- **Flow:** Full universal clone options, health checklist, batch mirror tab
- **Pro:** + Custom auth override, CLI command runner in Pro toolstrip

---

## ⑂ 3-Way Merge Lab

**What it is:** Visual conflict resolver with per-block Ours/Theirs/Both actions. Base diff toggle. Live result editor with syntax highlighting.

**How to use it in the UI:**
1. Triggered automatically on merge/rebase conflict, or Rail → `⑂ 3-Way Merge Lab` (Flow/Pro).
2. Top banner: `Resolving Rebase Conflict: feat/auth onto main` + progress ring (`2 of 3 resolved`) + `[Next Conflict (Alt+↓)]` + `[Abort Rebase]` / `[Continue Rebase ✓]`.
3. Left: Conflicted files list with block counts (`src/auth/oauth.rs (2)`, `Cargo.toml (1)`).
4. Center: Three panes — **Current (Ours)** | **Base** (toggle) | **Incoming (Theirs)**.
5. Per-conflict strip: `[Accept Current]` `[Accept Incoming]` `[Accept Both]` `[Edit Manually]`.
6. Bottom: Full-width live result editor (collapsed resolved blocks with green checkmarks).

**Under the hood / CLI equivalent:**
- Conflict detection: `git status --porcelain` → `UU` entries
- Read markers: `gitrutero_git::read_conflicted_files()` → `parse_conflict_markers()` (extracts `<<<<<<<`, `|||||||`, `=======`, `>>>>>>>` blocks)
- Resolution: `gitrutero_git::apply_conflict_resolutions()` → writes resolved content → `git add <file>`
- Base diff: `git show :1:file` (base), `:2:file` (ours), `:3:file` (theirs)

**Which mode shows it:** Flow / Pro (Pro adds non-blocking conflict bookmarks via `Time-Machine`).

---

## ⟲ Time-Machine & Worktrees

**What it is:** Universal undo log (every Git + GitRutero action with pre-op snapshots) + visual worktree manager for parallel branch directories.

**How to use it in the UI:**
1. Rail → `⟲ Time-Machine & Worktrees` (Pro only).
2. **Tab 1 — Time-Machine Operation Log:**
   - Chronological feed: `"3m ago: Rebased feat/auth onto main"`, `"18m ago: Hard reset src/ui.rs"`, `"1h ago: Deleted branch exp/test"`.
   - Click any entry → preview before/after graph + file diffs → `[Restore This State]` (non-destructive rewind via `reset_to_sha` or reflog).
   - **Dangling Commits** section: unreachable commits from reflog → `[Create Branch Here]`.
3. **Tab 2 — Visual Worktrees Manager:**
   - List: path, branch, dirty status, disk usage.
   - `[+ New Worktree]` → pick branch (existing or new) → destination path → `[Create]`.
   - Actions: `[Open in Editor]` (uses `open_in_editor`), `[Open in Terminal]`, `[Prune Clean]` (removes worktrees with no changes).

**Under the hood / CLI equivalent:**
- Undo history: `store.data.undo_history` (pushed on every mutating operation via `Message::UndoLatest` → `restore_undo`)
- Restore: `gitrutero_git::reset_to_sha(repo, sha)` or `git reflog` parsing
- Dangling commits: `git reflog --all --format="%H %gs"` → filter unreachable
- Worktrees: `git worktree list --porcelain` / `git worktree add <path> <branch>` / `git worktree remove <path>` / `git worktree prune`

**Which mode shows it:** Pro only.

---

## 📊 Profile Analytics

**What it is:** Permanent traffic/clones archive (>14 days), 52-week heatmap, coding rhythm (time-of-day histogram), language distribution, anomaly spikes, CSV/JSON/standup/brag-doc export.

**How to use it in the UI:**
1. **Home / Daily Pulse** (all modes): KPI cards (commits, views, clones, stars), traffic timeline chart with 14-day cutoff line, heatmap, top repos.
2. **Profile Analytics Tab** (Pro only): Rail → `📊 Profile Analytics`.
   - Range picker: `7D | 14D | 30D | 90D | 1Y | All Time`.
   - **Traffic & Clones Timeline:** Dual-series area chart, hover crosshair (date, views, uniques, clones, uniques, top referrer).
   - **Referrers Table:** Historical snapshots persisted per sync (domain, count, uniques).
   - **Popular Paths:** Historical snapshots (path, count, uniques).
   - **Release Downloads:** Aggregated per tag + per asset (`.msi`, `.dmg`, `.AppImage`).
   - **Coding Rhythm:** Time-of-day bar chart (from local `git log --format=%at`), day-of-week heatmap.
   - **Language Distribution:** Stacked color bar (from `GET /repos/{owner}/{repo}/languages`).
   - **Anomaly Spikes:** Badges on days >2.5× rolling median (e.g., `🔥 Dec 5: 3.4× clone spike`).
   - **Exports:** `[Export CSV]` / `[Export JSON]` / `[📋 Copy Standup]` / `[📝 Export Weekly Brag Doc]`.

**Under the hood / CLI equivalent:**
- Traffic collection: `gitrutero_sync::collect_traffic()` → `GET /repos/{owner}/{repo}/traffic/views` + `/clones` + `/popular/referrers` + `/popular/paths`
- Archive merge: `store.upsert_traffic()` — key `(repo, YYYY-MM-DD)`, `.max()` on counts, **never deletes old days**
- Referrer/path history: `BTreeMap<String, Vec<ReferrerStat>>` keyed by week/month
- Heatmap: `git log --all --format=%at --since=...` → aggregate by UTC day
- Time-of-day: `git log --all --format=%at` → histogram `[u32; 24]`
- Languages: `GET /repos/{owner}/{repo}/languages` → sum bytes across repos
- Streak: consecutive days with ≥1 commit (local + GitHub commit activity)
- CSV export: `date,repo,views,unique_visitors,clones,unique_cloners,stars,release_downloads`
- JSON export: full `RepoAnalyticsArchive` bundle
- Standup/Brag Doc: Markdown template with today's/this week's commits, PRs, reviews, CI, traffic deltas

**Which mode shows it:**
- **Easy:** Home summary (today's work, 7D/30D traffic, heatmap, top repos)
- **Flow:** + Full ranges, referrers & paths tables, release downloads, streak pill
- **Pro:** + Language bar, time-of-day histogram, anomaly spikes, CSV/JSON/standup/brag-doc exports

---

## 🐙 GitHub Hub Tabs

**What it is:** Four tabs — **PRs** | **Issues** | **Releases** | **DevHub Stream** (multi-column: My PRs, Review Requests, Mentions, Watched Repos, Releases).

**How to use it in the UI:**
1. Access via: Top omnibar → Notifications bell `🔔` → `[DevHub Stream]` OR Sync Center → GitHub Hub section.
2. **PRs Tab:** List (filter `Open`/`Closed`/`Merged`), `[Create PR]` modal (title, body, base, head, draft), `[Checkout PR]`, `[Merge: Squash|Merge|Rebase]`.
3. **Issues Tab:** List (filter `Open`/`Closed`, labels, assignee), `[Create Issue]` (title, body), click issue → inline comment/mark done.
4. **Releases Tab:** List (tag, name, draft/prerelease, assets with download counts), `[Create Release]` (tag, target, name, body, draft, prerelease, upload assets).
5. **DevHub Stream:** 5 columns — `My PRs`, `Review Requests`, `Mentions`, `Watched Repos`, `Releases`. Each card → `[Open]`, `[Mark Read]`, `[Mute Thread]`. Filter by label/repo/reason.

**Under the hood / CLI equivalent:**
- PRs: `gh pr list`, `gh pr create`, `gh pr checkout`, `gh pr merge`
- Issues: `gh issue list`, `gh issue create`, `gh issue close`
- Releases: `gh release list`, `gh release create`, `gh release download`
- Notifications/DevHub: `gh api /notifications` + `gh api /repos/{owner}/{repo}/releases` + custom aggregation (DevHub is multi-column view of same data)

**Which mode shows it:**
- **Flow:** PRs, Issues, Releases tabs
- **Pro:** + DevHub Stream tab

---

## ⌨️ Keyboard Shortcuts

### Global (All Modes)
| Shortcut | Action | Message |
|:---|:---|:---|
| `Ctrl/Cmd+K` | Open Command Palette | `TogglePalette` |
| `Ctrl/Cmd+I` | Toggle Context Inspector | `ToggleInspector` |
| `Ctrl/Cmd+Z` | Universal Undo | `UndoLatest` |
| `Esc` | Close overlay/modal | (handled by overlay logic) |
| `Ctrl/Cmd+B` | Collapse/expand sidebar | (sidebar toggle) |
| `Ctrl/Cmd+Enter` | Commit (in composer) | `SubmitCommit` |

### Command Palette (`Ctrl/Cmd+K`)
Searches: Pages (Home, Changes, Graph, PRs, Actions, Sync, Merge Lab, Time-Machine), Repositories (fuzzy), Branches, Commits, PRs, Actions, Git Commands. Shows keyboard badges.

### Lazygit Single-Key Mode (Pro Only)
**Toggle:** Footer → `[Lazygit Mode]` or `ToggleLazygitMode` message. Shows key-hint strip when `show_key_hint_strip=true`.

| Key | Action | Message |
|:---|:---|:---|
| `q` | Quit Lazygit mode | `ToggleLazygitMode` |
| `s` | Stage file/hunk | `LazygitKeyPressed('s')` → stages selection |
| `u` | Unstage file/hunk | `LazygitKeyPressed('u')` |
| `c` | Commit | `LazygitKeyPressed('c')` → opens composer / submits |
| `p` | Push | `LazygitKeyPressed('p')` → `PushBranch` |
| `f` | Pull (fetch + fast-forward) | `LazygitKeyPressed('f')` → `PullBranch` |
| `b` | Branch switcher | `LazygitKeyPressed('b')` → branch picker |
| `d` | Discard (with confirm) | `LazygitKeyPressed('d')` → `DiscardFile` / `DiscardHunk` |
| `g` | Go to Graph | `LazygitKeyPressed('g')` → `Navigate(Graph)` |
| `h` | Go to Home | `LazygitKeyPressed('h')` → `Navigate(Home)` |
| `r` | Sync | `LazygitKeyPressed('r')` → `TriggerFullSync` |
| `?` | Toggle key hint strip | `ToggleKeyHintStrip` |

---

## 💻 CLI & Credential Helper

### `gitrutero [PATH]`
Opens the repository at `PATH` (or current directory if omitted) directly in the GUI.

```bash
gitrutero                    # Opens repo in CWD
gitrutero ~/Projects/my-repo # Opens specific repo
gitrutero --help             # Shows CLI help
```

### `gitrutero credential-helper <get|store|erase>`
Implements Git's credential helper protocol (stdin/stdout). Reads attributes (`host=...`, `username=...`, `password=...`) from stdin until blank line, then acts:

| Operation | Behavior |
|:---|:---|
| `get` | Looks up `host` in `store.data.accounts` (active first, then any) → loads token from OS vault (`host:username`) → writes `username=...` + `password=...` to stdout |
| `store` | Reads `host`, `username`, `password` → stores token in OS vault keyed by `host:username` |
| `erase` | Reads `host`, `username` → deletes token from OS vault |

**Install globally (run once):**
```bash
gitrutero credential-helper install
# Or via Sync Center → Profile Health → [1-Click Enable] on git_helper check
```

**What it configures** (from `crates/gitrutero-git/src/lib.rs:1618-1652`):
```bash
# Reads existing helpers
git config --global --get-all credential.helper
# → e.g., "manager", "/usr/bin/git-credential-libsecret"

# Unsets all, prepends gitrutero, re-adds previous
git config --global --unset-all credential.helper
git config --global --add credential.helper "gitrutero credential-helper"
git config --global --add credential.helper "manager"
git config --global --add credential.helper "/usr/bin/git-credential-libsecret"
```

**Result:** `git config --global --get-all credential.helper` shows:
```
gitrutero credential-helper
manager
/usr/bin/git-credential-libsecret
```

Git will try `gitrutero credential-helper get` first, then fall back to system helpers.

---

## 🔧 Troubleshooting

### Windows: MinGW PATH Required
**Problem:** Build fails with `raw-dylib` errors (`dlltool.exe`/`as.exe` not found).
**Fix:** Ensure MSYS2 MinGW64 bin is on `PATH`:
```powershell
$env:PATH = "C:\msys64\mingw64\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;" + $env:PATH
```
Add to PowerShell profile for persistence.

### Credential Helper Not Installed
**Problem:** `git push` prompts for password instead of using GitRutero vault.
**Fix:** Sync Center → `Profile Health Checklist` → `git_helper` check shows `[1-Click Enable]` → click it. Or run:
```bash
gitrutero credential-helper install
```
Verifies: `git config --global --get-all credential.helper` lists `gitrutero credential-helper` first.

### 304/ETag Note — Cloud Repos Disappearing?
**Problem:** After first sync, CloudOnly repos vanish on subsequent syncs.
**Cause:** Bug in sync daemon — not preserving `cached_cloud_repos` on `304 Not Modified`.
**Fix:** Ensure `gitrutero_sync::run_full_sync_cycle()` reuses `store.data.cached_cloud_repos` when GitHub returns 304. This is a **design guarantee** — see `CLAUDE.md:59`.

### `store.json` Location
**Path:** `%LOCALAPPDATA%\gitrutero\store.json` (Windows) / `~/.local/share/gitrutero/store.json` (Linux) / `~/Library/Application Support/gitrutero/store.json` (macOS).
**Code:** `crates/gitrutero-core/src/store.rs:58-63` → `dirs::data_local_dir().join("gitrutero").join("store.json")`.

### Auto-Sync Not Running
**Check:** Sync Center → daemon card shows `○ Paused` → click to toggle `● Active`. Or `store.data.auto_sync_enabled = true`.

### SSH Auth Fails on GHES
**Fix:** Ensure `ssh -T -o BatchMode=yes git@<ghes-host>` works. GHES may use non-standard port → `~/.ssh/config`:
```
Host github.acme.com
  Port 2222
  User git
  IdentityFile ~/.ssh/id_ed25519
```

### Large Repo Clone Hangs
**Use:** Sync Center → Universal Clone → set **Depth = 1** (shallow) or **Treeless = On** (`--filter=blob:none`) for instant clone of massive monorepos.

---

## 📎 Appendix: Message Enum Cross-Reference

Every UI action maps to a `Message` variant in `crates/gitrutero-ui/src/app.rs:49-246`. Key groups:

| Category | Messages |
|:---|:---|
| **Navigation** | `Navigate`, `SetMode`, `SetTimeRange`, `SelectRepo` |
| **Auth & Sync** | `TriggerFullSync`, `FullSyncFinished`, `StartDeviceFlow`, `PollDeviceFlow`, `LoginWithPat`, `AccountVerified`, `SwitchAccount`, `InstallCredentialHelper`, `SetupSshAndSigning` |
| **Changes** | `ToggleStagingView`, `ToggleSplitDiff`, `SelectChangedFile`, `StageFile`, `UnstageFile`, `StageAllFiles`, `StageHunk`, `SplitHunk`, `StageSingleLine`, `CommitSummaryChanged`, `SubmitCommit`, `PushBranch`, `PullBranch`, `DiscardFile`, `DiscardHunk`, `DraftCommitFromDiff`, `ExportWorkingPatch`, `BranchFromLane` |
| **Graph** | `ToggleBlastPreview`, `SelectCommit`, `CreateBranch`, `CheckoutBranch`, `ToggleSearchBar`, `SearchQueryChanged`, `ShowCompareRefsModal`, `CompareRefsChanged`, `ExecuteCompareRefs`, `ShowInteractiveRebaseModal`, `RebaseActionChanged`, `RebaseMoveUp`, `RebaseMoveDown`, `ExecuteInteractiveRebase`, `CherryPickCommit`, `RevertCommit`, `CreateTag`, `ShowBlameInspector`, `ShowStashesPanel`, `StashSave`, `StashApply`, `StashDrop`, `ShowSubmodulesPanel`, `ShowLfsPanel`, `ShowGitFlowWizard` |
| **PRs & Actions** | `SelectPr`, `ReviewCommentChanged`, `InsertSuggestion`, `SubmitPrReview`, `SelectCiRun`, `RefreshGitHubRepoData`, `ShowCreatePrModal`, `PrTitleChanged`, `CreatePr`, `CheckoutPr`, `MergePr`, `ShowIssuesTab`, `IssueFilterChanged`, `CreateIssue`, `ShowReleasesTab`, `CreateRelease`, `ShowDevHubStream` |
| **Merge Lab** | `ResolveConflict`, `ApplyConflictsToDisk` |
| **Time-Machine** | `UndoLatest`, `RestoreUndo`, `NewWorktreeBranchChanged`, `CreateWorktree` |
| **Sync Center** | `ShowUniversalCloneModal`, `CloneSourceChanged`, `CloneDepthChanged`, `CloneOptionsChanged`, `ExecuteUniversalClone`, `ShowBatchOrgMirrorModal`, `OrgMirrorQueryChanged`, `ExecuteBatchOrgMirror`, `ShowProfileHealthChecklist`, `RunProfileHealthCheck`, `FixHealthCheck` |
| **Analytics** | `ShowProfileAnalyticsTab`, `ExportAnalyticsJson`, `ExportAnalyticsCsv`, `GenerateStandupMarkdown`, `GenerateWeeklyBragDoc`, `SelectTrafficDay`, `SelectHeatmapCell` |
| **Lazygit** | `ToggleLazygitMode`, `LazygitKeyPressed`, `ToggleKeyHintStrip` |
| **Utilities** | `CopyStandup`, `CopyXRay`, `ClearToast`, `SyncFilterChanged`, `SyncSearchChanged`, `CycleVirtualLane` |

---

*Generated from source: `app.rs` (Message enum, sidebar, footer), `lib.rs` (gitrutero-git functions), `store.rs` (PersistenceStore), `docs/01..05`. Last updated: 2026-12-06.*