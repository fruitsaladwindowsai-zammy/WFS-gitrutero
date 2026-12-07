# 05 — Claude Code Implementation Plan & Verification Playbook

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

Execute these milestones sequentially. After each milestone, run the verification commands in `CLAUDE.md` and keep `0` compiler warnings and `100%` passing tests.

---

## Milestone 1 — Complete Diff & Local Git Competitor Parity (`gitrutero-diff` + `gitrutero-git`)

### 1.1 `crates/gitrutero-diff/src/lib.rs`
- [x] `build_single_line_patch` & `side_by_side_rows` & `scan_diff_for_secrets` are implemented (verify and add unit tests for single-line added/removed patching, side-by-side row alignment, and secret detection).

### 1.2 `crates/gitrutero-git/src/lib.rs`
Implement and unit-test:
- `stage_single_line(repo_path, file_diff, hunk_idx, line_idx)` using `build_single_line_patch` piped to `git apply --cached --unidiff-zero -`.
- `discard_file(repo_path, file_path, is_untracked)` (`git checkout -- <file>` or `fs::remove_file` for untracked) + `discard_hunk(repo_path, file_diff, hunk_idx)` (`git apply -R`).
- `export_working_patch(repo_path)` (`git diff` + `git diff --cached`) & `apply_patch_text(repo_path, patch)` (`git apply -`).
- `draft_commit_message_from_diff(files, diff)` — inspects file paths & added hunk signatures to generate a smart Conventional Commit draft (`feat(scope): ...` / `fix(scope): ...`).
- `search_commits(repo_path, query, search_diff_contents: bool, limit)` (`git log --grep` or `git log -S`).
- **Stashes:** `list_stashes`, `save_stash(name, include_untracked)`, `apply_stash(index)`, `pop_stash(index)`, `drop_stash(index)`.
- **Reflog & Surgery:** `read_reflog(repo_path, limit)`, `cherry_pick_commit(repo_path, sha)`, `revert_commit(repo_path, sha)`, `create_tag(repo_path, tag, sha, message)`.
- **Blame & Compare:** `read_file_blame(repo_path, file_path)`, `read_file_history(repo_path, file_path)`, `compare_refs(repo_path, base_ref, head_ref)`.
- **Interactive Rebase & Stacked Restack:** `read_rebase_candidates(repo_path, onto_ref)`, `execute_interactive_rebase(repo_path, onto_ref, entries: &[RebaseEntry])` (writes a temporary todo script and runs `git rebase -i` with `GIT_SEQUENCE_EDITOR` pointing to a tiny helper or `gitrutero rebase-sequence`), and `restack_branch_chain(repo_path, stack_branches)`.
- **Worktrees, Submodules, Git-Flow & LFS:** `remove_worktree(repo_path, wt_path)`, `list_submodules(repo_path)`, `update_submodules(repo_path)`, `list_lfs_files(repo_path)`, `git_flow_init(repo_path)`.
- **External Launchers:** `open_in_terminal(path)`, `open_in_file_manager(path)`, `open_in_editor(path, editor_cmd)` (`code`, `zed`, `cursor`, `nvim`).

---

## Milestone 2 — Universal Download From Any Source & Profile Sync Health (`gitrutero-git` + `gitrutero-github` + `gitrutero-sync`)

### 2.1 Universal Source Resolver & Downloader (`gitrutero-git` + `gitrutero-sync`)
- Add `RepoSourceSpec`, `CloneOptions` (`depth`, `treeless`, `recurse_submodules`, `lfs_pull`), and `parse_repo_source(input)` supporting:
  - GitHub / GHES / `owner/repo` shorthand (auto-stripping `/tree/...` or `/blob/...` browser URLs)
  - GitLab (including nested groups), Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, SourceHut, generic `ssh://` / `https://` / `file://` Git URLs
  - `.zip` / `.tar.gz` archive download & extraction via `reqwest`
- Add `clone_with_progress(source, dest, options, progress_tx)` streaming `git clone --progress` percentages to UI.
- Add `discover_public_org_or_user_repos(host, owner)` (GitHub `/users/{u}/repos` & `/orgs/{o}/repos`, plus GitLab `/api/v4/groups/{g}/projects` & Gitea `/api/v1/users/{u}/repos`) for **Batch / Org Mirror Download**.

### 2.2 Profile Sync Health Check (`gitrutero-github` + `gitrutero-git`)
- Implement `ProfileHealthReport` checking all 8 items in [03_MULTI_SOURCE_CLONE_AND_SYNC.md](03_MULTI_SOURCE_CLONE_AND_SYNC.md):
  1. `token_valid` + follower/repo counts
  2. `scopes_check` (`repo`, `read:org`, `workflow`, `notifications`, `admin:public_key`, `admin:ssh_signing_key`)
  3. `rate_limit` (`X-RateLimit-Remaining`, `Limit`, `Reset`)
  4. `vault_sync` (Windows Credential Manager / Keychain / Secret Service)
  5. `git_helper` (`is_credential_helper_installed`)
  6. `ssh_auth` (`ssh -T -o BatchMode=yes git@<host>`)
  7. `commit_signing` (`gpg.format`, `user.signingkey`, `commit.gpgsign`)
  8. `org_bindings` (compare repo `user.email` vs bound `AccountProfile.email`)

---

## Milestone 3 — Full Embedded GitHub Hub & Deep Profile Analytics (`gitrutero-github` + `gitrutero-core` + `gitrutero-sync`)

### 3.1 `crates/gitrutero-github/src/lib.rs`
- Add `fetch_pr_files(host, token, full_name, pr_number) -> Vec<PrFileDiff>`
- Add `create_pull_request(host, token, full_name, title, head, base, body, draft)`
- Add `merge_pull_request(host, token, full_name, pr_number, method: "merge"|"squash"|"rebase")`
- Update `fetch_workflow_runs` + add `fetch_run_jobs(host, token, full_name, run_id) -> Vec<CiJobInfo>` (real steps + durations!) & `rerun_failed_jobs(host, token, full_name, run_id)` & `dispatch_workflow(...)`
- Add `fetch_issues`, `create_issue`, `fetch_releases`, `create_release`
- Add `mark_notification_read(host, token, thread_id)`
- Add `fetch_repo_languages` & `fetch_user_profile_stats` (followers, public/private repo counts, bio)

### 3.2 `crates/gitrutero-core` & `crates/gitrutero-sync` Analytics Expansion
- Add `referrers_history` & `paths_history` & `stars_history` to `RepoAnalyticsArchive` so historical referrers/stars never overwrite/expire.
- Add `compute_profile_analytics(store, repos, range)` computing:
  - Coding time-of-day histogram (`[u32; 24]`) & commit streak days
  - Language distribution percentages across repos
  - Traffic spike anomaly detector (`> 2.5×` rolling median)
  - CSV & JSON exporter + Standup / Weekly Brag-Doc Markdown generator

---

## Milestone 4 — Mode-Aware UI, Smooth Animations & Zero-Clutter Polish (`gitrutero-ui`)

1. **Rename `Simple` -> `Easy` in Top Bar** (`Easy | Flow | Pro`) and enforce exact mode gating from [02_MODES_SIMPLE_FLOW_PRO.md](02_MODES_SIMPLE_FLOW_PRO.md).
2. **Home / Daily Pulse + Profile Analytics Tab:**
   - Add Profile Health badge, Streak pill, Language bar, Time-of-Day coding chart, Top Referrers & Popular Paths, Release download stats, Anomaly spike badges, and `[Export CSV / JSON]`.
3. **Changes & Virtual Lanes (`Pro` Parity):**
   - Render true **2-Column Side-by-Side Diff** using `side_by_side_rows`, word-level token highlights, per-line `[+]` single-line staging buttons, `[↺ Discard]` with confirmation, `[✨ Draft Commit]`, Pre-Commit Secret Warning banner, `[Export .patch]`, and `[Branch from Lane]` in Virtual Lanes.
4. **Graph, Rebase, Stashes, Blame & Compare (`Flow` / `Pro`):**
   - Add Search bar (`Message / Diff -S`), Compare Refs modal/panel, Interactive Rebase builder (`Pick/Squash/Fixup/Drop`, `↑/↓`, `[Execute]`), `[Cherry-Pick]`, `[Revert]`, `[Tag]`, Blame & File Timeline inspector tab, Named Stashes panel, Submodules/LFS panel, and Git-Flow wizard.
5. **Sync Center & Universal Clone Modal:**
   - Add **`[Download / Clone Any Repo]`** modal supporting any Git URL, `owner/repo`, `.zip`/`.tar.gz`, Depth/Submodule/LFS options, live clone `%` bar, and **Batch Org/Profile Mirror** tab.
   - Add **Profile Health Checklist** (`8` checks + 1-click fix buttons).
6. **GitHub Hub (`Pull Requests | Issues | Releases | DevHub Stream`):**
   - Real PR changed files diff, `[Create PR]`, `[Checkout PR]`, `[Merge: Squash/Merge/Rebase]`, Issues list + quick create, Releases + download counts, and DevHub multi-column stream.
7. **Lazygit Keyboard-First Mode (`Pro`):**
   - Toggleable single-key bindings (`j/k`, `Space`, `a`, `l`, `s`, `c`, `p`, `f`, `?`) + discoverable footer key-hint strip.

---

## Milestone 5 — Final Verification Gates

Before finishing any implementation pass, Claude Code MUST verify:
1. `cargo check --offline --workspace --tests` -> `0` errors, `0` warnings.
2. `cargo test --offline --workspace` (with `C:\msys64\mingw64\bin` on `PATH` on Windows) -> all unit & integration tests pass.
3. `cargo build --offline -p gitrutero-app` -> clean binary build.
4. `gitrutero-app.exe --help` exits `0`.
5. No regressions to `Easy` mode simplicity, `304 Not Modified` Cloud Sync persistence, or single-writer `store.json` safety.
