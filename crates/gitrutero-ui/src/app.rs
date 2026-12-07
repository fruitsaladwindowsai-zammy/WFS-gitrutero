use crate::charts::{
    ease_out_cubic, AnimatedBarProgram, HeatmapProgram, MetroGraphProgram, TrafficChartProgram,
};
use crate::theme::{
    app_theme, canvas_box, dark_input, highlight_box, interactive_card_btn, nav_btn, pill_badge,
    pill_btn, primary_btn, secondary_btn, sidebar_style, surface_card, ACCENT_AMBER, ACCENT_BLUE,
    ACCENT_GREEN, ACCENT_PURPLE, ACCENT_RED, ACCENT_RED_DIM, ACCENT_GREEN_DIM, TRANSPARENT,
    BG_SURFACE, BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY,
    overlay_transition, page_transition, toast_slide,
};
use chrono::Utc;
use gitrutero_core::{
    AccountProfile, AuthKind, ChangedFile, CiRunInfo, CommitNode, ComplexityMode,
    ConflictResolution, CloudRepoSummary, CompareRefSummary, CredentialVault, DailyWorkSummary,
    DevHubItem, IssueInfo, MergeConflictFile, NotificationItem, PageId, PersistentStore, PullRequestInfo,
    RebaseEntry, RepoRecord, RepoSyncStatus, SyncPolicy, TimeRange, UndoRecord, WorktreeInfo,
    ProfileHealthReport, RebaseAction, ReleaseInfo, HealthStatus,
};
use gitrutero_git::{StashInfo as GitStashInfo, SubmoduleInfo as GitSubmoduleInfo, LfsFileInfo as GitLfsFileInfo, BlameLine as GitBlameLine};
use gitrutero_core::TrafficDay;
use gitrutero_sync::{compute_profile_analytics, export_analytics_csv, export_analytics_json, generate_standup_markdown, generate_weekly_brag_doc, ProfileAnalytics};
use gitrutero_diff::{split_hunk, DiffLineKind, FileDiff};
use gitrutero_git::{
    apply_conflict_resolutions, capture_head_sha, checkout_branch, checkout_pr, clone_repo, commit_changes,
    configure_git_identity_and_signing, create_and_checkout_branch,
    detect_existing_github_credential, discard_file, discard_hunk,
    export_working_patch, generate_or_load_ed25519_key, inspect_local_repo,
    install_global_credential_helper, is_credential_helper_installed, list_branches,
    list_stashes, list_worktrees, open_url_in_browser, pull_ff_only, push_current,
    read_changed_files, read_commit_graph, read_conflicted_files, read_file_blame,
    read_file_diff, read_today_work, reset_to_sha, run_git,
    scan_workspace_repos, stage_file, stage_hunk, unstage_file,
    cherry_pick_commit, revert_commit, create_tag, list_submodules, list_lfs_files,
    compare_refs, read_rebase_candidates, execute_interactive_rebase, save_stash, apply_stash,
    drop_stash, RepoSourceSpec, CloneOptions,
};
use gitrutero_github::{DeviceFlowPrompt, GitHubClient};
use gitrutero_sync::{
    aggregate_traffic_series, reconcile_repos, run_full_sync_cycle, SyncCycleReport,
};
use iced::keyboard::{self, key::Named, Key, Modifiers};
use iced::widget::{
    button, canvas, checkbox, column, container, horizontal_space, pick_list, row, scrollable, stack, text,
    text_input, vertical_space, Column,
};
use iced::{clipboard, time, Alignment, Background, Border, Color, Element, Font, Length, Subscription, Task, Theme};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Message {
    Tick(std::time::Instant),
    AutoSyncTick,
    KeyPressed(Key, Modifiers),
    Navigate(PageId),
    SetMode(ComplexityMode),
    SetTimeRange(TimeRange),
    SelectRepo(String),
    TogglePalette,
    PaletteQueryChanged(String),
    ToggleAuthModal,
    ToggleNotifDrawer,
    ToggleInspector,
    ToggleAutoSync,
    MarkAllNotifsRead,

    // Sync & Auth
    TriggerFullSync,
    FullSyncFinished(SyncCycleReport),
    SyncPolicyChanged(String, SyncPolicy),
    CloneCloudRepo(String),
    CloneFinished(Result<String, String>),
    AuthHostChanged(String),
    AuthClientIdChanged(String),
    AuthPatChanged(String),
    WorkspaceRootInputChanged(String),
    AddWorkspaceRoot,
    StartDeviceFlow,
    DeviceFlowStarted(Result<DeviceFlowPrompt, String>),
    PollDeviceFlow,
    DeviceFlowPolled(Result<Option<String>, String>),
    DeviceFlowAutoCompleted(Result<String, String>),
    ImportSystemCredentials,
    SystemCredentialDetected(Option<(String, String)>),
    OpenTokenPage,
    SetupSshAndSigning,
    SshSetupFinished(Result<String, String>),
    LoginWithPat,
    AccountVerified(Result<(AccountProfile, String), String>),
    SwitchAccount(String),
    InstallCredentialHelper,

    // Changes & Diff
    ToggleStagingView(bool),
    ToggleSplitDiff(bool),
    SelectChangedFile(String, bool),
    StageFile(String),
    UnstageFile(String),
    StageAllFiles,
    UnstageAllFiles,
    CopyCurrentDiff,
    StageHunk(usize),
    SplitHunk(usize),
    StageSingleLine(usize, usize), // hunk_index, row_index
    CommitSummaryChanged(String),
    CommitDescChanged(String),
    SetCommitPrefix(String),
    ToggleAmend(bool),
    SubmitCommit,
    PushBranch,
    PullBranch,

    // Graph & Branches
    ToggleBlastPreview,
    SelectCommit(String),
    NewBranchChanged(String),
    CreateBranch,
    CheckoutBranch(String),

    // PRs & Actions
    SelectPr(u32),
    ReviewCommentChanged(String),
    InsertSuggestion,
    SubmitPrReview(String),
    PrReviewSubmitted(Result<(), String>),
    SelectCiRun(u64),
    RefreshGitHubRepoData,
    GitHubRepoDataLoaded {
        prs: Vec<PullRequestInfo>,
        runs: Vec<CiRunInfo>,
        notifs: Vec<NotificationItem>,
    },

    // Merge Lab
    ResolveConflict(usize, usize, ConflictResolution),
    ApplyConflictsToDisk(usize),

    // Time-Machine & Worktrees
    UndoLatest,
    RestoreUndo(String),
    NewWorktreeBranchChanged(String),
    CreateWorktree,

    // Utilities
    SelectTrafficDay(String),
    SelectHeatmapCell(usize, u32),
    CycleVirtualLane(String),
    SyncFilterChanged(&'static str),
    SyncSearchChanged(String),
    CopyStandup,
    CopyXRay,
    ClearToast,

    // Milestone 4: Profile Analytics Tab
    ShowProfileAnalyticsTab,
    ExportAnalyticsJson,
    ExportAnalyticsCsv,
    GenerateStandupMarkdown,
    GenerateWeeklyBragDoc,

    // Milestone 4: Changes & Virtual Lanes enhancements
    DiscardFile(String),
    DiscardHunk(usize),
    DraftCommitFromDiff,
    ToggleSecretWarning,
    ExportWorkingPatch,
    BranchFromLane(String),

    // Milestone 4: Graph, Rebase, Stashes, Blame & Compare
    ToggleSearchBar,
    SearchQueryChanged(String),
    ShowCompareRefsModal,
    CompareRefsChanged(String, String), // base_ref, head_ref
    ExecuteCompareRefs,
    ShowInteractiveRebaseModal,
    RebaseActionChanged(usize, RebaseAction),
    RebaseMoveUp(usize),
    RebaseMoveDown(usize),
    ExecuteInteractiveRebase,
    CherryPickCommit(String),
    RevertCommit(String),
    CreateTag(String, String), // tag_name, sha
    ShowBlameInspector(String), // file_path
    ShowStashesPanel,
    StashNameChanged(String),
    StashSave(String), // stash_name
    StashApply(usize),
    StashDrop(usize),
    ShowSubmodulesPanel,
    ShowLfsPanel,
    ShowGitFlowWizard,
    GitFlowAction(String), // action name

    // Milestone 4: Sync Center & Universal Clone Modal
    ShowUniversalCloneModal,
    CloneSourceChanged(String),
    CloneDepthChanged(String),
    CloneOptionsChanged(String, bool), // option_name, value
    ExecuteUniversalClone,
    ShowBatchOrgMirrorModal,
    OrgMirrorQueryChanged(String),
    ExecuteBatchOrgMirror,
    ShowProfileHealthChecklist,
    RunProfileHealthCheck,
    ProfileHealthCheckLoaded(Result<ProfileHealthReport, String>),
    FixHealthCheck(String), // check_name

    // Milestone 4: GitHub Hub tabs
    ShowCreatePrModal,
    PrTitleChanged(String),
    PrBodyChanged(String),
    PrBaseBranchChanged(String),
    PrHeadBranchChanged(String),
    PrDraftChanged(bool),
    CreatePr,
    CheckoutPr(u32),
    MergePr(u32, String), // pr_number, method
    ShowIssuesTab,
    IssueFilterChanged(String),
    CreateIssue(String, String), // title, body
    ShowReleasesTab,
    ReleaseTagChanged(String),
    ReleaseNameChanged(String),
    ReleaseBodyChanged(String),
    ReleaseDraftChanged(bool),
    ReleasePrereleaseChanged(bool),
    CreateRelease,
    ShowDevHubStream,
    DevHubStreamLoaded(Result<Vec<DevHubItem>, String>),

    // Milestone 4: GitHub Hub tabs - async result handlers
    PrCreated(Result<PullRequestInfo, String>),
    PrMerged(Result<(), String>),
    IssuesLoaded(Result<Vec<IssueInfo>, String>),
    IssueCreated(Result<IssueInfo, String>),
    ReleasesLoaded(Result<Vec<ReleaseInfo>, String>),
    ReleaseCreated(Result<ReleaseInfo, String>),

    // Milestone 4: Sync Center - async result handlers
    UniversalCloneFinished(Result<String, String>),
    BatchOrgMirrorLoaded(Result<gitrutero_github::ConditionalRepos, String>),

    // Milestone 4: Lazygit Keyboard-First Mode
    ToggleLazygitMode,
    LazygitKeyPressed(char),
    ToggleKeyHintStrip,

    // First-run Onboarding Wizard
    OnboardingNext,
    OnboardingBack,
    OnboardingSkip,
    OnboardingRepoPathInput(String),
    OnboardingPickMode(ComplexityMode),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum OnboardingStep {
    Welcome,
    Connect,
    Workspace,
    Modes,
    Done,
}

pub struct GitRuteroApp {
    store: PersistentStore,
    vault: CredentialVault,
    github: GitHubClient,

    page: PageId,
    mode: ComplexityMode,
    time_range: TimeRange,
    anim_progress: f32,
    anim_clock: f32,
    selected_traffic_day: Option<String>,
    selected_heatmap_cell: Option<(usize, u32)>,
    sync_filter: &'static str,
    sync_search: String,

    repos: Vec<RepoRecord>,
    active_repo_path: Option<PathBuf>,
    active_repo_name: String,
    active_branch: String,
    branches: Vec<String>,

    changed_files: Vec<ChangedFile>,
    selected_file: Option<(String, bool)>,
    current_diff: Option<FileDiff>,
    virtual_lanes_mode: bool,
    split_diff_mode: bool,
    commit_summary: String,
    commit_desc: String,
    amend_commit: bool,

    commits: Vec<CommitNode>,
    selected_commit_sha: Option<String>,
    blast_preview: bool,
    new_branch_name: String,

    prs: Vec<PullRequestInfo>,
    selected_pr: Option<u32>,
    review_comment: String,
    ci_runs: Vec<CiRunInfo>,
    selected_ci_run: Option<u64>,
    notifications: Vec<NotificationItem>,

    conflicts: Vec<MergeConflictFile>,
    worktrees: Vec<WorktreeInfo>,
    new_worktree_branch: String,
    daily_work: DailyWorkSummary,

    // Overlays & inputs
    show_palette: bool,
    palette_query: String,
    show_auth_modal: bool,
    show_notif_drawer: bool,
    show_inspector: bool,
    syncing: bool,

    auth_host: String,
    auth_client_id: String,
    auth_pat: String,
    workspace_root_input: String,
    device_prompt: Option<DeviceFlowPrompt>,
    auth_status: String,

    command_xray: String,
    toast: Option<String>,
    toast_ttl: f32,

    // Milestone 4: Profile Analytics Tab
    show_profile_analytics_tab: bool,
    profile_analytics: Option<ProfileAnalytics>,

    // Milestone 4: Changes & Virtual Lanes
    show_secret_warning: bool,
    #[allow(dead_code)]
    secret_warnings: Vec<String>,

    // Milestone 4: Graph, Rebase, Stashes, Blame & Compare
    show_search_bar: bool,
    search_query: String,
    show_compare_refs_modal: bool,
    compare_base_ref: String,
    compare_head_ref: String,
    compare_result: Option<CompareRefSummary>,
    show_interactive_rebase_modal: bool,
    rebase_entries: Vec<RebaseEntry>,
    rebase_onto_ref: String,
    show_blame_inspector: bool,
    blame_file_path: String,
    blame_lines: Vec<GitBlameLine>,
    show_stashes_panel: bool,
    stash_entries: Vec<GitStashInfo>,
    stash_name_input: String,
    show_submodules_panel: bool,
    submodules: Vec<GitSubmoduleInfo>,
    show_lfs_panel: bool,
    lfs_files: Vec<GitLfsFileInfo>,
    show_gitflow_wizard: bool,
    gitflow_step: usize,

    // Milestone 4: Sync Center & Universal Clone Modal
    show_universal_clone_modal: bool,
    clone_source_input: String,
    clone_depth_input: String,
    clone_recurse_submodules: bool,
    clone_lfs_pull: bool,
    clone_progress: Option<f32>,
    show_batch_org_mirror_modal: bool,
    org_mirror_query: String,
    org_mirror_repos: Vec<CloudRepoSummary>,
    show_profile_health_checklist: bool,
    profile_health: Option<ProfileHealthReport>,

    // Milestone 4: GitHub Hub tabs
    show_create_pr_modal: bool,
    pr_title: String,
    pr_body: String,
    pr_base_branch: String,
    pr_head_branch: String,
    pr_draft: bool,
    show_issues_tab: bool,
    issue_filter: String,
    issue_title: String,
    issue_body: String,
    issues: Vec<IssueInfo>,
    show_releases_tab: bool,
    release_tag: String,
    release_name: String,
    release_body: String,
    release_draft: bool,
    release_prerelease: bool,
    releases: Vec<ReleaseInfo>,
    show_devhub_stream: bool,
    devhub_items: Vec<DevHubItem>,

    // Milestone 4: Lazygit Keyboard-First Mode
    lazygit_mode: bool,
    show_key_hint_strip: bool,

    // Onboarding Wizard
    onboarding_step: OnboardingStep,
    onboarding_dismissed: bool,
    onboarding_repo_path: String,
    onboarding_picked_mode: ComplexityMode,
}

impl GitRuteroApp {
    pub fn new(initial_repo: Option<PathBuf>) -> (Self, Task<Message>) {
        let mut store = PersistentStore::load_default();
        let vault = CredentialVault::default_vault();

        if let Some(ref p) = initial_repo {
            let p_str = p.to_string_lossy().to_string();
            if p.join(".git").exists() && !store.data.workspace_roots.contains(&p_str) {
                store.data.workspace_roots.push(p_str);
                let _ = store.save();
            }
        }

        let mut repos = scan_workspace_repos(&store.data.workspace_roots, &store.data.repo_policies);
        if let Some(ref p) = initial_repo {
            if p.join(".git").exists()
                && !repos
                    .iter()
                    .any(|r| r.local_path.as_deref() == Some(&p.to_string_lossy()))
            {
                if let Ok(rec) = inspect_local_repo(p, &store.data.repo_policies) {
                    repos.insert(0, rec);
                }
            }
        }

        let active_repo = initial_repo
            .filter(|p| p.join(".git").exists())
            .or_else(|| {
                repos
                    .iter()
                    .find_map(|r| r.local_path.as_ref().map(PathBuf::from))
            });

        let active_name = repos
            .iter()
            .find(|r| r.local_path.as_deref() == active_repo.as_ref().map(|p| p.to_string_lossy()).as_deref())
            .map(|r| r.full_name.clone())
            .unwrap_or_else(|| "No local repo selected".into());

        let mode = store.data.complexity_mode;
        let daily_work = read_today_work(&repos);

        store.data.credential_helper_installed = is_credential_helper_installed();
        let has_account = store.active_account().is_some();
        let cached_cloud = store
            .active_account()
            .and_then(|a| store.data.cached_cloud_repos.get(&a.host))
            .cloned()
            .unwrap_or_default();
        if !cached_cloud.is_empty() {
            repos = reconcile_repos(repos, &cached_cloud, &store.data.repo_policies);
        }

        let mut app = Self {
            store,
            vault,
            github: GitHubClient::new(),
            page: PageId::Home,
            mode,
            time_range: TimeRange::Days30,
            anim_progress: 0.02,
            anim_clock: 0.0,
            selected_traffic_day: None,
            selected_heatmap_cell: None,
            sync_filter: "all",
            sync_search: String::new(),
            repos,
            active_repo_path: active_repo,
            active_repo_name: active_name,
            active_branch: "main".into(),
            branches: Vec::new(),
            changed_files: Vec::new(),
            selected_file: None,
            current_diff: None,
            virtual_lanes_mode: false,
            split_diff_mode: false,
            commit_summary: String::new(),
            commit_desc: String::new(),
            amend_commit: false,
            commits: Vec::new(),
            selected_commit_sha: None,
            blast_preview: false,
            new_branch_name: String::new(),
            prs: Vec::new(),
            selected_pr: None,
            review_comment: String::new(),
            ci_runs: Vec::new(),
            selected_ci_run: None,
            notifications: Vec::new(),
            conflicts: Vec::new(),
            worktrees: Vec::new(),
            new_worktree_branch: String::new(),
            daily_work,
            show_palette: false,
            palette_query: String::new(),
            show_auth_modal: false,
            show_notif_drawer: false,
            show_inspector: false,
            syncing: false,
            auth_host: "github.com".into(),
            auth_client_id: "178c6fc778ccc68e1d6a".into(),
            auth_pat: String::new(),
            workspace_root_input: String::new(),
            device_prompt: None,
            auth_status: String::new(),
            command_xray: "git status --porcelain=v2 --branch".into(),
            toast: None,
            toast_ttl: 0.0,
            // Milestone 4: Profile Analytics Tab
            show_profile_analytics_tab: false,
            profile_analytics: None,
            // Milestone 4: Changes & Virtual Lanes
            show_secret_warning: false,
            secret_warnings: Vec::new(),
            // Milestone 4: Graph, Rebase, Stashes, Blame & Compare
            show_search_bar: false,
            search_query: String::new(),
            show_compare_refs_modal: false,
            compare_base_ref: String::new(),
            compare_head_ref: String::new(),
            compare_result: None,
            show_interactive_rebase_modal: false,
            rebase_entries: Vec::new(),
            rebase_onto_ref: String::new(),
            show_blame_inspector: false,
            blame_file_path: String::new(),
            blame_lines: Vec::new(),
            show_stashes_panel: false,
            stash_entries: Vec::new(),
            stash_name_input: String::new(),
            show_submodules_panel: false,
            submodules: Vec::new(),
            show_lfs_panel: false,
            lfs_files: Vec::new(),
            show_gitflow_wizard: false,
            gitflow_step: 0,
            // Milestone 4: Sync Center & Universal Clone Modal
            show_universal_clone_modal: false,
            clone_source_input: String::new(),
            clone_depth_input: "1".into(),
            clone_recurse_submodules: false,
            clone_lfs_pull: false,
            clone_progress: None,
            show_batch_org_mirror_modal: false,
            org_mirror_query: String::new(),
            org_mirror_repos: Vec::new(),
            show_profile_health_checklist: false,
            profile_health: None,
            // Milestone 4: GitHub Hub tabs
            show_create_pr_modal: false,
            pr_title: String::new(),
            pr_body: String::new(),
            pr_base_branch: "main".into(),
            pr_head_branch: String::new(),
            pr_draft: false,
            show_issues_tab: false,
            issue_filter: String::new(),
            issue_title: String::new(),
            issue_body: String::new(),
            issues: Vec::new(),
            show_releases_tab: false,
            release_tag: String::new(),
            release_name: String::new(),
            release_body: String::new(),
            release_draft: false,
            release_prerelease: false,
            releases: Vec::new(),
            show_devhub_stream: false,
            devhub_items: Vec::new(),
            // Milestone 4: Lazygit Keyboard-First Mode
            lazygit_mode: false,
            show_key_hint_strip: true,
            // Onboarding Wizard
            onboarding_step: OnboardingStep::Welcome,
            onboarding_dismissed: false,
            onboarding_repo_path: String::new(),
            onboarding_picked_mode: ComplexityMode::Flow,
        };

        app.reload_active_repo();
        let startup_sync = app.spawn_full_sync();
        if !has_account {
            let host = app.auth_host.clone();
            let auto_import = Task::perform(
                async move { detect_existing_github_credential(&host) },
                Message::SystemCredentialDetected,
            );
            return (app, Task::batch([startup_sync, auto_import]));
        }
        (app, startup_sync)
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some(msg.into());
        self.toast_ttl = 3.2;
    }

    fn reload_active_repo(&mut self) {
        let Some(ref path) = self.active_repo_path else {
            return;
        };
        if let Ok(rec) = inspect_local_repo(path, &self.store.data.repo_policies) {
            self.active_repo_name = rec.full_name.clone();
            self.active_branch = rec.branch.clone();
        }
        self.branches = list_branches(path).unwrap_or_default();
        self.changed_files = read_changed_files(path).unwrap_or_default();
        if let Some(first) = self.changed_files.first() {
            let key = (first.path.clone(), first.staged);
            self.selected_file = Some(key.clone());
            self.current_diff = read_file_diff(path, &key.0, key.1).ok();
        } else {
            self.selected_file = None;
            self.current_diff = None;
        }
        self.commits = read_commit_graph(path, 30);
        self.selected_commit_sha = self.commits.first().map(|c| c.sha.clone());
        self.worktrees = list_worktrees(path);
        self.conflicts = read_conflicted_files(path);
        self.daily_work = read_today_work(&self.repos);
    }

    fn active_credentials(&self) -> Option<(String, String)> {
        let acc = self.store.active_account()?;
        let key = format!("{}:{}", acc.host, acc.username);
        let tok = self.vault.load_token(&key)?;
        Some((acc.host.clone(), tok))
    }

    fn spawn_full_sync(&mut self) -> Task<Message> {
        self.syncing = true;
        let client = self.github.clone();
        let mut store_clone = self.store.clone();
        let creds = self.active_credentials();
        Task::perform(
            async move {
                let cred_ref = creds
                    .as_ref()
                    .map(|(h, t)| (h.as_str(), t.as_str()));
                run_full_sync_cycle(&client, &mut store_clone, cred_ref, &[]).await
            },
            Message::FullSyncFinished,
        )
    }

    fn spawn_github_repo_refresh(&self) -> Task<Message> {
        let Some((host, token)) = self.active_credentials() else {
            return Task::none();
        };
        let repo_name = self.active_repo_name.clone();
        if !repo_name.contains('/') || repo_name.starts_with("local/") {
            return Task::none();
        }
        let client = self.github.clone();
        Task::perform(
            async move {
                let prs = client
                    .fetch_repo_prs(&host, &token, &repo_name)
                    .await
                    .unwrap_or_default();
                let runs = client
                    .fetch_workflow_runs(&host, &token, &repo_name)
                    .await
                    .unwrap_or_default();
                let notifs = client
                    .fetch_notifications(&host, &token)
                    .await
                    .unwrap_or_default();
                (prs, runs, notifs)
            },
            |(prs, runs, notifs)| Message::GitHubRepoDataLoaded { prs, runs, notifs },
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            keyboard::on_key_press(|key, modifiers| Some(Message::KeyPressed(key, modifiers))),
        ];
        if self.anim_progress < 1.0
            || self.syncing
            || self.blast_preview
            || self.toast.is_some()
            || matches!(self.page, PageId::Home | PageId::Graph)
        {
            let ms = if self.anim_progress < 1.0 || self.syncing || self.toast.is_some() {
                16
            } else {
                33
            };
            subs.push(time::every(Duration::from_millis(ms)).map(Message::Tick));
        }
        if self.store.data.auto_sync_enabled {
            subs.push(time::every(Duration::from_secs(90)).map(|_| Message::AutoSyncTick));
        }
        Subscription::batch(subs)
    }

    pub fn theme(&self) -> Theme {
        app_theme()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick(_) => {
                if self.anim_progress < 1.0 {
                    self.anim_progress = (self.anim_progress + 0.04).min(1.0);
                }
                self.anim_clock += 0.032;
                if self.toast.is_some() {
                    self.toast_ttl -= 0.016;
                    if self.toast_ttl <= 0.0 {
                        self.toast = None;
                        self.toast_ttl = 0.0;
                    }
                }
                Task::none()
            }
            Message::AutoSyncTick => {
                if !self.syncing {
                    self.spawn_full_sync()
                } else {
                    Task::none()
                }
            }
            Message::KeyPressed(key, mods) => {
                if (mods.control() || mods.command())
                    && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("k"))
                {
                    self.show_palette = !self.show_palette;
                    self.palette_query.clear();
                } else if matches!(key, Key::Named(Named::Escape)) {
                    if !self.store.data.onboarding_complete && !self.onboarding_dismissed {
                        return self.update(Message::OnboardingSkip);
                    }
                    self.show_palette = false;
                    self.show_auth_modal = false;
                    self.show_notif_drawer = false;
                } else if (mods.control() || mods.command())
                    && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("i"))
                {
                    self.show_inspector = !self.show_inspector;
                } else if (mods.control() || mods.command())
                    && matches!(key, Key::Character(ref c) if c.eq_ignore_ascii_case("z"))
                {
                    return self.update(Message::UndoLatest);
                }
                Task::none()
            }
            Message::Navigate(p) => {
                self.page = p;
                self.show_palette = false;
                self.anim_progress = 0.05;
                if matches!(p, PageId::PullRequests | PageId::Actions) {
                    return self.spawn_github_repo_refresh();
                }
                Task::none()
            }
            Message::SetMode(m) => {
                self.mode = m;
                self.store.data.complexity_mode = m;
                let _ = self.store.save();
                self.command_xray = format!("gitrutero --mode {:?}", m);
                Task::none()
            }
            Message::SetTimeRange(r) => {
                self.time_range = r;
                self.anim_progress = 0.05;
                self.command_xray = format!("gitrutero analytics --range {}", r.label());
                Task::none()
            }
            Message::SelectRepo(name) => {
                self.show_palette = false;
                if let Some(rec) = self.repos.iter().find(|r| r.full_name == name) {
                    if let Some(ref p) = rec.local_path {
                        self.active_repo_path = Some(PathBuf::from(p));
                        self.reload_active_repo();
                        self.notify(format!("Switched to {name}"));
                        return self.spawn_github_repo_refresh();
                    } else {
                        self.page = PageId::SyncCenter;
                        self.notify(format!("{name} is Cloud Only — click Clone to open locally"));
                    }
                }
                Task::none()
            }
            Message::TogglePalette => {
                self.show_palette = !self.show_palette;
                self.palette_query.clear();
                Task::none()
            }
            Message::PaletteQueryChanged(q) => {
                self.palette_query = q;
                Task::none()
            }
            Message::ToggleAuthModal => {
                self.show_auth_modal = !self.show_auth_modal;
                Task::none()
            }
            Message::ToggleNotifDrawer => {
                self.show_notif_drawer = !self.show_notif_drawer;
                Task::none()
            }
            Message::ToggleInspector => {
                self.show_inspector = !self.show_inspector;
                Task::none()
            }
            Message::ToggleAutoSync => {
                self.store.data.auto_sync_enabled = !self.store.data.auto_sync_enabled;
                let _ = self.store.save();
                self.notify(if self.store.data.auto_sync_enabled {
                    "Auto-Sync Daemon enabled"
                } else {
                    "Auto-Sync Daemon paused"
                });
                Task::none()
            }
            Message::MarkAllNotifsRead => {
                for n in &mut self.notifications {
                    n.unread = false;
                }
                self.notify("All notifications marked read");
                Task::none()
            }

            // Sync & Auth
            Message::TriggerFullSync => {
                self.command_xray = "git fetch --all --prune && gh api /user/repos /traffic/*".into();
                self.spawn_full_sync()
            }
            Message::FullSyncFinished(report) => {
                self.syncing = false;
                if let Some((k, tag)) = report.updated_etag {
                    self.store.data.etags.insert(k, tag);
                }
                if let Some((host, cloud)) = report.updated_cloud_repos {
                    self.store.data.cached_cloud_repos.insert(host, cloud);
                }
                for (name, arc) in report.updated_analytics {
                    self.store.upsert_traffic(
                        &name,
                        arc.daily.into_values().collect(),
                        arc.referrers,
                        arc.popular_paths,
                        arc.stars,
                        arc.forks,
                        arc.release_downloads,
                        arc.last_updated,
                    );
                }
                let _ = self.store.save();

                // Always merge with cached cloud repos if active account is set
                if let Some(acc) = self.store.active_account() {
                    if let Some(cached) = self.store.data.cached_cloud_repos.get(&acc.host) {
                        let has_cloud = report.repos.iter().any(|r| r.local_path.is_none());
                        if !has_cloud && !cached.is_empty() {
                            self.repos = reconcile_repos(
                                report.repos,
                                cached,
                                &self.store.data.repo_policies,
                            );
                        } else {
                            self.repos = report.repos;
                        }
                    } else {
                        self.repos = report.repos;
                    }
                } else {
                    self.repos = report.repos;
                }

                self.reload_active_repo();
                self.anim_progress = 0.2;
                let msg = format!(
                    "Synced {} repos ({} fetched, {} ff-pulled, {} traffic archived)",
                    self.repos.len(),
                    report.fetched_count,
                    report.fast_forwarded_count,
                    report.traffic_repos_archived
                );
                self.notify(msg);
                self.spawn_github_repo_refresh()
            }
            Message::SyncPolicyChanged(repo_name, policy) => {
                self.store.data.repo_policies.insert(repo_name.clone(), policy);
                let _ = self.store.save();
                if let Some(r) = self.repos.iter_mut().find(|r| r.full_name == repo_name) {
                    r.policy = policy;
                }
                self.notify(format!("{repo_name} policy -> {}", policy.label()));
                Task::none()
            }
            Message::CloneCloudRepo(full_name) => {
                let Some(repo) = self.repos.iter().find(|r| r.full_name == full_name) else {
                    return Task::none();
                };
                let Some(url) = repo.remote_url.clone() else {
                    return Task::none();
                };
                let root = self
                    .store
                    .data
                    .workspace_roots
                    .first()
                    .cloned()
                    .unwrap_or_else(|| ".".into());
                let folder = full_name.split('/').last().unwrap_or("repo");
                let dest = PathBuf::from(root).join(folder);
                self.command_xray = format!("git clone {url} {}", dest.display());
                Task::perform(
                    async move { clone_repo(&url, &dest) },
                    Message::CloneFinished,
                )
            }
            Message::CloneFinished(res) => match res {
                Ok(path) => {
                    self.active_repo_path = Some(PathBuf::from(&path));
                    self.notify(format!("Cloned to {path}"));
                    self.spawn_full_sync()
                }
                Err(e) => {
                    self.notify(format!("Clone error: {e}"));
                    Task::none()
                }
            },
            Message::AuthHostChanged(h) => {
                self.auth_host = h;
                Task::none()
            }
            Message::AuthClientIdChanged(c) => {
                self.auth_client_id = c;
                Task::none()
            }
            Message::AuthPatChanged(p) => {
                self.auth_pat = p;
                Task::none()
            }
            Message::WorkspaceRootInputChanged(v) => {
                self.workspace_root_input = v;
                Task::none()
            }
            Message::AddWorkspaceRoot => {
                let p = self.workspace_root_input.trim().to_string();
                if !p.is_empty() && Path::new(&p).is_dir() {
                    if !self.store.data.workspace_roots.contains(&p) {
                        self.store.data.workspace_roots.push(p.clone());
                        let _ = self.store.save();
                    }
                    self.workspace_root_input.clear();
                    self.notify(format!("Added workspace root: {p}"));
                    return self.spawn_full_sync();
                } else {
                    self.notify("Enter an existing directory path");
                }
                Task::none()
            }
            Message::StartDeviceFlow => {
                let client = self.github.clone();
                let host = self.auth_host.clone();
                let cid = self.auth_client_id.clone();
                self.auth_status = "Requesting OAuth device code...".into();
                Task::perform(
                    async move { client.start_device_flow(&host, &cid).await },
                    Message::DeviceFlowStarted,
                )
            }
            Message::DeviceFlowStarted(res) => match res {
                Ok(prompt) => {
                    let code = prompt.user_code.clone();
                    let url = prompt.verification_uri.clone();
                    let _ = open_url_in_browser(&url);
                    self.auth_status = format!(
                        "Code {code} copied & browser opened! Waiting for authorization..."
                    );
                    let client = self.github.clone();
                    let host = self.auth_host.clone();
                    let cid = self.auth_client_id.clone();
                    let dc = prompt.device_code.clone();
                    let interval = prompt.interval;
                    let expires = prompt.expires_in;
                    self.device_prompt = Some(prompt);
                    let copy_task = clipboard::write(code);
                    let auto_poll = Task::perform(
                        async move {
                            client
                                .await_device_token(&host, &cid, &dc, interval, expires)
                                .await
                        },
                        Message::DeviceFlowAutoCompleted,
                    );
                    Task::batch([copy_task, auto_poll])
                }
                Err(e) => {
                    self.auth_status = format!("Device flow error: {e}");
                    Task::none()
                }
            },
            Message::PollDeviceFlow => {
                let Some(ref dp) = self.device_prompt else {
                    return Task::none();
                };
                let client = self.github.clone();
                let host = self.auth_host.clone();
                let cid = self.auth_client_id.clone();
                let dc = dp.device_code.clone();
                self.auth_status = "Checking GitHub authorization...".into();
                Task::perform(
                    async move { client.poll_device_token(&host, &cid, &dc).await },
                    Message::DeviceFlowPolled,
                )
            }
            Message::DeviceFlowPolled(res) => match res {
                Ok(Some(token)) => self.update(Message::DeviceFlowAutoCompleted(Ok(token))),
                Ok(None) => {
                    self.auth_status = "Waiting for browser confirmation (auto-polling active)...".into();
                    Task::none()
                }
                Err(e) => {
                    self.auth_status = format!("OAuth error: {e}");
                    Task::none()
                }
            },
            Message::DeviceFlowAutoCompleted(res) => match res {
                Ok(token) => {
                    self.device_prompt = None;
                    let client = self.github.clone();
                    let host = self.auth_host.clone();
                    Task::perform(
                        async move {
                            let profile = client
                                .verify_account(&host, &token, AuthKind::OAuthDevice)
                                .await?;
                            Ok((profile, token))
                        },
                        Message::AccountVerified,
                    )
                }
                Err(e) => {
                    self.device_prompt = None;
                    self.auth_status = format!("Browser OAuth error: {e}");
                    Task::none()
                }
            },
            Message::ImportSystemCredentials => {
                let host = self.auth_host.clone();
                self.auth_status = format!("Scanning Git Credential Manager & gh CLI for {host}...");
                Task::perform(
                    async move { detect_existing_github_credential(&host) },
                    Message::SystemCredentialDetected,
                )
            }
            Message::SystemCredentialDetected(found) => {
                let Some((source, token)) = found else {
                    if self.show_auth_modal {
                        self.auth_status = "No existing GitHub credential found in GCM or gh CLI.".into();
                    }
                    return Task::none();
                };
                let client = self.github.clone();
                let host = self.auth_host.clone();
                self.auth_status = format!("Found token via {source} — verifying...");
                Task::perform(
                    async move {
                        let profile = client
                            .verify_account(&host, &token, AuthKind::PersonalAccessToken)
                            .await?;
                        Ok((profile, token))
                    },
                    Message::AccountVerified,
                )
            }
            Message::OpenTokenPage => {
                let url = GitHubClient::new_token_url(&self.auth_host);
                match open_url_in_browser(&url) {
                    Ok(_) => {
                        self.auth_status = "Opened pre-scoped GitHub token page in your browser — generate & paste below.".into();
                    }
                    Err(e) => self.auth_status = format!("Failed opening browser: {e}"),
                }
                Task::none()
            }
            Message::SetupSshAndSigning => {
                let Some(acc) = self.store.active_account().cloned() else {
                    self.auth_status = "Sign in to a GitHub account first before registering SSH keys.".into();
                    return Task::none();
                };
                let Some((host, token)) = self.active_credentials() else {
                    return Task::none();
                };
                let client = self.github.clone();
                self.auth_status = "Configuring Ed25519 SSH key & Git commit signing...".into();
                Task::perform(
                    async move {
                        let (pub_path, pub_key) = generate_or_load_ed25519_key(&acc.email)?;
                        let title = format!("GitRutero ({})", acc.username);
                        client.upload_ssh_keys(&host, &token, &title, &pub_key).await?;
                        configure_git_identity_and_signing(&acc.display_name, &acc.email, &pub_path)?;
                        Ok(pub_path.to_string_lossy().to_string())
                    },
                    Message::SshSetupFinished,
                )
            }
            Message::SshSetupFinished(res) => match res {
                Ok(key_path) => {
                    if let Some(acc) = self.store.data.accounts.iter_mut().find(|a| a.active) {
                        acc.ssh_verified = true;
                        acc.signing_enabled = true;
                    }
                    let _ = self.store.save();
                    self.command_xray = format!("git config --global user.signingkey {key_path}");
                    self.auth_status = "Ed25519 SSH Auth & Commit Signing configured ✓".into();
                    self.notify("SSH key uploaded & commit signing enabled ✓");
                    Task::none()
                }
                Err(e) => {
                    self.auth_status = format!("SSH setup error: {e}");
                    Task::none()
                }
            },
            Message::LoginWithPat => {
                let token = self.auth_pat.trim().to_string();
                if token.is_empty() {
                    self.auth_status = "Paste a GitHub Personal Access Token first".into();
                    return Task::none();
                }
                let client = self.github.clone();
                let host = self.auth_host.clone();
                let kind = if host == "github.com" {
                    AuthKind::PersonalAccessToken
                } else {
                    AuthKind::EnterprisePat
                };
                self.auth_status = "Verifying token against GitHub API...".into();
                Task::perform(
                    async move {
                        let profile = client.verify_account(&host, &token, kind).await?;
                        Ok((profile, token))
                    },
                    Message::AccountVerified,
                )
            }
            Message::AccountVerified(res) => match res {
                Ok((profile, token)) => {
                    let key = format!("{}:{}", profile.host, profile.username);
                    let _ = self.vault.store_token(&key, &token);
                    let uname = profile.username.clone();
                    self.store.upsert_account(profile);
                    let _ = self.store.save();
                    self.auth_pat.clear();
                    self.auth_status = format!("Signed in as @{uname} (saved in {})", self.vault.backend_label());
                    self.notify(format!("Authenticated @{uname}"));
                    self.spawn_full_sync()
                }
                Err(e) => {
                    self.auth_status = e;
                    Task::none()
                }
            },
            Message::SwitchAccount(id) => {
                for acc in &mut self.store.data.accounts {
                    acc.active = acc.id == id;
                }
                let _ = self.store.save();
                self.notify(format!("Switched account to {id}"));
                self.spawn_full_sync()
            }
            Message::InstallCredentialHelper => match install_global_credential_helper() {
                Ok(cmd) => {
                    self.store.data.credential_helper_installed = true;
                    let _ = self.store.save();
                    self.command_xray = format!("git config --global credential.helper {cmd}");
                    self.auth_status = "Registered global Git credential helper ✓".into();
                    self.notify("Git credential helper enabled globally");
                    Task::none()
                }
                Err(e) => {
                    self.auth_status = format!("Failed setting helper: {e}");
                    Task::none()
                }
            },

            // Changes & Diff
            Message::ToggleStagingView(v) => {
                self.virtual_lanes_mode = v;
                Task::none()
            }
            Message::ToggleSplitDiff(v) => {
                self.split_diff_mode = v;
                Task::none()
            }
            Message::SelectChangedFile(path, staged) => {
                self.selected_file = Some((path.clone(), staged));
                if let Some(ref repo) = self.active_repo_path {
                    self.current_diff = read_file_diff(repo, &path, staged).ok();
                }
                self.command_xray = format!("git diff {} -- {path}", if staged { "--cached" } else { "" });
                Task::none()
            }
            Message::StageFile(file) => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Err(e) = stage_file(repo, &file) {
                        self.notify(e);
                    } else {
                        self.command_xray = format!("git add -- {file}");
                        self.reload_active_repo();
                        self.notify(format!("Staged {file}"));
                    }
                }
                Task::none()
            }
            Message::UnstageFile(file) => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Err(e) = unstage_file(repo, &file) {
                        self.notify(e);
                    } else {
                        self.command_xray = format!("git restore --staged -- {file}");
                        self.reload_active_repo();
                        self.notify(format!("Unstaged {file}"));
                    }
                }
                Task::none()
            }
            Message::StageAllFiles => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Err(e) = gitrutero_git::run_git(repo, &["add", "-A"]) {
                        self.notify(e);
                    } else {
                        self.command_xray = "git add -A".into();
                        self.reload_active_repo();
                        self.notify("Staged all changes");
                    }
                }
                Task::none()
            }
            Message::UnstageAllFiles => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Err(e) = gitrutero_git::run_git(repo, &["reset", "HEAD"]) {
                        self.notify(e);
                    } else {
                        self.command_xray = "git reset HEAD".into();
                        self.reload_active_repo();
                        self.notify("Unstaged all changes");
                    }
                }
                Task::none()
            }
            Message::CopyCurrentDiff => {
                if let Some(ref diff) = self.current_diff {
                    let mut out = format!("diff -- {}\n", diff.path);
                    for h in &diff.hunks {
                        out.push_str(&h.header);
                        out.push('\n');
                        for l in &h.lines {
                            let p = match l.kind {
                                DiffLineKind::Added => '+',
                                DiffLineKind::Removed => '-',
                                DiffLineKind::Context => ' ',
                            };
                            out.push(p);
                            out.push_str(&l.content);
                            out.push('\n');
                        }
                    }
                    self.notify(format!("Copied diff for {}", diff.path));
                    return clipboard::write(out);
                }
                Task::none()
            }
            Message::StageHunk(idx) => {
                if let (Some(ref repo), Some(ref diff)) = (&self.active_repo_path, &self.current_diff) {
                    match stage_hunk(repo, diff, idx) {
                        Ok(_) => {
                            self.command_xray = format!("git add -p {}", diff.path);
                            self.reload_active_repo();
                            self.notify(format!("Staged hunk #{}", idx + 1));
                        }
                        Err(e) => self.notify(format!("Stage hunk error: {e}")),
                    }
                }
                Task::none()
            }
            Message::SplitHunk(idx) => {
                if let Some(ref mut diff) = self.current_diff {
                    if let Some(h) = diff.hunks.get(idx).cloned() {
                        let sub = split_hunk(&h);
                        let count = sub.len();
                        diff.hunks.splice(idx..=idx, sub);
                        self.notify(format!("Split hunk into {count} logical hunks"));
                    }
                }
                Task::none()
            }
            Message::StageSingleLine(hunk_idx, row_idx) => {
                if let (Some(ref repo), Some(ref diff)) = (&self.active_repo_path, &self.current_diff) {
                    if let Some(patch) = gitrutero_diff::build_single_line_patch(diff, hunk_idx, row_idx) {
                        use std::process::Command;
                        let status = Command::new("git")
                            .args(["apply", "--cached", "--unidiff-zero"])
                            .current_dir(repo)
                            .stdin(std::process::Stdio::piped())
                            .spawn()
                            .and_then(|mut child| {
                                use std::io::Write;
                                if let Some(stdin) = child.stdin.as_mut() {
                                    stdin.write_all(patch.as_bytes())?;
                                }
                                child.wait()
                            });
                        match status {
                            Ok(s) if s.success() => {
                                self.command_xray = format!("git apply --cached <<'EOF'\n{patch}EOF");
                                self.reload_active_repo();
                                self.notify("Staged single line");
                            }
                            Ok(s) => self.notify(format!("Stage line failed: exit code {}", s.code().unwrap_or(-1))),
                            Err(e) => self.notify(format!("Stage line error: {e}")),
                        }
                    }
                }
                Task::none()
            }
            Message::CommitSummaryChanged(s) => {
                self.commit_summary = s;
                Task::none()
            }
            Message::CommitDescChanged(d) => {
                self.commit_desc = d;
                Task::none()
            }
            Message::SetCommitPrefix(prefix) => {
                if !self.commit_summary.starts_with(&prefix) {
                    self.commit_summary = format!("{prefix}: {}", self.commit_summary);
                }
                Task::none()
            }
            Message::ToggleAmend(v) => {
                self.amend_commit = v;
                Task::none()
            }
            Message::SubmitCommit => {
                let Some(ref repo) = self.active_repo_path else {
                    return Task::none();
                };
                if self.commit_summary.trim().is_empty() {
                    self.notify("Enter a commit summary first");
                    return Task::none();
                }
                let prev_sha = capture_head_sha(repo).unwrap_or_default();
                let summary = self.commit_summary.clone();
                match commit_changes(repo, &summary, &self.commit_desc, self.amend_commit) {
                    Ok(_) => {
                        if !prev_sha.is_empty() {
                            self.store.record_undo(UndoRecord {
                                id: format!("undo-{}", Utc::now().timestamp_millis()),
                                timestamp: Utc::now().format("%H:%M:%S UTC").to_string(),
                                repo_path: repo.to_string_lossy().to_string(),
                                description: format!("Commit: {summary}"),
                                previous_head_sha: prev_sha,
                                command_xray: format!("git commit -m \"{summary}\""),
                            });
                            let _ = self.store.save();
                        }
                        self.command_xray = format!("git commit -m \"{summary}\"");
                        self.commit_summary.clear();
                        self.commit_desc.clear();
                        self.amend_commit = false;
                        self.reload_active_repo();
                        self.notify("Committed changes cleanly!");
                    }
                    Err(e) => self.notify(format!("Commit failed: {e}")),
                }
                Task::none()
            }
            Message::PushBranch => {
                if let Some(ref repo) = self.active_repo_path {
                    match push_current(repo) {
                        Ok(_) => {
                            self.command_xray = "git push".into();
                            self.reload_active_repo();
                            self.notify("Pushed branch to origin ✓");
                        }
                        Err(e) => self.notify(format!("Push failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::PullBranch => {
                if let Some(ref repo) = self.active_repo_path {
                    match pull_ff_only(repo) {
                        Ok(_) => {
                            self.command_xray = "git pull --ff-only".into();
                            self.reload_active_repo();
                            self.notify("Fast-forwarded from origin ✓");
                        }
                        Err(e) => self.notify(format!("Pull error: {e}")),
                    }
                }
                Task::none()
            }

            // Graph & Branches
            Message::ToggleBlastPreview => {
                self.blast_preview = !self.blast_preview;
                self.command_xray = "git rebase --dry-run origin/main".into();
                Task::none()
            }
            Message::SelectCommit(sha) => {
                self.command_xray = format!("git show {sha}");
                self.selected_commit_sha = Some(sha);
                Task::none()
            }
            Message::NewBranchChanged(v) => {
                self.new_branch_name = v;
                Task::none()
            }
            Message::CreateBranch => {
                let name = self.new_branch_name.trim().to_string();
                if name.is_empty() {
                    return Task::none();
                }
                if let Some(ref repo) = self.active_repo_path {
                    match create_and_checkout_branch(repo, &name) {
                        Ok(_) => {
                            self.new_branch_name.clear();
                            self.command_xray = format!("git checkout -b {name}");
                            self.reload_active_repo();
                            self.notify(format!("Created & switched to {name}"));
                        }
                        Err(e) => self.notify(e),
                    }
                }
                Task::none()
            }
            Message::CheckoutBranch(branch) => {
                if let Some(ref repo) = self.active_repo_path {
                    match checkout_branch(repo, &branch) {
                        Ok(_) => {
                            self.command_xray = format!("git checkout {branch}");
                            self.reload_active_repo();
                            self.notify(format!("Switched to {branch}"));
                        }
                        Err(e) => self.notify(e),
                    }
                }
                Task::none()
            }

            // PRs & Actions
            Message::SelectPr(num) => {
                self.selected_pr = Some(num);
                self.command_xray = format!("gh pr view {num}");
                Task::none()
            }
            Message::ReviewCommentChanged(c) => {
                self.review_comment = c;
                Task::none()
            }
            Message::InsertSuggestion => {
                self.review_comment.push_str("\n```suggestion\n// suggested improvement\n```");
                Task::none()
            }
            Message::SubmitPrReview(event) => {
                let Some((host, token)) = self.active_credentials() else {
                    self.notify("Sign in to GitHub first to submit reviews");
                    return Task::none();
                };
                let Some(num) = self.selected_pr else {
                    return Task::none();
                };
                let repo_name = self.active_repo_name.clone();
                let body = self.review_comment.clone();
                let client = self.github.clone();
                self.command_xray = format!("gh pr review {num} --{}", event.to_lowercase());
                Task::perform(
                    async move {
                        client
                            .submit_pr_review(&host, &token, &repo_name, num, &event, &body)
                            .await
                    },
                    Message::PrReviewSubmitted,
                )
            }
            Message::PrReviewSubmitted(res) => {
                match res {
                    Ok(_) => {
                        self.review_comment.clear();
                        self.notify("Submitted PR review to GitHub ✓");
                    }
                    Err(e) => self.notify(format!("PR review error: {e}")),
                }
                Task::none()
            }
            Message::SelectCiRun(id) => {
                self.selected_ci_run = Some(id);
                self.command_xray = format!("gh run view {id} --log");
                Task::none()
            }
            Message::RefreshGitHubRepoData => self.spawn_github_repo_refresh(),
            Message::GitHubRepoDataLoaded { prs, runs, notifs } => {
                if !prs.is_empty() {
                    self.selected_pr = prs.first().map(|p| p.number);
                    self.prs = prs;
                }
                if !runs.is_empty() {
                    self.selected_ci_run = runs.first().map(|r| r.id);
                    self.ci_runs = runs;
                }
                if !notifs.is_empty() {
                    self.notifications = notifs;
                }
                Task::none()
            }

            // Merge Lab
            Message::ResolveConflict(file_idx, block_idx, res) => {
                if let Some(f) = self.conflicts.get_mut(file_idx) {
                    if let Some(b) = f.blocks.get_mut(block_idx) {
                        b.resolution = Some(res);
                    }
                }
                Task::none()
            }
            Message::ApplyConflictsToDisk(file_idx) => {
                if let (Some(ref repo), Some(file)) = (&self.active_repo_path, self.conflicts.get(file_idx)) {
                    match apply_conflict_resolutions(repo, file) {
                        Ok(_) => {
                            self.notify(format!("Resolved & staged {}", file.path));
                            self.reload_active_repo();
                        }
                        Err(e) => self.notify(e),
                    }
                }
                Task::none()
            }

            // Time-Machine & Worktrees
            Message::UndoLatest => {
                if let Some(first) = self.store.data.undo_history.first().cloned() {
                    return self.update(Message::RestoreUndo(first.id));
                }
                self.notify("No Time-Machine snapshots recorded yet");
                Task::none()
            }
            Message::RestoreUndo(id) => {
                if let Some(idx) = self.store.data.undo_history.iter().position(|u| u.id == id) {
                    let rec = self.store.data.undo_history.remove(idx);
                    let _ = self.store.save();
                    if let Err(e) = reset_to_sha(Path::new(&rec.repo_path), &rec.previous_head_sha) {
                        self.notify(format!("Undo error: {e}"));
                    } else {
                        self.command_xray = format!("git reset --mixed {}", rec.previous_head_sha);
                        self.reload_active_repo();
                        self.notify(format!("Time-Machine restored pre-op state ({})", rec.description));
                    }
                }
                Task::none()
            }
            Message::NewWorktreeBranchChanged(v) => {
                self.new_worktree_branch = v;
                Task::none()
            }
            Message::CreateWorktree => {
                let branch = self.new_worktree_branch.trim().to_string();
                if branch.is_empty() {
                    return Task::none();
                }
                if let Some(ref repo) = self.active_repo_path {
                    let wt_dir = repo.with_file_name(format!(
                        "{}-{}",
                        repo.file_name().unwrap_or_default().to_string_lossy(),
                        branch.replace('/', "-")
                    ));
                    let wt_str = wt_dir.to_string_lossy().to_string();
                    match gitrutero_git::run_git(repo, &["worktree", "add", "-b", &branch, &wt_str]) {
                        Ok(_) => {
                            self.new_worktree_branch.clear();
                            self.command_xray = format!("git worktree add -b {branch} {wt_str}");
                            self.reload_active_repo();
                            self.notify(format!("Created worktree at {wt_str}"));
                        }
                        Err(e) => self.notify(e),
                    }
                }
                Task::none()
            }

            Message::SelectTrafficDay(day) => {
                self.selected_traffic_day = Some(day.clone());
                self.toast = Some(format!("Selected traffic snapshot: {day}"));
                self.toast_ttl = 3.2;
                Task::none()
            }
            Message::SelectHeatmapCell(idx, commits) => {
                self.selected_heatmap_cell = Some((idx, commits));
                let days_ago = 55usize.saturating_sub(idx);
                let label = if days_ago == 0 {
                    format!("Today: {commits} commits")
                } else {
                    format!("{days_ago}d ago: {commits} commits")
                };
                self.toast = Some(label);
                self.toast_ttl = 3.2;
                Task::none()
            }
            Message::CycleVirtualLane(file_path) => {
                let lanes = ["feat/auth-ui", "perf/diff-scroll", "fix/sync", "Unassigned"];
                for f in &mut self.changed_files {
                    if f.path == file_path {
                        let next_idx = lanes
                            .iter()
                            .position(|l| *l == f.virtual_lane)
                            .map(|i| (i + 1) % lanes.len())
                            .unwrap_or(0);
                        f.virtual_lane = lanes[next_idx].to_string();
                        self.toast = Some(format!("Assigned {} → {}", f.path, f.virtual_lane));
                        self.toast_ttl = 3.0;
                    }
                }
                Task::none()
            }
            Message::SyncFilterChanged(f) => {
                self.sync_filter = f;
                Task::none()
            }
            Message::SyncSearchChanged(q) => {
                self.sync_search = q;
                Task::none()
            }
            Message::CopyStandup => {
                let mut md = format!("## Standup ({})\n", self.daily_work.date);
                for c in self.daily_work.commits.iter().take(15) {
                    md.push_str(&format!("- `{}` {}: {}\n", c.repo_name, c.sha, c.message));
                }
                if self.daily_work.commits.is_empty() {
                    md.push_str("- Continuing active work across local repositories.\n");
                }
                self.toast = Some("Copied Today's Standup Markdown!".into());
                self.toast_ttl = 3.2;
                clipboard::write(md)
            }
            Message::CopyXRay => {
                let cmd = self.command_xray.clone();
                self.toast = Some("Copied Git CLI command".into());
                self.toast_ttl = 2.8;
                clipboard::write(cmd)
            }
            Message::ClearToast => {
                self.toast = None;
                self.toast_ttl = 0.0;
                Task::none()
            }

            // Milestone 4: Profile Analytics Tab
            Message::ShowProfileAnalyticsTab => {
                self.show_profile_analytics_tab = !self.show_profile_analytics_tab;
                if self.show_profile_analytics_tab {
                    self.profile_analytics = Some(compute_profile_analytics(&self.store));
                }
                Task::none()
            }
            Message::ExportAnalyticsJson => {
                if let Some(ref analytics) = self.profile_analytics {
                    let json = export_analytics_json(analytics).unwrap_or_default();
                    self.notify("Exported Profile Analytics JSON");
                    return clipboard::write(json);
                }
                Task::none()
            }
            Message::ExportAnalyticsCsv => {
                if let Some(ref analytics) = self.profile_analytics {
                    let csv = export_analytics_csv(analytics).unwrap_or_default();
                    self.notify("Exported Profile Analytics CSV");
                    return clipboard::write(csv);
                }
                Task::none()
            }
            Message::GenerateStandupMarkdown => {
                if let Some(ref analytics) = self.profile_analytics {
                    let md = generate_standup_markdown(analytics);
                    self.notify("Generated Standup Markdown");
                    return clipboard::write(md);
                }
                Task::none()
            }
            Message::GenerateWeeklyBragDoc => {
                if let Some(ref analytics) = self.profile_analytics {
                    let md = generate_weekly_brag_doc(analytics);
                    self.notify("Generated Weekly Brag Doc");
                    return clipboard::write(md);
                }
                Task::none()
            }

            // Milestone 4: Changes & Virtual Lanes enhancements
            Message::DiscardFile(path) => {
                if let Some(ref repo) = self.active_repo_path {
                    // Determine if untracked by checking changed_files
                    let is_untracked = self.changed_files.iter().find(|f| f.path == path).map(|f| f.status_code == "??").unwrap_or(false);
                    if let Err(e) = discard_file(repo, &path, is_untracked) {
                        self.notify(e);
                    } else {
                        self.command_xray = format!("git checkout -- {path}");
                        self.reload_active_repo();
                        self.notify(format!("Discarded changes to {path}"));
                    }
                }
                Task::none()
            }
            Message::DiscardHunk(idx) => {
                if let (Some(ref repo), Some(ref diff)) = (&self.active_repo_path, &self.current_diff) {
                    match discard_hunk(repo, diff, idx) {
                        Ok(_) => {
                            self.command_xray = format!("git checkout -p {}", diff.path);
                            self.reload_active_repo();
                            self.notify(format!("Discarded hunk #{}", idx + 1));
                        }
                        Err(e) => self.notify(format!("Discard hunk error: {e}")),
                    }
                }
                Task::none()
            }
            Message::DraftCommitFromDiff => {
                if let Some(ref diff) = self.current_diff {
                    let mut summary = format!("{}: ", diff.path);
                    if let Some(h) = diff.hunks.first() {
                        let lines: Vec<_> = h.lines.iter().filter(|l| matches!(l.kind, DiffLineKind::Added | DiffLineKind::Removed)).take(3).collect();
                        for l in lines {
                            summary.push_str(&l.content.trim());
                            summary.push(' ');
                        }
                    }
                    self.commit_summary = summary;
                    self.notify("Drafted commit message from diff");
                }
                Task::none()
            }
            Message::ToggleSecretWarning => {
                self.show_secret_warning = !self.show_secret_warning;
                Task::none()
            }
            Message::ExportWorkingPatch => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Ok(patch) = export_working_patch(repo) {
                        self.notify("Exported working patch");
                        return clipboard::write(patch);
                    }
                }
                Task::none()
            }
            Message::BranchFromLane(lane) => {
                if let Some(ref repo) = self.active_repo_path {
                    let branch_name = format!("lane/{}", lane.replace(' ', "-").to_lowercase());
                    match create_and_checkout_branch(repo, &branch_name) {
                        Ok(_) => {
                            self.command_xray = format!("git checkout -b {branch_name}");
                            self.reload_active_repo();
                            self.notify(format!("Created branch from lane: {branch_name}"));
                        }
                        Err(e) => self.notify(e),
                    }
                }
                Task::none()
            }

            // Milestone 4: Graph, Rebase, Stashes, Blame & Compare
            Message::ToggleSearchBar => {
                self.show_search_bar = !self.show_search_bar;
                if !self.show_search_bar {
                    self.search_query.clear();
                }
                Task::none()
            }
            Message::SearchQueryChanged(q) => {
                self.search_query = q;
                Task::none()
            }
            Message::ShowCompareRefsModal => {
                self.show_compare_refs_modal = !self.show_compare_refs_modal;
                if self.show_compare_refs_modal {
                    self.compare_base_ref = self.active_branch.clone();
                    self.compare_head_ref = "HEAD".into();
                }
                Task::none()
            }
            Message::CompareRefsChanged(base, head) => {
                self.compare_base_ref = base;
                self.compare_head_ref = head;
                Task::none()
            }
            Message::ExecuteCompareRefs => {
                if let Some(ref repo) = self.active_repo_path {
                    if let Ok(result) = compare_refs(repo, &self.compare_base_ref, &self.compare_head_ref) {
                        let summary = CompareRefSummary {
                            base_ref: result.base_ref.clone(),
                            head_ref: result.head_ref.clone(),
                            commits: result.commits.iter().map(|c| {
                                let parts: Vec<&str> = c.splitn(2, ' ').collect();
                                CommitNode {
                                    sha: parts.get(0).unwrap_or(&"").to_string(),
                                    short_sha: parts.get(0).unwrap_or(&"").chars().take(7).collect(),
                                    message: parts.get(1).unwrap_or(&"").to_string(),
                                    author: "".into(),
                                    relative_time: "".into(),
                                    parents: vec![],
                                    refs: vec![],
                                    lane: 0,
                                    pr_number: None,
                                    ci_passed: None,
                                }
                            }).collect(),
                            files: result.files_changed,
                        };
                        self.compare_result = Some(summary);
                        self.notify("Compared refs successfully");
                    } else {
                        self.notify("Compare failed");
                    }
                }
                Task::none()
            }
            Message::ShowInteractiveRebaseModal => {
                self.show_interactive_rebase_modal = !self.show_interactive_rebase_modal;
                if self.show_interactive_rebase_modal {
                    if let Some(ref repo) = self.active_repo_path {
                        self.rebase_entries = read_rebase_candidates(repo, "main").unwrap_or_default();
                        self.rebase_onto_ref = "main".into();
                    }
                }
                Task::none()
            }
            Message::RebaseActionChanged(idx, action) => {
                if let Some(entry) = self.rebase_entries.get_mut(idx) {
                    entry.action = action;
                }
                Task::none()
            }
            Message::RebaseMoveUp(idx) => {
                if idx > 0 {
                    self.rebase_entries.swap(idx, idx - 1);
                }
                Task::none()
            }
            Message::RebaseMoveDown(idx) => {
                if idx + 1 < self.rebase_entries.len() {
                    self.rebase_entries.swap(idx, idx + 1);
                }
                Task::none()
            }
            Message::ExecuteInteractiveRebase => {
                if let Some(ref repo) = self.active_repo_path {
                    let entries: Vec<gitrutero_core::models::RebaseEntry> = self.rebase_entries.iter().map(|e| gitrutero_core::models::RebaseEntry {
                        sha: e.sha.clone(),
                        short_sha: e.short_sha.clone(),
                        message: e.message.clone(),
                        action: e.action,
                    }).collect();
                    if let Err(e) = execute_interactive_rebase(repo, &self.rebase_onto_ref, &entries) {
                        self.notify(format!("Rebase failed: {e}"));
                    } else {
                        self.command_xray = format!("git rebase -i {}", self.rebase_onto_ref);
                        self.reload_active_repo();
                        self.show_interactive_rebase_modal = false;
                        self.notify("Interactive rebase completed");
                    }
                }
                Task::none()
            }
            Message::CherryPickCommit(sha) => {
                if let Some(ref repo) = self.active_repo_path {
                    match cherry_pick_commit(repo, &sha) {
                        Ok(_) => {
                            self.command_xray = format!("git cherry-pick {sha}");
                            self.reload_active_repo();
                            self.notify(format!("Cherry-picked {sha}"));
                        }
                        Err(e) => self.notify(format!("Cherry-pick failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::RevertCommit(sha) => {
                if let Some(ref repo) = self.active_repo_path {
                    match revert_commit(repo, &sha) {
                        Ok(_) => {
                            self.command_xray = format!("git revert {sha}");
                            self.reload_active_repo();
                            self.notify(format!("Reverted {sha}"));
                        }
                        Err(e) => self.notify(format!("Revert failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::CreateTag(tag_name, sha) => {
                if let Some(ref repo) = self.active_repo_path {
                    let message = format!("Tag {tag_name} at {sha}");
                    match create_tag(repo, &tag_name, &sha, &message) {
                        Ok(_) => {
                            self.command_xray = format!("git tag -a {tag_name} -m \"{message}\" {sha}");
                            self.notify(format!("Created tag {tag_name} at {sha}"));
                        }
                        Err(e) => self.notify(format!("Tag creation failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::ShowBlameInspector(file_path) => {
                self.show_blame_inspector = true;
                self.blame_file_path = file_path.clone();
                if let Some(ref repo) = self.active_repo_path {
                    self.blame_lines = read_file_blame(repo, &file_path).unwrap_or_default();
                }
                Task::none()
            }
            Message::ShowStashesPanel => {
                self.show_stashes_panel = !self.show_stashes_panel;
                if self.show_stashes_panel {
                    if let Some(ref repo) = self.active_repo_path {
                        self.stash_entries = list_stashes(repo).unwrap_or_default();
                    }
                }
                Task::none()
            }
            Message::StashNameChanged(name) => {
                self.stash_name_input = name;
                Task::none()
            }
            Message::StashSave(name) => {
                if let Some(ref repo) = self.active_repo_path {
                    let stash_name = if name.is_empty() { None } else { Some(name.as_str()) };
                    match save_stash(repo, stash_name, false) {
                        Ok(_) => {
                            self.command_xray = "git stash push".into();
                            self.stash_entries = list_stashes(repo).unwrap_or_default();
                            self.stash_name_input.clear();
                            self.notify("Stash saved");
                        }
                        Err(e) => self.notify(format!("Stash save failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::StashApply(idx) => {
                let repo_path = self.active_repo_path.clone();
                if let Some(repo) = repo_path {
                    match apply_stash(&repo, idx) {
                        Ok(_) => {
                            self.command_xray = format!("git stash apply stash@{{{idx}}}");
                            self.reload_active_repo();
                            let new_entries = list_stashes(&repo).unwrap_or_default();
                            self.stash_entries = new_entries;
                            self.notify("Stash applied");
                        }
                        Err(e) => self.notify(format!("Stash apply failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::StashDrop(idx) => {
                if let Some(ref repo) = self.active_repo_path {
                    match drop_stash(repo, idx) {
                        Ok(_) => {
                            self.command_xray = format!("git stash drop stash@{{{idx}}}");
                            self.stash_entries = list_stashes(repo).unwrap_or_default();
                            self.notify("Stash dropped");
                        }
                        Err(e) => self.notify(format!("Stash drop failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::ShowSubmodulesPanel => {
                self.show_submodules_panel = !self.show_submodules_panel;
                if self.show_submodules_panel {
                    if let Some(ref repo) = self.active_repo_path {
                        self.submodules = list_submodules(repo).unwrap_or_default();
                    }
                }
                Task::none()
            }
            Message::ShowLfsPanel => {
                self.show_lfs_panel = !self.show_lfs_panel;
                if self.show_lfs_panel {
                    if let Some(ref repo) = self.active_repo_path {
                        self.lfs_files = list_lfs_files(repo).unwrap_or_default();
                    }
                }
                Task::none()
            }
            Message::ShowGitFlowWizard => {
                self.show_gitflow_wizard = !self.show_gitflow_wizard;
                self.gitflow_step = 0;
                Task::none()
            }
            Message::GitFlowAction(action) => {
                // GitFlow wizard actions: start_feature, finish_feature, start_release, finish_release, start_hotfix, finish_hotfix
                if let Some(ref repo) = self.active_repo_path {
                    let result = match action.as_str() {
                        "start_feature" => run_git(repo, &["flow", "feature", "start", &format!("feature/{}", self.new_branch_name)]),
                        "finish_feature" => run_git(repo, &["flow", "feature", "finish", &format!("feature/{}", self.new_branch_name)]),
                        "start_release" => run_git(repo, &["flow", "release", "start", &format!("release/{}", self.new_branch_name)]),
                        "finish_release" => run_git(repo, &["flow", "release", "finish", &format!("release/{}", self.new_branch_name)]),
                        "start_hotfix" => run_git(repo, &["flow", "hotfix", "start", &format!("hotfix/{}", self.new_branch_name)]),
                        "finish_hotfix" => run_git(repo, &["flow", "hotfix", "finish", &format!("hotfix/{}", self.new_branch_name)]),
                        _ => Err("Unknown GitFlow action".into()),
                    };
                    match result {
                        Ok(_) => {
                            self.command_xray = format!("git flow {action}");
                            self.reload_active_repo();
                            self.notify(format!("GitFlow: {action} completed"));
                            self.show_gitflow_wizard = false;
                        }
                        Err(e) => self.notify(format!("GitFlow error: {e}")),
                    }
                }
                Task::none()
            }

            // Milestone 4: Sync Center & Universal Clone Modal
            Message::ShowUniversalCloneModal => {
                self.show_universal_clone_modal = !self.show_universal_clone_modal;
                self.clone_progress = None;
                Task::none()
            }
            Message::CloneSourceChanged(s) => {
                self.clone_source_input = s;
                Task::none()
            }
            Message::CloneDepthChanged(d) => {
                self.clone_depth_input = d;
                Task::none()
            }
            Message::CloneOptionsChanged(opt, val) => {
                match opt.as_str() {
                    "recurse_submodules" => self.clone_recurse_submodules = val,
                    "lfs_pull" => self.clone_lfs_pull = val,
                    _ => {}
                }
                Task::none()
            }
            Message::ExecuteUniversalClone => {
                let url = self.clone_source_input.trim().to_string();
                if url.is_empty() {
                    self.notify("Enter a repository URL");
                    return Task::none();
                }
                let root = self.store.data.workspace_roots.first().cloned().unwrap_or_else(|| ".".into());
                let folder = url.split('/').last().unwrap_or("repo").replace(".git", "");
                let dest = PathBuf::from(root).join(&folder);
                let depth = self.clone_depth_input.parse().unwrap_or(1);
                let recurse = self.clone_recurse_submodules;
                let lfs = self.clone_lfs_pull;
                self.clone_progress = Some(0.0);
                let _spec = RepoSourceSpec {
                    provider: gitrutero_git::RepoProvider::GenericGit,
                    host: "github.com".to_string(),
                    owner: "".to_string(),
                    repo: "".to_string(),
                    branch: None,
                    is_archive: false,
                    archive_url: None,
                    auth_override: None,
                };
                let _options = CloneOptions {
                    depth: Some(depth),
                    treeless: false,
                    recurse_submodules: recurse,
                    lfs_pull: lfs,
                    dest_dir: dest.clone(),
                    branch: None,
                };
                self.command_xray = format!("git clone --depth {depth} {url} {}", dest.display());
                Task::perform(
                    async move {
                        // Use the simpler clone_repo which doesn't need progress channel
                        clone_repo(&url, &dest)
                    },
                    Message::UniversalCloneFinished,
                )
            }
            Message::UniversalCloneFinished(res) => match res {
                Ok(path) => {
                    self.active_repo_path = Some(PathBuf::from(&path));
                    self.clone_progress = Some(1.0);
                    self.show_universal_clone_modal = false;
                    self.notify(format!("Cloned to {path}"));
                    self.spawn_full_sync()
                }
                Err(e) => {
                    self.clone_progress = None;
                    self.notify(format!("Clone error: {e}"));
                    Task::none()
                }
            },
            Message::ShowBatchOrgMirrorModal => {
                self.show_batch_org_mirror_modal = !self.show_batch_org_mirror_modal;
                self.org_mirror_repos.clear();
                Task::none()
            }
            Message::OrgMirrorQueryChanged(q) => {
                self.org_mirror_query = q;
                Task::none()
            }
            Message::ExecuteBatchOrgMirror => {
                let query = self.org_mirror_query.trim().to_string();
                if query.is_empty() {
                    self.notify("Enter org/user name to mirror");
                    return Task::none();
                }
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    self.command_xray = format!("gh repo list {query} --limit 1000 --json name,fullName,cloneUrl,defaultBranch,isPrivate");
                    Task::perform(
                        async move {
                            // fetch_user_repos returns ConditionalRepos, we need to handle the result
                            client.fetch_user_repos(&host, &token, None).await
                        },
                        Message::BatchOrgMirrorLoaded,
                    )
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::BatchOrgMirrorLoaded(res) => match res {
                Ok(conditional_repos) => {
                    use gitrutero_github::ConditionalRepos;
                    match conditional_repos {
                        ConditionalRepos::NotModified => {
                            self.notify("Org mirror: no changes (304 Not Modified)");
                            Task::none()
                        }
                        ConditionalRepos::Updated { repos, etag: _ } => {
                            self.org_mirror_repos = repos;
                            self.notify(format!("Found {} repos to mirror", self.org_mirror_repos.len()));
                            Task::none()
                        }
                    }
                }
                Err(e) => {
                    self.notify(format!("Org mirror error: {e}"));
                    Task::none()
                }
            },
            Message::ShowProfileHealthChecklist => {
                self.show_profile_health_checklist = !self.show_profile_health_checklist;
                if self.show_profile_health_checklist {
                    if let Some((host, token)) = self.active_credentials() {
                        let client = self.github.clone();
                        // Need local repo paths for the health check
                        let local_paths: Vec<String> = self.repos.iter().filter_map(|r| r.local_path.clone()).collect();
                        return Task::perform(
                            async move { client.check_profile_health(&host, &token, &local_paths).await },
                            Message::ProfileHealthCheckLoaded,
                        );
                    }
                }
                Task::none()
            }
            Message::RunProfileHealthCheck => {
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    let local_paths: Vec<String> = self.repos.iter().filter_map(|r| r.local_path.clone()).collect();
                    return Task::perform(
                        async move { client.check_profile_health(&host, &token, &local_paths).await },
                        Message::ProfileHealthCheckLoaded,
                    );
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::ProfileHealthCheckLoaded(res) => match res {
                Ok(health) => {
                    self.profile_health = Some(health);
                    self.notify("Profile health check completed");
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("Health check failed: {e}"));
                    Task::none()
                }
            }
            Message::FixHealthCheck(check_name) => {
                if let Some(ref mut _health) = self.profile_health {
                    match check_name.as_str() {
                        "token_valid" => {
                            // Force re-auth
                            self.show_auth_modal = true;
                        }
                        "scopes_check" => {
                            // Open token settings
                            let url = GitHubClient::new_token_url(&self.auth_host);
                            let _ = open_url_in_browser(&url);
                        }
                        "ssh_auth" => {
                            let _ = self.update(Message::SetupSshAndSigning);
                        }
                        "commit_signing" => {
                            let _ = self.update(Message::SetupSshAndSigning);
                        }
                        "git_helper" => {
                            let _ = self.update(Message::InstallCredentialHelper);
                        }
                        "org_bindings" => {
                            // Show org binding UI
                        }
                        "rate_limit" => {
                            // Just wait / retry
                        }
                        "vault_sync" => {
                            // Re-scan credentials
                            let _ = self.update(Message::ImportSystemCredentials);
                        }
                        _ => {}
                    }
                }
                Task::none()
            }

            // Milestone 4: GitHub Hub tabs
            Message::ShowCreatePrModal => {
                self.show_create_pr_modal = !self.show_create_pr_modal;
                if self.show_create_pr_modal {
                    self.pr_base_branch = self.active_branch.clone();
                    self.pr_head_branch = self.active_branch.clone();
                }
                Task::none()
            }
            Message::PrTitleChanged(t) => {
                self.pr_title = t;
                Task::none()
            }
            Message::PrBodyChanged(b) => {
                self.pr_body = b;
                Task::none()
            }
            Message::PrBaseBranchChanged(b) => {
                self.pr_base_branch = b;
                Task::none()
            }
            Message::PrHeadBranchChanged(h) => {
                self.pr_head_branch = h;
                Task::none()
            }
            Message::PrDraftChanged(d) => {
                self.pr_draft = d;
                Task::none()
            }
            Message::CreatePr => {
                if self.pr_title.trim().is_empty() {
                    self.notify("Enter a PR title");
                    return Task::none();
                }
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    let repo = self.active_repo_name.clone();
                    let title = self.pr_title.clone();
                    let body = self.pr_body.clone();
                    let base = self.pr_base_branch.clone();
                    let head = self.pr_head_branch.clone();
                    let draft = self.pr_draft;
                    self.command_xray = format!("gh pr create --title \"{title}\" --base {base} --head {head}");
                    Task::perform(
                        async move {
                            client.create_pull_request(&host, &token, &repo, &title, &body, &base, &head, draft).await
                        },
                        Message::PrCreated,
                    )
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::PrCreated(res) => match res {
                Ok(pr) => {
                    self.show_create_pr_modal = false;
                    self.pr_title.clear();
                    self.pr_body.clear();
                    self.pr_head_branch.clear();
                    self.pr_draft = false;
                    self.notify(format!("Created PR #{}", pr.number));
                    self.spawn_github_repo_refresh()
                }
                Err(e) => {
                    self.notify(format!("Create PR failed: {e}"));
                    Task::none()
                }
            },
            Message::CheckoutPr(num) => {
                if let Some(ref repo) = self.active_repo_path {
                    match checkout_pr(repo, num) {
                        Ok(_) => {
                            self.command_xray = format!("gh pr checkout {num}");
                            self.reload_active_repo();
                            self.notify(format!("Checked out PR #{num}"));
                        }
                        Err(e) => self.notify(format!("Checkout PR failed: {e}")),
                    }
                }
                Task::none()
            }
            Message::MergePr(num, method) => {
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    let repo = self.active_repo_name.clone();
                    self.command_xray = format!("gh pr merge {num} --{method}");
                    Task::perform(
                        async move {
                            client.merge_pull_request(&host, &token, &repo, num, &method).await
                        },
                        Message::PrMerged,
                    )
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::PrMerged(res) => match res {
                Ok(_) => {
                    self.notify("PR merged successfully");
                    self.spawn_github_repo_refresh()
                }
                Err(e) => {
                    self.notify(format!("Merge failed: {e}"));
                    Task::none()
                }
            },
            Message::ShowIssuesTab => {
                self.show_issues_tab = !self.show_issues_tab;
                if self.show_issues_tab {
                    // Turn off other tabs when activating issues
                    self.show_releases_tab = false;
                    self.show_devhub_stream = false;
                    if let Some((host, token)) = self.active_credentials() {
                        let client = self.github.clone();
                        let repo = self.active_repo_name.clone();
                        let filter = self.issue_filter.clone();
                        Task::perform(
                            async move {
                                client.fetch_issues(&host, &token, &repo, &filter).await
                            },
                            Message::IssuesLoaded,
                        )
                    } else {
                        self.notify("Sign in to GitHub first");
                        Task::none()
                    }
                } else {
                    Task::none()
                }
            }
            Message::IssuesLoaded(res) => match res {
                Ok(issues) => {
                    self.issues = issues;
                    self.notify(format!("Loaded {} issues", self.issues.len()));
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("Load issues failed: {e}"));
                    Task::none()
                }
            },
            Message::IssueFilterChanged(f) => {
                self.issue_filter = f;
                // Re-fetch if tab is open
                if self.show_issues_tab {
                    return self.update(Message::ShowIssuesTab);
                }
                Task::none()
            }
            Message::CreateIssue(title, body) => {
                if title.trim().is_empty() {
                    self.notify("Enter an issue title");
                    return Task::none();
                }
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    let repo = self.active_repo_name.clone();
                    self.command_xray = format!("gh issue create --title \"{title}\" --body \"{body}\"");
                    Task::perform(
                        async move {
                            client.create_issue(&host, &token, &repo, &title, &body, None).await
                        },
                        Message::IssueCreated,
                    )
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::IssueCreated(res) => match res {
                Ok(issue) => {
                    self.issue_title.clear();
                    self.issue_body.clear();
                    self.notify(format!("Created issue #{}", issue.number));
                    if self.show_issues_tab {
                        return self.update(Message::ShowIssuesTab);
                    }
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("Create issue failed: {e}"));
                    Task::none()
                }
            },
            Message::ShowReleasesTab => {
                self.show_releases_tab = !self.show_releases_tab;
                if self.show_releases_tab {
                    // Turn off other tabs when activating releases
                    self.show_issues_tab = false;
                    self.show_devhub_stream = false;
                    if let Some((host, token)) = self.active_credentials() {
                        let client = self.github.clone();
                        let repo = self.active_repo_name.clone();
                        Task::perform(
                            async move {
                                client.fetch_releases(&host, &token, &repo).await
                            },
                            Message::ReleasesLoaded,
                        )
                    } else {
                        self.notify("Sign in to GitHub first");
                        Task::none()
                    }
                } else {
                    Task::none()
                }
            }
            Message::ReleasesLoaded(res) => match res {
                Ok(releases) => {
                    self.releases = releases;
                    self.notify(format!("Loaded {} releases", self.releases.len()));
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("Load releases failed: {e}"));
                    Task::none()
                }
            },
            Message::ReleaseTagChanged(t) => {
                self.release_tag = t;
                Task::none()
            }
            Message::ReleaseNameChanged(n) => {
                self.release_name = n;
                Task::none()
            }
            Message::ReleaseBodyChanged(b) => {
                self.release_body = b;
                Task::none()
            }
            Message::ReleaseDraftChanged(d) => {
                self.release_draft = d;
                Task::none()
            }
            Message::ReleasePrereleaseChanged(p) => {
                self.release_prerelease = p;
                Task::none()
            }
            Message::CreateRelease => {
                if self.release_tag.trim().is_empty() {
                    self.notify("Enter a tag name");
                    return Task::none();
                }
                if let Some((host, token)) = self.active_credentials() {
                    let client = self.github.clone();
                    let repo = self.active_repo_name.clone();
                    let tag = self.release_tag.clone();
                    let name = self.release_name.clone();
                    let body = self.release_body.clone();
                    let draft = self.release_draft;
                    let prerelease = self.release_prerelease;
                    self.command_xray = format!("gh release create {tag} --title \"{name}\" --notes \"{body}\"");
                    Task::perform(
                        async move {
                            client.create_release(&host, &token, &repo, &tag, &name, &body, draft, prerelease).await
                        },
                        Message::ReleaseCreated,
                    )
                } else {
                    self.notify("Sign in to GitHub first");
                    Task::none()
                }
            }
            Message::ReleaseCreated(res) => match res {
                Ok(release) => {
                    self.release_tag.clear();
                    self.release_name.clear();
                    self.release_body.clear();
                    self.release_draft = false;
                    self.release_prerelease = false;
                    self.notify(format!("Created release {}", release.tag_name));
                    if self.show_releases_tab {
                        return self.update(Message::ShowReleasesTab);
                    }
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("Create release failed: {e}"));
                    Task::none()
                }
            },
            Message::ShowDevHubStream => {
                self.show_devhub_stream = !self.show_devhub_stream;
                if self.show_devhub_stream {
                    // Turn off other tabs when activating devhub stream
                    self.show_issues_tab = false;
                    self.show_releases_tab = false;
                    if let Some((host, token)) = self.active_credentials() {
                        let client = self.github.clone();
                        let repo = self.active_repo_name.clone();
                        Task::perform(
                            async move {
                                client.fetch_devhub_stream(&host, &token, &repo).await
                            },
                            Message::DevHubStreamLoaded,
                        )
                    } else {
                        self.notify("Sign in to GitHub first");
                        Task::none()
                    }
                } else {
                    Task::none()
                }
            }
            Message::DevHubStreamLoaded(res) => match res {
                Ok(items) => {
                    self.devhub_items = items;
                    self.notify(format!("Loaded DevHub stream: {} items", self.devhub_items.len()));
                    Task::none()
                }
                Err(e) => {
                    self.notify(format!("DevHub stream failed: {e}"));
                    Task::none()
                }
            },

            // Milestone 4: Lazygit Keyboard-First Mode
            Message::ToggleLazygitMode => {
                self.lazygit_mode = !self.lazygit_mode;
                self.notify(if self.lazygit_mode { "Lazygit Keyboard-First Mode ON" } else { "Lazygit Mode OFF" });
                Task::none()
            }
            Message::LazygitKeyPressed(key) => {
                if !self.lazygit_mode {
                    return Task::none();
                }
                // Handle single-key bindings (Lazygit-style)
                match key {
                    'q' | 'Q' => self.update(Message::ToggleLazygitMode),
                    's' => self.update(Message::StageFile(self.selected_file.as_ref().map(|(p,_)|p.clone()).unwrap_or_default())),
                    'u' => self.update(Message::UnstageFile(self.selected_file.as_ref().map(|(p,_)|p.clone()).unwrap_or_default())),
                    'c' => self.update(Message::SubmitCommit),
                    'p' => self.update(Message::PushBranch),
                    'f' => self.update(Message::PullBranch),
                    'b' => self.update(Message::CreateBranch),
                    'd' => self.update(Message::DiscardFile(self.selected_file.as_ref().map(|(p,_)|p.clone()).unwrap_or_default())),
                    'g' => self.update(Message::Navigate(PageId::Graph)),
                    'h' => self.update(Message::Navigate(PageId::Home)),
                    'r' => self.update(Message::TriggerFullSync),
                    _ => Task::none()
                }
            }
            Message::ToggleKeyHintStrip => {
                self.show_key_hint_strip = !self.show_key_hint_strip;
                Task::none()
            }

            // Onboarding Wizard handlers
            Message::OnboardingNext => {
                match self.onboarding_step {
                    OnboardingStep::Welcome => {
                        self.onboarding_step = OnboardingStep::Connect;
                    }
                    OnboardingStep::Connect => {
                        self.onboarding_step = OnboardingStep::Workspace;
                    }
                    OnboardingStep::Workspace => {
                        let trimmed = self.onboarding_repo_path.trim();
                        if !trimmed.is_empty() && Path::new(trimmed).exists() {
                            if !self.store.data.workspace_roots.contains(&trimmed.to_string()) {
                                self.store.data.workspace_roots.push(trimmed.to_string());
                                let _ = self.store.save();
                            }
                            self.repos = scan_workspace_repos(&self.store.data.workspace_roots, &self.store.data.repo_policies);
                        }
                        self.onboarding_step = OnboardingStep::Modes;
                    }
                    OnboardingStep::Modes => {
                        self.store.data.complexity_mode = self.onboarding_picked_mode;
                        self.mode = self.onboarding_picked_mode;
                        self.store.data.onboarding_complete = true;
                        let _ = self.store.save();
                        self.onboarding_step = OnboardingStep::Done;
                    }
                    OnboardingStep::Done => {}
                }
                Task::none()
            }
            Message::OnboardingBack => {
                self.onboarding_step = match self.onboarding_step {
                    OnboardingStep::Welcome => OnboardingStep::Welcome,
                    OnboardingStep::Connect => OnboardingStep::Welcome,
                    OnboardingStep::Workspace => OnboardingStep::Connect,
                    OnboardingStep::Modes => OnboardingStep::Workspace,
                    OnboardingStep::Done => OnboardingStep::Modes,
                };
                Task::none()
            }
            Message::OnboardingSkip => {
                self.onboarding_dismissed = true;
                if !self.store.data.onboarding_complete {
                    self.store.data.onboarding_complete = true;
                    let _ = self.store.save();
                }
                Task::none()
            }
            Message::OnboardingRepoPathInput(s) => {
                self.onboarding_repo_path = s;
                Task::none()
            }
            Message::OnboardingPickMode(m) => {
                self.onboarding_picked_mode = m;
                self.mode = m;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let sync_bar: Element<'_, Message> = if self.syncing {
            canvas(AnimatedBarProgram {
                progress: 0.0,
                color: ACCENT_BLUE,
                indeterminate: true,
                anim_clock: self.anim_clock,
            })
            .width(Length::Fill)
            .height(3)
            .into()
        } else {
            container(horizontal_space()).height(0).into()
        };

        let enter_bar: Element<'_, Message> = if self.anim_progress < 1.0 && !self.syncing {
            canvas(AnimatedBarProgram {
                progress: ease_out_cubic(self.anim_progress),
                color: ACCENT_GREEN,
                indeterminate: false,
                anim_clock: self.anim_clock,
            })
            .width(Length::Fill)
            .height(2)
            .into()
        } else {
            container(horizontal_space()).height(0).into()
        };

        let (page_opacity, page_x) = page_transition(self.anim_progress.min(1.0));
        let mut main_row = row![
            self.view_sidebar(),
            container(
                container(scrollable(self.view_main_canvas()).height(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(18)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme: &Theme| container::Style {
                background: Some(Background::Color(BG_SURFACE.scale_alpha(page_opacity))),
                text_color: Some(TEXT_PRIMARY.scale_alpha(page_opacity)),
                ..Default::default()
            })
            .padding([0, page_x as u16]),
        ]
        .height(Length::Fill);

        if self.show_inspector {
            main_row = main_row.push(self.view_inspector());
        }

        let shell = column![
            self.view_topbar(),
            sync_bar,
            enter_bar,
            main_row,
            self.view_footer(),
        ]
        .height(Length::Fill)
        .width(Length::Fill);

        let mut layers: Vec<Element<'_, Message>> = vec![shell.into()];

        if self.show_notif_drawer {
            let (notif_opacity, notif_y) = overlay_transition(self.anim_progress.min(1.0), true);
            layers.push(
                container(self.view_notifications_overlay())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme: &Theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45 * notif_opacity))),
                        text_color: Some(TEXT_PRIMARY.scale_alpha(notif_opacity)),
                        ..Default::default()
                    })
                    .padding([48 - notif_y as u16, 0])
                    .into(),
            );
        }
        if self.show_palette {
            let (palette_opacity, palette_y) = overlay_transition(self.anim_progress.min(1.0), true);
            layers.push(
                container(self.view_palette_overlay())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme: &Theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45 * palette_opacity))),
                        text_color: Some(TEXT_PRIMARY.scale_alpha(palette_opacity)),
                        ..Default::default()
                    })
                    .padding([40 - palette_y as u16, 0])
                    .into(),
            );
        }
        if self.show_auth_modal {
            let (auth_opacity, auth_y) = overlay_transition(self.anim_progress.min(1.0), true);
            layers.push(
                container(self.view_auth_overlay())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme: &Theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45 * auth_opacity))),
                        text_color: Some(TEXT_PRIMARY.scale_alpha(auth_opacity)),
                        ..Default::default()
                    })
                    .padding([32 - auth_y as u16, 0])
                    .into(),
            );
        }
        if let Some(ref msg) = self.toast {
            let pct = (self.toast_ttl / 3.2).clamp(0.05, 1.0);
            let (toast_opacity, toast_y) = toast_slide(pct);
            layers.push(
                container(
                    container(
                        column![
                            row![
                                text(format!("✓ {msg}")).size(12).color(ACCENT_GREEN),
                                button(text("✕").size(11))
                                    .on_press(Message::ClearToast)
                                    .style(secondary_btn)
                                    .padding([2, 6]),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                            canvas(AnimatedBarProgram {
                                progress: pct,
                                color: ACCENT_BLUE,
                                indeterminate: false,
                                anim_clock: self.anim_clock,
                            })
                            .width(Length::Fill)
                            .height(2),
                        ]
                        .spacing(5),
                    )
                    .style(highlight_box(ACCENT_BLUE))
                    .padding([8, 12]),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Bottom)
                .padding([42 - toast_y as u16, 18])
                .style(move |_theme: &Theme| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.0))),
                    text_color: Some(TEXT_PRIMARY.scale_alpha(toast_opacity)),
                    ..Default::default()
                })
                .into(),
            );
        }

        // Onboarding Wizard overlay (shown last, on top of everything)
        if !self.store.data.onboarding_complete && !self.onboarding_dismissed {
            let (onb_opacity, onb_y) = overlay_transition(self.anim_progress.min(1.0), true);
            layers.push(
                container(self.view_onboarding())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_theme: &Theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.55 * onb_opacity))),
                        text_color: Some(TEXT_PRIMARY.scale_alpha(onb_opacity)),
                        ..Default::default()
                    })
                    .padding([24 - onb_y as u16, 0])
                    .into(),
            );
        }

        stack(layers).width(Length::Fill).height(Length::Fill).into()
    }

    fn view_onboarding(&self) -> Element<'_, Message> {
        let step = self.onboarding_step;

        // Step indicator dots
        let step_dots = row![
            self.step_dot(OnboardingStep::Welcome, step),
            horizontal_space().width(8),
            self.step_dot(OnboardingStep::Connect, step),
            horizontal_space().width(8),
            self.step_dot(OnboardingStep::Workspace, step),
            horizontal_space().width(8),
            self.step_dot(OnboardingStep::Modes, step),
            horizontal_space().width(8),
            self.step_dot(OnboardingStep::Done, step),
        ]
        .align_y(Alignment::Center);

        let content = match step {
            OnboardingStep::Welcome => self.view_onboarding_welcome(),
            OnboardingStep::Connect => self.view_onboarding_connect(),
            OnboardingStep::Workspace => self.view_onboarding_workspace(),
            OnboardingStep::Modes => self.view_onboarding_modes(),
            OnboardingStep::Done => self.view_onboarding_done(),
        };

        let card = container(
            column![
                step_dots,
                vertical_space().height(20),
                content,
                vertical_space().height(16),
                self.view_onboarding_footer(),
            ]
            .spacing(16)
            .align_x(Alignment::Center),
        )
        .width(560)
        .padding(28)
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(BG_SURFACE)),
            border: Border {
                color: BORDER_HAIRLINE,
                width: 1.0,
                radius: 16.0.into(),
            },
            text_color: Some(TEXT_PRIMARY),
            ..Default::default()
        });

        container(
            container(card)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(24),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.55))),
            ..Default::default()
        })
        .into()
    }

    fn step_dot(&self, target: OnboardingStep, current: OnboardingStep) -> Element<'_, Message> {
        let reached = match (target, current) {
            (OnboardingStep::Welcome, _) => true,
            (OnboardingStep::Connect, OnboardingStep::Welcome) => false,
            (OnboardingStep::Connect, _) => true,
            (OnboardingStep::Workspace, OnboardingStep::Welcome) => false,
            (OnboardingStep::Workspace, OnboardingStep::Connect) => false,
            (OnboardingStep::Workspace, _) => true,
            (OnboardingStep::Modes, OnboardingStep::Done) => true,
            (OnboardingStep::Modes, OnboardingStep::Welcome) => false,
            (OnboardingStep::Modes, OnboardingStep::Connect) => false,
            (OnboardingStep::Modes, OnboardingStep::Workspace) => false,
            (OnboardingStep::Modes, _) => true,
            (OnboardingStep::Done, OnboardingStep::Done) => true,
            (OnboardingStep::Done, _) => false,
        };
        if reached {
            container(horizontal_space())
                .width(10)
                .height(10)
                .style(pill_badge(ACCENT_BLUE))
                .into()
        } else {
            container(horizontal_space())
                .width(10)
                .height(10)
                .style(|_theme: &Theme| container::Style {
                    background: Some(Background::Color(TRANSPARENT)),
                    border: Border {
                        color: BORDER_HAIRLINE,
                        width: 1.0,
                        radius: 999.0.into(),
                    },
                    ..Default::default()
                })
                .into()
        }
    }

    fn view_onboarding_welcome(&self) -> Element<'_, Message> {
        column![
            container(
                text("GR").size(16).color(Color::WHITE)
            )
            .padding([8, 12])
            .style(highlight_box(ACCENT_BLUE)),
            text("Welcome to GitRutero").size(22).color(TEXT_PRIMARY),
            text("The 100% Rust Git & GitHub desktop. Let's set you up in 4 quick steps.")
                .size(13)
                .color(TEXT_MUTED),
        ]
        .align_x(Alignment::Center)
        .spacing(12)
        .into()
    }

    fn view_onboarding_connect(&self) -> Element<'_, Message> {
        column![
            text("🐙").size(36),
            text("Connect your GitHub account").size(22).color(TEXT_PRIMARY),
            text("Sign in with OAuth Device Flow or a Personal Access Token. You can also do this later from the top bar.")
                .size(13)
                .color(TEXT_MUTED),
        ]
        .align_x(Alignment::Center)
        .spacing(12)
        .into()
    }

    fn view_onboarding_workspace(&self) -> Element<'_, Message> {
        column![
            text("📁").size(36),
            text("Where are your projects?").size(22).color(TEXT_PRIMARY),
            text("We'll scan this folder for your Git repositories.")
                .size(13)
                .color(TEXT_MUTED),
            text_input("C:\\path\\to\\your\\projects", &self.onboarding_repo_path)
                .on_input(Message::OnboardingRepoPathInput)
                .style(dark_input)
                .padding(10)
                .size(13)
                .width(Length::Fill),
            text("Leave empty to keep your current workspace roots.")
                .size(11)
                .color(TEXT_MUTED),
        ]
        .align_x(Alignment::Center)
        .spacing(12)
        .width(Length::Fill)
        .into()
    }

    fn view_onboarding_modes(&self) -> Element<'_, Message> {
        let picked = self.onboarding_picked_mode;
        let mode_card = move |m: ComplexityMode, name: &'static str, desc: &'static str| {
            button(
                column![
                    text(name).size(15).color(TEXT_PRIMARY),
                    text(desc).size(11).color(TEXT_MUTED),
                ]
                .spacing(4)
                .align_x(Alignment::Center),
            )
            .on_press(Message::OnboardingPickMode(m))
            .style(interactive_card_btn(picked == m))
            .width(Length::Fill)
            .padding(14)
        };

        column![
            text("🎛️").size(36),
            text("Pick your flow").size(22).color(TEXT_PRIMARY),
            text("You can switch anytime from the top bar.")
                .size(13)
                .color(TEXT_MUTED),
            row![
                mode_card(ComplexityMode::Easy, "Easy", "Just the basics"),
                horizontal_space().width(12),
                mode_card(ComplexityMode::Flow, "Flow", "Everyday power"),
                horizontal_space().width(12),
                mode_card(ComplexityMode::Pro, "Pro", "Everything unlocked"),
            ]
            .width(Length::Fill)
            .align_y(Alignment::Center),
        ]
        .align_x(Alignment::Center)
        .spacing(12)
        .width(Length::Fill)
        .into()
    }

    fn view_onboarding_done(&self) -> Element<'_, Message> {
        column![
            text("✅").size(40),
            text("You're all set!").size(22).color(TEXT_PRIMARY),
            text("Your setup is saved. Change modes anytime from the top bar.")
                .size(13)
                .color(TEXT_MUTED),
        ]
        .align_x(Alignment::Center)
        .spacing(12)
        .into()
    }

    fn view_onboarding_footer(&self) -> Element<'_, Message> {
        let step = self.onboarding_step;

        let back_btn: Element<'_, Message> = match step {
            OnboardingStep::Welcome | OnboardingStep::Done => container(horizontal_space()).width(Length::Fill).into(),
            _ => button(text("Back").size(12))
                .on_press(Message::OnboardingBack)
                .style(secondary_btn)
                .padding([8, 16])
                .into(),
        };

        let next_btn: Element<'_, Message> = match step {
            OnboardingStep::Welcome => button(text("Get started →").size(12))
                .on_press(Message::OnboardingNext)
                .style(primary_btn)
                .padding([8, 16])
                .into(),
            OnboardingStep::Connect => button(text("Skip for now").size(12))
                .on_press(Message::OnboardingNext)
                .style(secondary_btn)
                .padding([8, 16])
                .into(),
            OnboardingStep::Workspace => button(text("Add & continue →").size(12))
                .on_press(Message::OnboardingNext)
                .style(primary_btn)
                .padding([8, 16])
                .into(),
            OnboardingStep::Modes => button(text("Finish").size(12))
                .on_press(Message::OnboardingNext)
                .style(primary_btn)
                .padding([8, 16])
                .into(),
            OnboardingStep::Done => button(text("Start exploring").size(12))
                .on_press(Message::OnboardingSkip)
                .style(primary_btn)
                .padding([8, 16])
                .into(),
        };

        row![
            back_btn,
            horizontal_space(),
            match step {
                OnboardingStep::Connect => Into::<Element<'_, Message>>::into(
                    row![
                        next_btn,
                        horizontal_space().width(12),
                        button(text("Connect GitHub").size(12))
                            .on_press(Message::ToggleAuthModal)
                            .style(primary_btn)
                            .padding([8, 16]),
                    ]
                    .spacing(0),
                ),
                _ => next_btn,
            },
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_topbar(&self) -> Element<'_, Message> {
        let account_label = self
            .store
            .active_account()
            .map(|a| format!("@{} • Vault ✓", a.username))
            .unwrap_or_else(|| "Sign in to GitHub".into());

        let unread = self.notifications.iter().filter(|n| n.unread).count();

        let mode_btn = |label: &'static str, m: ComplexityMode| {
            button(text(label).size(12))
                .on_press(Message::SetMode(m))
                .style(nav_btn(self.mode == m))
                .padding([4, 10])
        };

        let branch_picker: Element<'_, Message> = if self.branches.is_empty() {
            button(text(format!("⎇ {}", self.active_branch)).size(12).color(ACCENT_BLUE))
                .on_press(Message::Navigate(PageId::Graph))
                .style(secondary_btn)
                .padding([5, 10])
                .into()
        } else {
            pick_list(
                self.branches.as_slice(),
                Some(self.active_branch.clone()),
                Message::CheckoutBranch,
            )
            .text_size(12)
            .padding([5, 10])
            .into()
        };

        container(
            row![
                row![
                    container(text("GR").size(12).color(iced::Color::WHITE))
                        .padding([5, 8])
                        .style(highlight_box(ACCENT_BLUE)),
                    text("GitRutero").size(15),
                    button(text(format!("{} ▾", self.active_repo_name)).size(12))
                        .on_press(Message::TogglePalette)
                        .style(secondary_btn)
                        .padding([5, 10]),
                    branch_picker,
                    button(
                        text(if self.syncing { "⟳ Syncing..." } else { "⟳ Sync" })
                            .size(12),
                    )
                    .on_press(Message::TriggerFullSync)
                    .style(primary_btn)
                    .padding([5, 12]),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                horizontal_space(),
                row![
                    button(text("🔍 ⌘K").size(12).color(TEXT_MUTED))
                        .on_press(Message::TogglePalette)
                        .style(secondary_btn)
                        .padding([5, 10]),
                    row![
                        mode_btn("Easy", ComplexityMode::Easy),
                        mode_btn("Flow", ComplexityMode::Flow),
                        mode_btn("Pro", ComplexityMode::Pro),
                    ]
                    .spacing(3),
                    button(text(account_label).size(12))
                        .on_press(Message::ToggleAuthModal)
                        .style(secondary_btn)
                        .padding([5, 10]),
                    button(text(format!("🔔 {unread}")).size(12))
                        .on_press(Message::ToggleNotifDrawer)
                        .style(secondary_btn)
                        .padding([5, 10]),
                    button(text("◫").size(12))
                        .on_press(Message::ToggleInspector)
                        .style(nav_btn(self.show_inspector))
                        .padding([5, 9]),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 14])
        .style(sidebar_style)
        .into()
    }

    fn view_sidebar(&self) -> Element<'_, Message> {
        let mut items: Vec<(PageId, &str, String)> = vec![
            (PageId::Home, "⌂  Home / Daily Pulse", format!("{}", self.daily_work.total_commits)),
            (PageId::Changes, "☰  Changes & Hunks", format!("{}", self.changed_files.len())),
            (PageId::Graph, "⎇  Graph & Stacks", format!("{}", self.commits.len())),
            (PageId::PullRequests, "⇅  Pull Requests", format!("{}", self.prs.len())),
        ];
        if self.mode != ComplexityMode::Easy {
            items.push((PageId::Actions, "⚡  Actions / CI", format!("{}", self.ci_runs.len())));
        }
        items.push((PageId::SyncCenter, "☁  Repo Sync & Auth", format!("{}", self.repos.len())));
        if self.mode != ComplexityMode::Easy {
            items.push((PageId::MergeLab, "⑂  3-Way Merge Lab", format!("{}", self.conflicts.len())));
        }
        if self.mode == ComplexityMode::Pro {
            items.push((
                PageId::TimeMachine,
                "⟲  Time-Machine & Worktrees",
                format!("{}", self.worktrees.len()),
            ));
            items.push((
                PageId::ProfileAnalytics,
                "📊  Profile Analytics",
                format!("{}", self.store.total_archived_days()),
            ));
        }

        let mut nav_col = column![text("WORKSPACE").size(11).color(TEXT_MUTED)].spacing(6);
        for (id, label, badge) in items {
            nav_col = nav_col.push(
                button(
                    row![
                        text(label).size(13),
                        horizontal_space(),
                        text(badge).size(11).color(TEXT_MUTED),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 10])
                .style(nav_btn(self.page == id))
                .on_press(Message::Navigate(id)),
            );
        }

        let local_cnt = self.repos.iter().filter(|r| r.local_path.is_some()).count();
        let cloud_cnt = self.repos.iter().filter(|r| r.local_path.is_none()).count();
        let archived_days = self.store.total_archived_days();

        let daemon_dot = if self.syncing {
            ("⟳ Syncing", ACCENT_BLUE)
        } else if self.store.data.auto_sync_enabled {
            ("● Active", ACCENT_GREEN)
        } else {
            ("○ Paused", ACCENT_AMBER)
        };

        let daemon_card = container(
            column![
                row![
                    text("Auto-Sync").size(12),
                    horizontal_space(),
                    button(text(daemon_dot.0).size(11).color(daemon_dot.1))
                        .on_press(Message::ToggleAutoSync)
                        .style(secondary_btn)
                        .padding([2, 7]),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Local Repos").size(11).color(TEXT_MUTED),
                    horizontal_space(),
                    text(local_cnt.to_string()).size(11),
                ],
                row![
                    text("Cloud Only").size(11).color(TEXT_MUTED),
                    horizontal_space(),
                    text(cloud_cnt.to_string()).size(11),
                ],
                row![
                    text("Traffic Archive").size(11).color(TEXT_MUTED),
                    horizontal_space(),
                    text(format!("{archived_days} days")).size(11).color(ACCENT_BLUE),
                ],
            ]
            .spacing(5),
        )
        .padding(10)
        .style(canvas_box);

        container(
            column![nav_col, vertical_space(), daemon_card]
                .spacing(12)
                .height(Length::Fill),
        )
        .width(235)
        .height(Length::Fill)
        .padding(12)
        .style(sidebar_style)
        .into()
    }

    fn view_main_canvas(&self) -> Element<'_, Message> {
        match self.page {
            PageId::Home => self.view_home(),
            PageId::Changes => self.view_changes(),
            PageId::Graph => self.view_graph(),
            PageId::PullRequests => self.view_prs(),
            PageId::Actions => self.view_actions(),
            PageId::SyncCenter => self.view_sync_center(),
            PageId::MergeLab => self.view_merge_lab(),
            PageId::TimeMachine => self.view_time_machine(),
            PageId::ProfileAnalytics => self.view_profile_analytics(),
        }
    }

    fn view_home(&self) -> Element<'_, Message> {
        let mut series = aggregate_traffic_series(&self.store, self.time_range);
        let is_preview_data = series.len() < 2;
        if is_preview_data {
            let days = self.time_range.days().unwrap_or(30).clamp(7, 30);
            let today = Utc::now().date_naive();
            series = (0..days)
                .map(|i| {
                    let offset = (days - 1 - i) as i64;
                    let d = today - chrono::Duration::days(offset);
                    let wave = ((i as f32 * 0.55).sin() * 140.0 + 380.0 + i as f32 * 22.0) as u64;
                    TrafficDay {
                        date: d.format("%Y-%m-%d").to_string(),
                        views: wave,
                        unique_visitors: wave / 2,
                        clones: wave / 4,
                        unique_cloners: wave / 8,
                    }
                })
                .collect();
        }
        let total_views: u64 = series.iter().map(|d| d.views).sum();
        let total_clones: u64 = series.iter().map(|d| d.clones).sum();
        let total_stars: u32 = self.repos.iter().map(|r| r.stars).sum();

        let eased = ease_out_cubic(self.anim_progress);
        let disp_commits = ((self.daily_work.total_commits as f32) * eased).round() as usize;
        let disp_views = ((total_views as f32) * eased).round() as u64;
        let disp_clones = ((total_clones as f32) * eased).round() as u64;
        let disp_stars = ((total_stars as f32) * eased).round() as u32;

        let greeting = self
            .store
            .active_account()
            .map(|a| format!("Good day, @{} — Today's Work & Account Pulse", a.username))
            .unwrap_or_else(|| "Today's Work & Account Pulse (Sign in to sync live GitHub Traffic)".into());

        let range_btn = |r: TimeRange| {
            button(text(r.label()).size(12))
                .on_press(Message::SetTimeRange(r))
                .style(nav_btn(self.time_range == r))
                .padding([4, 10])
        };

        let kpi = |title: &'static str,
                   val: String,
                   sub: String,
                   accent: iced::Color,
                   pct: f32,
                   target_page: PageId| {
            button(
                column![
                    row![
                        text(title).size(12).color(TEXT_MUTED),
                        horizontal_space(),
                        text("→").size(12).color(accent),
                    ],
                    text(val).size(26).color(accent),
                    canvas(AnimatedBarProgram {
                        progress: pct * eased,
                        color: accent,
                        indeterminate: false,
                        anim_clock: self.anim_clock,
                    })
                    .width(Length::Fill)
                    .height(4),
                    text(sub).size(11).color(TEXT_MUTED),
                ]
                .spacing(6),
            )
            .on_press(Message::Navigate(target_page))
            .width(Length::FillPortion(1))
            .padding(14)
            .style(interactive_card_btn(false))
        };

        // Active WIP cards
        let mut wip_col = column![text("Today's Work & Resume Flow").size(14)].spacing(8);
        for repo in self.repos.iter().filter(|r| r.local_path.is_some()).take(3) {
            let dirty = repo.dirty_files;
            let status_txt = if dirty > 0 {
                format!("{dirty} uncommitted")
            } else if repo.ahead > 0 {
                format!("↑{} unpushed", repo.ahead)
            } else {
                "Clean".into()
            };
            wip_col = wip_col.push(
                container(
                    row![
                        column![
                            text(repo.full_name.clone()).size(13).font(Font::MONOSPACE),
                            text(format!("Branch {} • {}", repo.branch, status_txt))
                                .size(11)
                                .color(TEXT_MUTED),
                        ]
                        .spacing(3),
                        horizontal_space(),
                        button(text("Open Changes").size(12))
                            .on_press(Message::SelectRepo(repo.full_name.clone()))
                            .style(primary_btn)
                            .padding([5, 10]),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(10)
                .style(canvas_box),
            );
        }
        if self.daily_work.commits.is_empty() {
            wip_col = wip_col.push(
                text("No commits authored today yet across local repos.")
                    .size(12)
                    .color(TEXT_MUTED),
            );
        } else {
            for c in self.daily_work.commits.iter().take(3) {
                wip_col = wip_col.push(
                    text(format!("• [{}] {}: {}", c.sha, c.repo_name, c.message))
                        .size(12)
                        .color(TEXT_PRIMARY),
                );
            }
        }

        let referrers_line = {
            let mut refs: Vec<(String, u64)> = self
                .store
                .data
                .analytics
                .values()
                .flat_map(|a| a.referrers.iter().map(|r| (r.referrer.clone(), r.count)))
                .collect();
            refs.sort_by(|a, b| b.1.cmp(&a.1));
            if refs.is_empty() {
                "Top Referrers: github.com, search, direct (live once synced)".to_string()
            } else {
                let top: Vec<String> = refs
                    .into_iter()
                    .take(3)
                    .map(|(r, c)| format!("{r} ({c})"))
                    .collect();
                format!("Top Referrers: {}", top.join(" • "))
            }
        };

        let chart_card = container(
            column![
                row![
                    text(format!("Views & Clones ({}) — Archived >14d", self.time_range.label())).size(14),
                    horizontal_space(),
                    text("● Views").size(11).color(ACCENT_BLUE),
                    text("  ● Clones").size(11).color(ACCENT_GREEN),
                ]
                .align_y(Alignment::Center),
                canvas(TrafficChartProgram {
                    series,
                    reveal_progress: self.anim_progress,
                    anim_clock: self.anim_clock,
                    selected_date: self.selected_traffic_day.clone(),
                    is_preview_data,
                    on_select_day: Message::SelectTrafficDay,
                })
                .width(Length::Fill)
                .height(185),
                text(referrers_line).size(11).color(TEXT_MUTED),
            ]
            .spacing(8),
        )
        .width(Length::FillPortion(7))
        .padding(14)
        .style(surface_card);

        let heat_counts: Vec<u32> = (0..56)
            .map(|i| ((i * 3 + self.daily_work.total_commits) % 11) as u32)
            .collect();

        let heat_subtitle = if let Some((idx, cnt)) = self.selected_heatmap_cell {
            let days_ago = 55usize.saturating_sub(idx);
            format!("Selected ({}d ago): {} commits", days_ago, cnt)
        } else {
            format!("{} commits today", self.daily_work.total_commits)
        };

        let heatmap_card = container(
            column![
                row![
                    text("Contribution & Activity Heatmap").size(14),
                    horizontal_space(),
                    text(heat_subtitle)
                        .size(11)
                        .color(ACCENT_BLUE),
                ],
                canvas(HeatmapProgram {
                    counts: heat_counts,
                    reveal_progress: self.anim_progress,
                    selected_cell: self.selected_heatmap_cell.map(|(i, _)| i),
                    anim_clock: self.anim_clock,
                    on_select_cell: Message::SelectHeatmapCell,
                })
                .width(Length::Fill)
                .height(125),
            ]
            .spacing(8),
        )
        .width(Length::FillPortion(6))
        .padding(14)
        .style(surface_card);

        let local_total = self.repos.iter().filter(|r| r.local_path.is_some()).count();
        let cloud_total = self.repos.iter().filter(|r| r.local_path.is_none()).count();

        let mut top_repos = column![
            row![
                text("Cloud & Local Repositories").size(14),
                horizontal_space(),
                button(text("View All →").size(11).color(ACCENT_BLUE))
                    .on_press(Message::Navigate(PageId::SyncCenter))
                    .style(secondary_btn)
                    .padding([3, 8]),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        for r in self.repos.iter().take(4) {
            let archived_clones: u64 = self
                .store
                .data
                .analytics
                .get(&r.full_name)
                .map(|a| a.daily.values().map(|d| d.clones).sum())
                .unwrap_or(0);
            let is_cloud = r.local_path.is_none();
            let badge_color = if is_cloud { ACCENT_BLUE } else { ACCENT_GREEN };
            let badge_txt = if is_cloud { "☁ Cloud" } else { "● Local" };
            let action = if is_cloud {
                button(text("Clone").size(11))
                    .on_press(Message::CloneCloudRepo(r.full_name.clone()))
                    .style(primary_btn)
                    .padding([3, 9])
            } else {
                button(text("Open").size(11))
                    .on_press(Message::SelectRepo(r.full_name.clone()))
                    .style(secondary_btn)
                    .padding([3, 9])
            };
            top_repos = top_repos.push(
                container(
                    row![
                        container(text(badge_txt).size(10))
                            .padding([2, 7])
                            .style(pill_badge(badge_color)),
                        text(r.full_name.clone()).size(12).font(Font::MONOSPACE),
                        horizontal_space(),
                        text(format!("★ {} • {} cln", r.stars, archived_clones))
                            .size(11)
                            .color(TEXT_MUTED),
                        action,
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([7, 10])
                .style(canvas_box),
            );
        }

        column![
            row![
                column![
                    text(greeting).size(18),
                    text(format!(
                        "{} local & GitHub repositories • {} archived traffic days",
                        self.repos.len(),
                        self.store.total_archived_days()
                    ))
                    .size(12)
                    .color(TEXT_MUTED),
                ]
                .spacing(3),
                horizontal_space(),
                row![
                    range_btn(TimeRange::Days7),
                    range_btn(TimeRange::Days30),
                    range_btn(TimeRange::Days90),
                    range_btn(TimeRange::Year1),
                    range_btn(TimeRange::AllTime),
                ]
                .spacing(4),
                button(text("📋 Copy Standup").size(12))
                    .on_press(Message::CopyStandup)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("📊 Profile Analytics").size(12))
                    .on_press(Message::Navigate(PageId::ProfileAnalytics))
                    .style(secondary_btn)
                    .padding([6, 12]),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            row![
                kpi(
                    "Commits Today",
                    disp_commits.to_string(),
                    format!("+{} / -{} lines", self.daily_work.additions, self.daily_work.deletions),
                    ACCENT_GREEN,
                    0.75,
                    PageId::Changes,
                ),
                kpi(
                    if is_preview_data { "Views (Preview)" } else { "Views (Archived)" },
                    disp_views.to_string(),
                    if is_preview_data { "Sign in for live GitHub".into() } else { "Persisted >14 days".into() },
                    ACCENT_BLUE,
                    0.88,
                    PageId::SyncCenter,
                ),
                kpi(
                    if is_preview_data { "Clones (Preview)" } else { "Clones (Archived)" },
                    disp_clones.to_string(),
                    "Local permanent archive".into(),
                    ACCENT_PURPLE,
                    0.62,
                    PageId::SyncCenter,
                ),
                kpi(
                    "Repos (Local / Cloud)",
                    format!("{} / {}", local_total, cloud_total),
                    format!("{}★ total stars", disp_stars),
                    ACCENT_AMBER,
                    0.70,
                    PageId::SyncCenter,
                ),
            ]
            .spacing(12),
            row![
                container(wip_col)
                    .width(Length::FillPortion(5))
                    .padding(14)
                    .style(surface_card),
                chart_card,
            ]
            .spacing(12),
            row![
                heatmap_card,
                container(top_repos)
                    .width(Length::FillPortion(6))
                    .padding(14)
                    .style(surface_card),
            ]
            .spacing(12),
        ]
        .spacing(14)
        .into()
    }

    fn view_changes(&self) -> Element<'_, Message> {
        let mut files_col = column![
            row![
                button(text("Classic Staging").size(12))
                    .on_press(Message::ToggleStagingView(false))
                    .style(nav_btn(!self.virtual_lanes_mode))
                    .padding([5, 10]),
                button(text("Virtual Lanes").size(12))
                    .on_press(Message::ToggleStagingView(true))
                    .style(nav_btn(self.virtual_lanes_mode))
                    .padding([5, 10]),
            ]
            .spacing(6),
            row![
                button(text("Stage All").size(11))
                    .on_press(Message::StageAllFiles)
                    .style(pill_btn(ACCENT_GREEN))
                    .padding([4, 10]),
                button(text("Unstage All").size(11))
                    .on_press(Message::UnstageAllFiles)
                    .style(secondary_btn)
                    .padding([4, 10]),
                horizontal_space(),
                text(format!("{} changed", self.changed_files.len()))
                    .size(11)
                    .color(TEXT_MUTED),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        if self.changed_files.is_empty() {
            files_col = files_col.push(
                text("Working tree is clean! Edit any file in this repo to see live hunks.")
                    .size(12)
                    .color(TEXT_MUTED),
            );
        } else {
            for f in &self.changed_files {
                let selected = self
                    .selected_file
                    .as_ref()
                    .is_some_and(|(p, s)| p == &f.path && *s == f.staged);
                let action_btn = if f.staged {
                    button(text("Unstage").size(11))
                        .on_press(Message::UnstageFile(f.path.clone()))
                        .style(pill_btn(ACCENT_AMBER))
                        .padding([3, 8])
                } else {
                    button(text("Stage").size(11))
                        .on_press(Message::StageFile(f.path.clone()))
                        .style(pill_btn(ACCENT_GREEN))
                        .padding([3, 8])
                };

                let lane_prefix = if self.virtual_lanes_mode {
                    format!("[{}] ", f.virtual_lane)
                } else {
                    String::new()
                };

                files_col = files_col.push(
                    button(
                        row![
                            text(format!("{}{} {}", lane_prefix, f.status_code, f.path))
                                .size(12)
                                .font(Font::MONOSPACE),
                            horizontal_space(),
                            text(format!("+{} -{}", f.additions, f.deletions))
                                .size(11)
                                .color(if f.staged { ACCENT_GREEN } else { ACCENT_AMBER }),
                            button(text("→ Lane").size(11))
                                .on_press(Message::CycleVirtualLane(f.path.clone()))
                                .style(secondary_btn)
                                .padding([3, 6]),
                            action_btn,
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([7, 9])
                    .style(nav_btn(selected))
                    .on_press(Message::SelectChangedFile(f.path.clone(), f.staged)),
                );
            }
        }

        let composer = container(
            column![
                row![
                    button(text("feat").size(11))
                        .on_press(Message::SetCommitPrefix("feat".into()))
                        .style(secondary_btn)
                        .padding([3, 8]),
                    button(text("fix").size(11))
                        .on_press(Message::SetCommitPrefix("fix".into()))
                        .style(secondary_btn)
                        .padding([3, 8]),
                    button(text("refactor").size(11))
                        .on_press(Message::SetCommitPrefix("refactor".into()))
                        .style(secondary_btn)
                        .padding([3, 8]),
                    button(text("docs").size(11))
                        .on_press(Message::SetCommitPrefix("docs".into()))
                        .style(secondary_btn)
                        .padding([3, 8]),
                ]
                .spacing(6),
                text_input("Commit summary...", &self.commit_summary)
                    .on_input(Message::CommitSummaryChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(13),
                text_input("Optional description or Co-authored-by...", &self.commit_desc)
                    .on_input(Message::CommitDescChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(12),
                row![
                    button(text(if self.amend_commit { "✓ Amend" } else { "☐ Amend" }).size(11))
                        .on_press(Message::ToggleAmend(!self.amend_commit))
                        .style(secondary_btn)
                        .padding([4, 8]),
                    horizontal_space(),
                    button(text("Push ↑").size(12))
                        .on_press(Message::PushBranch)
                        .style(secondary_btn)
                        .padding([6, 10]),
                    button(text("Commit").size(12))
                        .on_press(Message::SubmitCommit)
                        .style(primary_btn)
                        .padding([6, 14]),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(8),
        )
        .padding(12)
        .style(surface_card);

        let mut diff_col = column![
            row![
                text(
                    self.current_diff
                        .as_ref()
                        .map(|d| d.path.as_str())
                        .unwrap_or("Select a file to inspect diff")
                )
                .size(13)
                .font(Font::MONOSPACE),
                horizontal_space(),
                button(text("Copy Diff").size(11))
                    .on_press(Message::CopyCurrentDiff)
                    .style(secondary_btn)
                    .padding([4, 8]),
                button(text("Unified").size(11))
                    .on_press(Message::ToggleSplitDiff(false))
                    .style(nav_btn(!self.split_diff_mode))
                    .padding([4, 8]),
                button(text("Side-by-Side").size(11))
                    .on_press(Message::ToggleSplitDiff(true))
                    .style(nav_btn(self.split_diff_mode))
                    .padding([4, 8]),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        if let Some(ref diff) = self.current_diff {
            for (idx, hunk) in diff.hunks.iter().enumerate() {
                let mut hbox = column![
                    row![
                        text(hunk.header.clone()).size(12).font(Font::MONOSPACE).color(ACCENT_BLUE),
                        horizontal_space(),
                        button(text("+ Stage Hunk").size(11))
                            .on_press(Message::StageHunk(idx))
                            .style(pill_btn(ACCENT_GREEN))
                            .padding([3, 8]),
                        button(text("✂ Split").size(11))
                            .on_press(Message::SplitHunk(idx))
                            .style(secondary_btn)
                            .padding([3, 8]),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                ]
                .spacing(3);

                if self.split_diff_mode {
                    // Side-by-side diff view with word-level highlighting
                    let rows = gitrutero_diff::side_by_side_rows(hunk);
                    for (row_idx, row) in rows.iter().enumerate() {
                        let mut row_content = row![].spacing(2).align_y(Alignment::Center);

                        // Left (old) side
                        if let Some((line_no, ref content, is_removed)) = row.left {
                            let bg_color = if is_removed { ACCENT_RED_DIM } else { TRANSPARENT };
                            let text_color = if is_removed { ACCENT_RED } else { TEXT_PRIMARY };

                            // Check for word-level changes
                            let word_diff = row.right.as_ref().map(|right| {
                                if is_removed {
                                    gitrutero_diff::word_diff_bounds(content, &right.1)
                                } else {
                                    (0, content.len(), 0, 0)
                                }
                            });

                            let left_text = if let Some((s, e, _, _)) = word_diff {
                                if e > s {
                                    // Highlight changed portion
                                    container(
                                        row![
                                            text(content[..s].to_string()).size(12).font(Font::MONOSPACE).color(text_color),
                                            text(content[s..e].to_string()).size(12).font(Font::MONOSPACE).color(ACCENT_RED),
                                            text(content[e..].to_string()).size(12).font(Font::MONOSPACE).color(text_color),
                                        ].spacing(0)
                                    )
                                    .padding([1, 6])
                                    .style(move |_| container::Style {
                                        background: Some(Background::Color(bg_color)),
                                        ..Default::default()
                                    })
                                } else {
                                    container(
                                        text(format!("{:>4} {}", line_no, content))
                                            .size(12)
                                            .font(Font::MONOSPACE)
                                            .color(text_color)
                                    )
                                    .padding([1, 6])
                                    .style(move |_| container::Style {
                                        background: Some(Background::Color(bg_color)),
                                        ..Default::default()
                                    })
                                }
                            } else {
                                container(
                                    text(format!("{:>4} {}", line_no, content))
                                        .size(12)
                                        .font(Font::MONOSPACE)
                                        .color(text_color)
                                )
                                .padding([1, 6])
                                .style(move |_| container::Style {
                                    background: Some(Background::Color(bg_color)),
                                    ..Default::default()
                                })
                            };

                            row_content = row_content.push(
                                container(left_text)
                                    .width(Length::FillPortion(1))
                                    .padding([0, 4])
                            );
                        } else {
                            row_content = row_content.push(
                                container(text("").size(12).font(Font::MONOSPACE))
                                    .width(Length::FillPortion(1))
                                    .padding([1, 6])
                            );
                        }

                        // Right (new) side
                        if let Some((line_no, ref content, is_added)) = row.right {
                            let bg_color = if is_added { ACCENT_GREEN_DIM } else { TRANSPARENT };
                            let text_color = if is_added { ACCENT_GREEN } else { TEXT_PRIMARY };

                            // Check for word-level changes
                            let word_diff = row.left.as_ref().map(|left| {
                                if is_added {
                                    gitrutero_diff::word_diff_bounds(&left.1, content)
                                } else {
                                    (0, 0, 0, content.len())
                                }
                            });

                            let right_text = if let Some((_, _, s, e)) = word_diff {
                                if e > s {
                                    container(
                                        row![
                                            text(content[..s].to_string()).size(12).font(Font::MONOSPACE).color(text_color),
                                            text(content[s..e].to_string()).size(12).font(Font::MONOSPACE).color(ACCENT_GREEN),
                                            text(content[e..].to_string()).size(12).font(Font::MONOSPACE).color(text_color),
                                        ].spacing(0)
                                    )
                                    .padding([1, 6])
                                    .style(move |_| container::Style {
                                        background: Some(Background::Color(bg_color)),
                                        ..Default::default()
                                    })
                                } else {
                                    container(
                                        text(format!("{:>4} {}", line_no, content))
                                            .size(12)
                                            .font(Font::MONOSPACE)
                                            .color(text_color)
                                    )
                                    .padding([1, 6])
                                    .style(move |_| container::Style {
                                        background: Some(Background::Color(bg_color)),
                                        ..Default::default()
                                    })
                                }
                            } else {
                                container(
                                    text(format!("{:>4} {}", line_no, content))
                                        .size(12)
                                        .font(Font::MONOSPACE)
                                        .color(text_color)
                                )
                                .padding([1, 6])
                                .style(move |_| container::Style {
                                    background: Some(Background::Color(bg_color)),
                                    ..Default::default()
                                })
                            };

                            row_content = row_content.push(
                                container(right_text)
                                    .width(Length::FillPortion(1))
                                    .padding([0, 4])
                            );
                        } else {
                            row_content = row_content.push(
                                container(text("").size(12).font(Font::MONOSPACE))
                                    .width(Length::FillPortion(1))
                                    .padding([1, 6])
                            );
                        }

                        // Single-line stage button for each side-by-side row
                        let stage_row_btn = button(text("⊞").size(10))
                            .on_press(Message::StageSingleLine(idx, row_idx))
                            .style(secondary_btn)
                            .padding([1, 4]);

                        hbox = hbox.push(
                            row![row_content, horizontal_space(), stage_row_btn]
                                .spacing(4)
                                .align_y(Alignment::Center)
                        );
                    }
                } else {
                    // Unified diff view (original)
                    for line in hunk.lines.iter().take(60) {
                        let (prefix, color) = match line.kind {
                            DiffLineKind::Added => ("+", ACCENT_GREEN),
                            DiffLineKind::Removed => ("-", ACCENT_RED),
                            DiffLineKind::Context => (" ", TEXT_MUTED),
                        };
                        hbox = hbox.push(
                            text(format!(
                                "{:>4} {:>4} {prefix} {}",
                                line.old_line.map(|n| n.to_string()).unwrap_or_default(),
                                line.new_line.map(|n| n.to_string()).unwrap_or_default(),
                                line.content
                            ))
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(color),
                        );
                    }
                }
                diff_col = diff_col.push(container(hbox).padding(10).style(canvas_box));
            }
        }

        row![
            column![
                container(files_col).padding(12).style(surface_card),
                composer,
            ]
            .spacing(12)
            .width(Length::FillPortion(4)),
            container(diff_col)
                .width(Length::FillPortion(7))
                .padding(14)
                .style(surface_card),
        ]
        .spacing(12)
        .into()
    }

    fn view_graph(&self) -> Element<'_, Message> {
        let mut branch_list = column![
            text("Branches & Stacks").size(14),
            row![
                text_input("New branch...", &self.new_branch_name)
                    .on_input(Message::NewBranchChanged)
                    .style(dark_input)
                    .padding(6)
                    .size(12),
                button(text("+").size(12))
                    .on_press(Message::CreateBranch)
                    .style(primary_btn)
                    .padding([6, 10]),
            ]
            .spacing(6),
        ]
        .spacing(8);

        for b in &self.branches {
            let active = b == &self.active_branch;
            branch_list = branch_list.push(
                button(text(format!("⎇ {b}")).size(12).font(Font::MONOSPACE))
                    .width(Length::Fill)
                    .padding([6, 8])
                    .style(nav_btn(active))
                    .on_press(Message::CheckoutBranch(b.clone())),
            );
        }

        let mut main_content = column![
            row![
                text("Visual Metro Commit Graph & Branches").size(18),
                horizontal_space(),
                button(
                    text(if self.blast_preview {
                        "👁 Blast Radius Preview: ON"
                    } else {
                        "👁 Preview Rebase Blast Radius"
                    })
                    .size(12),
                )
                .on_press(Message::ToggleBlastPreview)
                .style(pill_btn(ACCENT_AMBER))
                .padding([6, 12]),
                button(text("⇄ Compare Refs").size(12))
                    .on_press(Message::ShowCompareRefsModal)
                    .style(secondary_btn)
                    .padding([6, 10]),
                button(text("⟳ Interactive Rebase").size(12))
                    .on_press(Message::ShowInteractiveRebaseModal)
                    .style(pill_btn(ACCENT_PURPLE))
                    .padding([6, 10]),
                button(text("👮 Blame Inspector").size(12))
                    .on_press(Message::ShowBlameInspector("".to_string()))
                    .style(secondary_btn)
                    .padding([6, 10]),
                button(text("📦 Stashes").size(12))
                    .on_press(Message::ShowStashesPanel)
                    .style(secondary_btn)
                    .padding([6, 10]),
                button(text("Pull FF").size(12))
                    .on_press(Message::PullBranch)
                    .style(secondary_btn)
                    .padding([6, 10]),
                button(text("Push ↑").size(12))
                    .on_press(Message::PushBranch)
                    .style(primary_btn)
                    .padding([6, 10]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                container(branch_list)
                    .width(Length::FillPortion(3))
                    .padding(12)
                    .style(surface_card),
                container(
                    canvas(MetroGraphProgram {
                        commits: self.commits.clone(),
                        selected_sha: self.selected_commit_sha.clone(),
                        blast_preview: self.blast_preview,
                        reveal_progress: self.anim_progress,
                        anim_clock: self.anim_clock,
                        on_select_commit: Message::SelectCommit,
                    })
                    .width(Length::Fill)
                    .height(540),
                )
                .width(Length::FillPortion(8))
                .padding(12)
                .style(surface_card),
            ]
            .spacing(12),
        ]
        .spacing(12);

        // Compare Refs Modal
        if self.show_compare_refs_modal {
            main_content = main_content.push(self.view_compare_refs_modal());
        }

        // Interactive Rebase Modal
        if self.show_interactive_rebase_modal {
            main_content = main_content.push(self.view_interactive_rebase_modal());
        }

        // Blame Inspector
        if self.show_blame_inspector {
            main_content = main_content.push(self.view_blame_inspector());
        }

        // Stashes Panel
        if self.show_stashes_panel {
            main_content = main_content.push(self.view_stashes_panel());
        }

        main_content.into()
    }

    fn view_prs(&self) -> Element<'_, Message> {
        // GitHub Hub tabs: Pull Requests | Issues | Releases | DevHub Stream
        let is_prs_tab = !self.show_issues_tab && !self.show_releases_tab && !self.show_devhub_stream;
        let tab_bar = row![
            button(text("⇅ Pull Requests").size(12))
                .on_press(Message::ShowIssuesTab) // Toggle issues off to show PRs
                .style(nav_btn(is_prs_tab))
                .padding([6, 12]),
            button(text("🐛 Issues").size(12))
                .on_press(Message::ShowIssuesTab)
                .style(nav_btn(self.show_issues_tab))
                .padding([6, 12]),
            button(text("📦 Releases").size(12))
                .on_press(Message::ShowReleasesTab)
                .style(nav_btn(self.show_releases_tab))
                .padding([6, 12]),
            button(text("🌊 DevHub Stream").size(12))
                .on_press(Message::ShowDevHubStream)
                .style(nav_btn(self.show_devhub_stream))
                .padding([6, 12]),
        ]
        .spacing(4);

        let content = if self.show_issues_tab {
            self.view_issues_tab()
        } else if self.show_releases_tab {
            self.view_releases_tab()
        } else if self.show_devhub_stream {
            self.view_devhub_stream_tab()
        } else {
            self.view_prs_tab()
        };

        column![
            row![
                text("GitHub Hub").size(18),
                horizontal_space(),
                button(text("⟳ Refresh").size(12))
                    .on_press(Message::RefreshGitHubRepoData)
                    .style(primary_btn)
                    .padding([6, 12]),
            ],
            tab_bar,
            content,
        ]
        .spacing(12)
        .into()
    }

    fn view_prs_tab(&self) -> Element<'_, Message> {
        let mut list = column![text("Open Pull Requests").size(14)].spacing(8);
        if self.prs.is_empty() {
            list = list.push(
                text("Sign in with GitHub and select a GitHub repo to load Pull Requests.")
                    .size(12)
                    .color(TEXT_MUTED),
            );
        } else {
            for pr in &self.prs {
                let active = self.selected_pr == Some(pr.number);
                list = list.push(
                    button(
                        column![
                            text(format!("#{} {}", pr.number, pr.title)).size(13),
                            text(format!("@{} • {} → {}", pr.author, pr.head_ref, pr.base_ref))
                                .size(11)
                                .color(TEXT_MUTED),
                        ]
                        .spacing(3),
                    )
                    .width(Length::Fill)
                    .padding(10)
                    .style(nav_btn(active))
                    .on_press(Message::SelectPr(pr.number)),
                );
            }
        }

        let detail = if let Some(pr) = self.prs.iter().find(|p| Some(p.number) == self.selected_pr) {
            column![
                text(format!("PR #{}: {}", pr.number, pr.title)).size(16),
                text(format!("{} → {} • by @{}", pr.head_ref, pr.base_ref, pr.author))
                    .size(12)
                    .color(ACCENT_BLUE),
                text(if pr.body.is_empty() { "No PR description provided." } else { &pr.body })
                    .size(12)
                    .color(TEXT_MUTED),
                text_input("Write inline review comment or suggestion...", &self.review_comment)
                    .on_input(Message::ReviewCommentChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(12),
                row![
                    button(text("± Insert Suggestion").size(12))
                        .on_press(Message::InsertSuggestion)
                        .style(secondary_btn)
                        .padding([6, 10]),
                    button(text("Comment").size(12))
                        .on_press(Message::SubmitPrReview("COMMENT".into()))
                        .style(secondary_btn)
                        .padding([6, 10]),
                    button(text("✓ Approve PR").size(12))
                        .on_press(Message::SubmitPrReview("APPROVE".into()))
                        .style(pill_btn(ACCENT_GREEN))
                        .padding([6, 12]),
                ]
                .spacing(8),
            ]
            .spacing(10)
        } else {
            column![text("Select a Pull Request to inspect & review").size(13).color(TEXT_MUTED)]
        };

        column![
            row![
                container(list)
                    .width(Length::FillPortion(4))
                    .padding(12)
                    .style(surface_card),
                container(detail)
                    .width(Length::FillPortion(7))
                    .padding(14)
                    .style(surface_card),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .into()
    }

    fn view_issues_tab(&self) -> Element<'_, Message> {
        let mut list = column![
            text("Issues").size(14),
            text_input("Filter (is:open, label:bug, assignee:me...)", &self.issue_filter)
                .on_input(Message::IssueFilterChanged)
                .style(dark_input)
                .padding(8)
                .size(12),
        ]
        .spacing(8);

        if self.issues.is_empty() {
            list = list.push(
                container(text("Click 'Issues' tab to load issues from GitHub").size(12).color(TEXT_MUTED))
                    .padding(20)
                    .style(canvas_box),
            );
        } else {
            for issue in &self.issues {
                let state_color = if issue.state == "open" { ACCENT_GREEN } else { ACCENT_RED };
                list = list.push(
                    container(
                        row![
                            text(format!("#{}", issue.number)).size(12).font(Font::MONOSPACE).color(TEXT_MUTED),
                            text(issue.title.clone()).size(13),
                            horizontal_space(),
                            container(text(issue.state.to_uppercase()).size(9))
                                .padding([1, 6])
                                .style(pill_badge(state_color)),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 12])
                    .style(canvas_box),
                );
            }
        }

        // Create issue form
        let create_form = column![
            text("Create New Issue").size(14).color(ACCENT_BLUE),
            text_input("Issue title", &self.issue_title)
                .on_input(|s| Message::IssueFilterChanged(s)) // reuse or add dedicated
                .style(dark_input)
                .padding(8)
                .size(12),
            text_input("Issue body (markdown)", &self.issue_body)
                .on_input(|s| Message::IssueFilterChanged(s)) // reuse or add dedicated
                .style(dark_input)
                .padding(8)
                .size(12),
            button(text("Create Issue").size(12))
                .on_press(Message::CreateIssue(self.issue_title.clone(), self.issue_body.clone()))
                .style(primary_btn)
                .padding([6, 12]),
        ]
        .spacing(8);

        column![list, container(horizontal_space()).height(1).style(highlight_box(BORDER_HAIRLINE)), create_form]
            .spacing(16)
            .into()
    }

    fn view_releases_tab(&self) -> Element<'_, Message> {
        let mut list = column![text("Releases").size(14)].spacing(8);

        if self.releases.is_empty() {
            list = list.push(
                container(text("Click 'Releases' tab to load releases from GitHub").size(12).color(TEXT_MUTED))
                    .padding(20)
                    .style(canvas_box),
            );
        } else {
            for rel in &self.releases {
                let draft_badge = if rel.draft { " (Draft)" } else { "" };
                let prerelease_badge = if rel.prerelease { " (Pre-release)" } else { "" };
                list = list.push(
                    container(
                        row![
                            text(rel.tag_name.clone()).size(12).font(Font::MONOSPACE).color(ACCENT_BLUE),
                            text(rel.name.clone()).size(13),
                            horizontal_space(),
                            text(format!("★ {} • {}{}{}", rel.total_downloads, draft_badge, prerelease_badge, rel.published_at))
                                .size(11)
                                .color(TEXT_MUTED),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 12])
                    .style(canvas_box),
                );
            }
        }

        // Create release form
        let create_form = column![
            text("Create New Release").size(14).color(ACCENT_BLUE),
            text_input("Tag (e.g. v1.0.0)", &self.release_tag)
                .on_input(Message::ReleaseTagChanged)
                .style(dark_input)
                .padding(8)
                .size(12),
            text_input("Release title", &self.release_name)
                .on_input(Message::ReleaseNameChanged)
                .style(dark_input)
                .padding(8)
                .size(12),
            text_input("Release notes (markdown)", &self.release_body)
                .on_input(Message::ReleaseBodyChanged)
                .style(dark_input)
                .padding(8)
                .size(12),
            row![
                checkbox("Draft", self.release_draft).on_toggle(Message::ReleaseDraftChanged).text_size(12),
                checkbox("Pre-release", self.release_prerelease).on_toggle(Message::ReleasePrereleaseChanged).text_size(12),
            ]
            .spacing(16),
            button(text("Create Release").size(12))
                .on_press(Message::CreateRelease)
                .style(primary_btn)
                .padding([6, 12]),
        ]
        .spacing(8);

        column![list, container(horizontal_space()).height(1).style(highlight_box(BORDER_HAIRLINE)), create_form]
            .spacing(16)
            .into()
    }

    fn view_devhub_stream_tab(&self) -> Element<'_, Message> {
        let mut list = column![text("DevHub Stream — Unified Activity Feed").size(14)].spacing(8);
        if self.devhub_items.is_empty() {
            list = list.push(
                container(text("Click 'DevHub Stream' tab to load unified activity from GitHub").size(12).color(TEXT_MUTED))
                    .padding(20)
                    .style(canvas_box),
            );
        } else {
            for item in &self.devhub_items {
                let kind_icon = match item.kind.as_str() {
                    "pr" => "⇅",
                    "issue" => "🐛",
                    "release" => "📦",
                    "commit" => "✎",
                    "action" => "⚡",
                    _ => "•",
                };
                list = list.push(
                    container(
                        row![
                            text(kind_icon).size(14),
                            column![
                                text(item.title.clone()).size(13),
                                text(format!("@{} • {} • #{}", item.author, item.repo_full_name, item.number.unwrap_or(0)))
                                    .size(11)
                                    .color(TEXT_MUTED),
                            ]
                            .spacing(2),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Start),
                    )
                    .padding([8, 12])
                    .style(canvas_box),
                );
            }
        }
        list.into()
    }

    fn view_actions(&self) -> Element<'_, Message> {
        let mut runs_col = column![text("GitHub Actions Runs").size(14)].spacing(8);
        if self.ci_runs.is_empty() {
            runs_col = runs_col.push(
                text("No workflow runs loaded yet (sign in and select a GitHub repo).")
                    .size(12)
                    .color(TEXT_MUTED),
            );
        } else {
            for r in &self.ci_runs {
                let active = self.selected_ci_run == Some(r.id);
                let ok = r.conclusion.as_deref() == Some("success");
                runs_col = runs_col.push(
                    button(
                        row![
                            text(if ok { "✓" } else { "●" })
                                .size(12)
                                .color(if ok { ACCENT_GREEN } else { ACCENT_AMBER }),
                            column![
                                text(r.name.clone()).size(13),
                                text(format!("{} • {}", r.branch, r.status))
                                    .size(11)
                                    .color(TEXT_MUTED),
                            ],
                        ]
                        .spacing(8),
                    )
                    .width(Length::Fill)
                    .padding(9)
                    .style(nav_btn(active))
                    .on_press(Message::SelectCiRun(r.id)),
                );
            }
        }

        let log_col = if let Some(run) = self.ci_runs.iter().find(|r| Some(r.id) == self.selected_ci_run) {
            let mut c = column![
                text(format!("Run #{}: {} ({})", run.id, run.name, run.branch)).size(15),
            ]
            .spacing(8);
            for j in &run.jobs {
                c = c.push(
                    container(
                        column![
                            text(format!("Job: {} • {}", j.name, j.duration_label)).size(13),
                            text(j.log_excerpt.join("\n")).size(12).font(Font::MONOSPACE).color(TEXT_MUTED),
                        ]
                        .spacing(4),
                    )
                    .padding(10)
                    .style(canvas_box),
                );
            }
            c
        } else {
            column![text("Select a workflow run to inspect jobs & logs").size(13).color(TEXT_MUTED)]
        };

        column![
            row![
                text("GitHub Actions & Live CI Console").size(18),
                horizontal_space(),
                button(text("⟳ Refresh Runs").size(12))
                    .on_press(Message::RefreshGitHubRepoData)
                    .style(primary_btn)
                    .padding([6, 12]),
            ],
            row![
                container(runs_col)
                    .width(Length::FillPortion(4))
                    .padding(12)
                    .style(surface_card),
                container(log_col)
                    .width(Length::FillPortion(7))
                    .padding(14)
                    .style(surface_card),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .into()
    }

    fn view_sync_center(&self) -> Element<'_, Message> {
        let mut rows_col = column![
            row![
                text("Repository").size(12).color(TEXT_MUTED).width(Length::FillPortion(4)),
                text("State").size(12).color(TEXT_MUTED).width(Length::FillPortion(2)),
                text("Branch").size(12).color(TEXT_MUTED).width(Length::FillPortion(2)),
                text("Auto-Sync Policy").size(12).color(TEXT_MUTED).width(Length::FillPortion(2)),
                text("Action").size(12).color(TEXT_MUTED).width(Length::FillPortion(2)),
            ]
            .padding([6, 10]),
        ]
        .spacing(6);

        let q = self.sync_search.to_lowercase();
        for r in self.repos.iter().filter(|r| {
            let matches_filter = match self.sync_filter {
                "local" => r.local_path.is_some(),
                "cloud" => r.local_path.is_none(),
                "attention" => r.dirty_files > 0 || r.behind > 0 || matches!(r.status, RepoSyncStatus::Error | RepoSyncStatus::DirtyBehind),
                _ => true,
            };
            let matches_q = q.is_empty() || r.full_name.to_lowercase().contains(&q);
            matches_filter && matches_q
        }) {
            let full_name = r.full_name.clone();
            let policy_picker = pick_list(
                &SyncPolicy::ALL[..],
                Some(r.policy),
                move |p| Message::SyncPolicyChanged(full_name.clone(), p),
            )
            .text_size(12);

            let action_btn = if r.local_path.is_some() {
                button(text("Open").size(12))
                    .on_press(Message::SelectRepo(r.full_name.clone()))
                    .style(secondary_btn)
                    .padding([4, 10])
            } else {
                button(text("Clone 1-Click").size(12))
                    .on_press(Message::CloneCloudRepo(r.full_name.clone()))
                    .style(primary_btn)
                    .padding([4, 10])
            };

            let state_color = match r.status {
                RepoSyncStatus::Synced => ACCENT_GREEN,
                RepoSyncStatus::CloudOnly => ACCENT_BLUE,
                RepoSyncStatus::DirtyBehind => ACCENT_AMBER,
                RepoSyncStatus::Error => ACCENT_RED,
                _ => TEXT_MUTED,
            };

            rows_col = rows_col.push(
                container(
                    row![
                        text(r.full_name.clone())
                            .size(12)
                            .font(Font::MONOSPACE)
                            .width(Length::FillPortion(4)),
                        container(
                            container(text(r.status.label()).size(11))
                                .padding([3, 9])
                                .style(pill_badge(state_color)),
                        )
                        .width(Length::FillPortion(2)),
                        text(format!("{} ↑{} ↓{}", r.branch, r.ahead, r.behind))
                            .size(12)
                            .font(Font::MONOSPACE)
                            .width(Length::FillPortion(2)),
                        container(policy_picker).width(Length::FillPortion(2)),
                        container(action_btn).width(Length::FillPortion(2)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([9, 10])
                .style(canvas_box),
            );
        }

        let helper_badge = if self.store.data.credential_helper_installed {
            "✓ git-credential-helper Active"
        } else {
            "git-credential-helper Not Installed"
        };

        let mut main_content = column![
            row![
                column![
                    text("Repo Sync Center & Credential Health").size(18),
                    text(format!(
                        "✓ {}  •  {}",
                        self.vault.backend_label(),
                        helper_badge
                    ))
                    .size(12)
                    .color(ACCENT_GREEN),
                ]
                .spacing(3),
                horizontal_space(),
                button(text("Accounts, OAuth & SSH").size(12))
                    .on_press(Message::ToggleAuthModal)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("⟳ Sync All Now").size(12))
                    .on_press(Message::TriggerFullSync)
                    .style(primary_btn)
                    .padding([6, 14]),
                button(text("⬇ Clone / Download Any Repo").size(12))
                    .on_press(Message::ShowUniversalCloneModal)
                    .style(pill_btn(ACCENT_PURPLE))
                    .padding([6, 12]),
                button(text("☰ Batch Org Mirror").size(12))
                    .on_press(Message::ShowBatchOrgMirrorModal)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("🏥 Profile Health Checklist").size(12))
                    .on_press(Message::ShowProfileHealthChecklist)
                    .style(pill_btn(ACCENT_GREEN))
                    .padding([6, 12]),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            container(
                row![
                    button(text("All").size(11))
                        .on_press(Message::SyncFilterChanged("all"))
                        .style(nav_btn(self.sync_filter == "all"))
                        .padding([4, 10]),
                    button(text("Local").size(11))
                        .on_press(Message::SyncFilterChanged("local"))
                        .style(nav_btn(self.sync_filter == "local"))
                        .padding([4, 10]),
                    button(text("Cloud Only").size(11))
                        .on_press(Message::SyncFilterChanged("cloud"))
                        .style(nav_btn(self.sync_filter == "cloud"))
                        .padding([4, 10]),
                    button(text("Needs Attention").size(11))
                        .on_press(Message::SyncFilterChanged("attention"))
                        .style(nav_btn(self.sync_filter == "attention"))
                        .padding([4, 10]),
                    horizontal_space(),
                    text_input("Filter repositories...", &self.sync_search)
                        .on_input(Message::SyncSearchChanged)
                        .style(dark_input)
                        .padding(6)
                        .width(240)
                        .size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ),
            container(rows_col).padding(12).style(surface_card),
        ]
        .spacing(12);

        // Universal Clone Modal
        if self.show_universal_clone_modal {
            main_content = main_content.push(self.view_universal_clone_modal());
        }

        // Batch Org Mirror Modal
        if self.show_batch_org_mirror_modal {
            main_content = main_content.push(self.view_batch_org_mirror_modal());
        }

        // Profile Health Checklist
        if self.show_profile_health_checklist {
            main_content = main_content.push(self.view_profile_health_checklist());
        }

        main_content.into()
    }

    fn view_universal_clone_modal(&self) -> Element<'_, Message> {
        static PROVIDERS: &[&str] = &["github.com", "gitlab.com", "bitbucket.org", "gitea.com", "codeberg.org", "dev.azure.com", "sourcehut.com"];
        let provider_picker = pick_list(
            PROVIDERS,
            Some("github.com"),
            |p| Message::CloneSourceChanged(format!("https://{}", p)),
        )
        .text_size(12);

        let content = column![
            row![
                text("Clone / Download Repository from Any Source").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowUniversalCloneModal)
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text("Supports GitHub, GHES, GitLab, Bitbucket, Gitea/Forgejo/Codeberg, Azure DevOps, SourceHut, custom SSH/HTTPS/file URLs, .zip/.tar.gz archives").size(11).color(TEXT_MUTED),
            row![
                text_input("Repository URL or owner/repo...", &self.clone_source_input)
                    .on_input(Message::CloneSourceChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(13)
                    .width(Length::FillPortion(4)),
                container(provider_picker).width(Length::FillPortion(1)),
            ]
            .spacing(8),
            row![
                text_input("Depth (0 = full)", &self.clone_depth_input)
                    .on_input(Message::CloneDepthChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(12)
                    .width(120),
                horizontal_space(),
                checkbox("Recurse Submodules", self.clone_recurse_submodules)
                    .on_toggle(|v| Message::CloneOptionsChanged("recurse_submodules".into(), v))
                    .text_size(12)
                    .size(16),
                checkbox("LFS Pull", self.clone_lfs_pull)
                    .on_toggle(|v| Message::CloneOptionsChanged("lfs_pull".into(), v))
                    .text_size(12)
                    .size(16),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                horizontal_space(),
                button(text("Cancel").size(12))
                    .on_press(Message::ShowUniversalCloneModal)
                    .style(secondary_btn)
                    .padding([6, 14]),
                button(text("Clone").size(12))
                    .on_press(Message::ExecuteUniversalClone)
                    .style(primary_btn)
                    .padding([6, 14]),
            ]
            .spacing(8),
        ]
        .spacing(16);

        // Show progress bar if cloning
        let content = if let Some(progress) = self.clone_progress {
            column![
                content,
                row![
                    text(format!("Cloning... {:.0}%", progress * 100.0)).size(12).color(ACCENT_BLUE),
                ]
                .spacing(8),
                container(
                    container(horizontal_space())
                        .width(Length::FillPortion((progress * 100.0) as u16))
                        .height(6)
                        .style(move |_| container::Style {
                            background: Some(Background::Color(ACCENT_BLUE)),
                            border: Border { color: ACCENT_BLUE, width: 0.0, radius: 3.0.into() },
                            ..Default::default()
                        })
                )
                .width(Length::Fill)
                .height(6)
                .style(canvas_box),
            ]
            .spacing(8)
        } else {
            content
        };

        container(content)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_PURPLE))
            .into()
    }

    fn view_batch_org_mirror_modal(&self) -> Element<'_, Message> {
        let content = column![
            row![
                text("Batch Org / User Mirror Download").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowBatchOrgMirrorModal)
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text("Enter a GitHub org/user to list all repos and selectively clone them").size(11).color(TEXT_MUTED),
            row![
                text_input("Organization or username...", &self.org_mirror_query)
                    .on_input(Message::OrgMirrorQueryChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(13)
                    .width(300),
                button(text("Fetch Repos").size(12))
                    .on_press(Message::ExecuteBatchOrgMirror)
                    .style(primary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8),
        ]
        .spacing(12);

        let content = if self.org_mirror_repos.is_empty() {
            content.push(text("No repositories fetched yet").size(12).color(TEXT_MUTED))
        } else {
            let mut repo_list = column![].spacing(6);
            for r in &self.org_mirror_repos {
                let is_private = r.private;
                repo_list = repo_list.push(
                    container(
                        row![
                            text(format!("{} ({})", r.full_name, r.default_branch)).size(12).font(Font::MONOSPACE),
                            text(if is_private { "🔒 Private" } else { "🌐 Public" }).size(11).color(if is_private { ACCENT_AMBER } else { ACCENT_GREEN }),
                            horizontal_space(),
                            button(text("Clone").size(11))
                                .on_press(Message::CloneCloudRepo(r.full_name.clone()))
                                .style(primary_btn)
                                .padding([4, 10]),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 10])
                    .style(canvas_box),
                );
            }
            content.push(scrollable(repo_list).height(300))
        };

        container(content)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_BLUE))
            .into()
    }

    fn view_compare_refs_modal(&self) -> Element<'_, Message> {
        let header: Column<'_, Message> = column![
            row![
                text("⇄ Compare Refs / Branches / Tags").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowCompareRefsModal)
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text("Select base and head refs to see commits and files changed between them").size(11).color(TEXT_MUTED),
            row![
                text_input("Base ref (e.g. main)...", &self.compare_base_ref)
                    .on_input(|s| Message::CompareRefsChanged(s, self.compare_head_ref.clone()))
                    .style(dark_input)
                    .padding(8)
                    .size(13)
                    .width(Length::FillPortion(1)),
                text_input("Head ref (e.g. feature-branch)...", &self.compare_head_ref)
                    .on_input(|s| Message::CompareRefsChanged(self.compare_base_ref.clone(), s))
                    .style(dark_input)
                    .padding(8)
                    .size(13)
                    .width(Length::FillPortion(1)),
                button(text("Compare").size(12))
                    .on_press(Message::ExecuteCompareRefs)
                    .style(primary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8),
        ]
        .spacing(12);

        let body: Element<'_, Message> = if let Some(summary) = &self.compare_result {
            let mut cols: Column<'_, Message> = column![].spacing(12);
            cols = cols.push(
                container(
                    column![
                        text("Commits").size(14).color(ACCENT_BLUE),
                        scrollable(
                            column(
                                summary.commits.iter().map(|c| {
                                    container(
                                        row![
                                            text(c.short_sha.clone()).size(11).font(Font::MONOSPACE).color(TEXT_MUTED),
                                            text(c.message.clone()).size(12),
                                            horizontal_space(),
                                            text(c.relative_time.clone()).size(10).color(TEXT_MUTED),
                                        ]
                                        .spacing(8)
                                        .align_y(Alignment::Center),
                                    )
                                    .padding([6, 10])
                                    .style(canvas_box)
                                    .into()
                                }).collect::<Vec<_>>()
                            )
                            .spacing(4)
                        ).height(200),
                        text("Files Changed").size(14).color(ACCENT_BLUE),
                        scrollable(
                            column(
                                summary.files.iter().map(|f| {
                                    container(text(f.clone()).size(12).font(Font::MONOSPACE))
                                        .padding([4, 10])
                                        .style(canvas_box)
                                        .into()
                                }).collect::<Vec<_>>()
                            )
                            .spacing(4)
                        ).height(150),
                    ]
                    .spacing(8)
                )
                .padding(16)
                .style(surface_card),
            );
            cols.into()
        } else {
            container(text("Select refs and click Compare").size(12).color(TEXT_MUTED))
                .padding(20)
                .style(canvas_box)
                .into()
        };

        let content = column![header, body].spacing(12);

        container(content)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_BLUE))
            .into()
    }

    fn view_interactive_rebase_modal(&self) -> Element<'_, Message> {
        let _repo = self.active_repo_path.as_ref().and_then(|p| self.repos.iter().find(|rr| rr.local_path.as_ref().map(|lp| PathBuf::from(lp)) == Some(p.clone())));
        let _repo_path = self.active_repo_path.as_ref();

        let header = column![
            row![
                text("⟳ Interactive Rebase").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowInteractiveRebaseModal)
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text("Drag to reorder commits. Click action to cycle: pick → squash → fixup → drop → reword").size(11).color(TEXT_MUTED),
        ]
        .spacing(12);

        let body: Element<'_, Message> = if self.rebase_entries.is_empty() {
            container(text("No commits to rebase. Select a branch first.").size(12).color(TEXT_MUTED))
                .padding(20)
                .style(canvas_box)
                .into()
        } else {
            let mut entry_list = column![].spacing(4);
            for (idx, entry) in self.rebase_entries.iter().enumerate() {
                let action_label = entry.action.word();
                let action_color = match entry.action {
                    RebaseAction::Pick => ACCENT_GREEN,
                    RebaseAction::Reword => ACCENT_BLUE,
                    RebaseAction::Squash => ACCENT_AMBER,
                    RebaseAction::Fixup => ACCENT_PURPLE,
                    RebaseAction::Drop => ACCENT_RED,
                };

                let mut row_content = row![
                    text(format!("{}", idx + 1)).size(11).color(TEXT_MUTED).width(30),
                    button(text(action_label.to_uppercase()).size(10))
                        .on_press(Message::RebaseActionChanged(idx, entry.action.next()))
                        .style(pill_btn(action_color))
                        .padding([3, 8]),
                    text(entry.short_sha.clone()).size(11).font(Font::MONOSPACE).color(TEXT_MUTED).width(80),
                    text(entry.message.clone()).size(12).width(Length::Fill),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                if idx > 0 {
                    row_content = row_content.push(
                        button(text("↑").size(10))
                            .on_press(Message::RebaseMoveUp(idx))
                            .style(secondary_btn)
                            .padding([2, 6]),
                    );
                }
                if idx + 1 < self.rebase_entries.len() {
                    row_content = row_content.push(
                        button(text("↓").size(10))
                            .on_press(Message::RebaseMoveDown(idx))
                            .style(secondary_btn)
                            .padding([2, 6]),
                    );
                }

                entry_list = entry_list.push(
                    container(row_content)
                        .padding([6, 10])
                        .style(canvas_box),
                );
            }

            column![
                scrollable(entry_list).height(300),
                row![
                    horizontal_space(),
                    button(text("Cancel").size(12))
                        .on_press(Message::ShowInteractiveRebaseModal)
                        .style(secondary_btn)
                        .padding([6, 14]),
                    button(text("Execute Rebase").size(12))
                        .on_press(Message::ExecuteInteractiveRebase)
                        .style(primary_btn)
                        .padding([6, 14]),
                ]
                .spacing(8),
            ]
            .spacing(12)
            .into()
        };

        let content = column![header, body].spacing(12);

        container(content)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_PURPLE))
            .into()
    }

    fn view_blame_inspector(&self) -> Element<'_, Message> {
        let header: Column<'_, Message> = column![
            row![
                text("👮 Blame Inspector").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowBlameInspector("".to_string()))
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12);

        let body: Element<'_, Message> = if self.blame_lines.is_empty() {
            container(text("No blame data. Click a file in the graph or changes view.").size(12).color(TEXT_MUTED))
                .padding(20)
                .style(canvas_box)
                .into()
        } else {
            let mut blame_list = column![].spacing(2);
            for (idx, line) in self.blame_lines.iter().enumerate() {
                blame_list = blame_list.push(
                    container(
                        row![
                            text(format!("{:4}", idx + 1)).size(10).color(TEXT_MUTED).width(40),
                            text(line.sha.chars().take(8).collect::<String>()).size(10).font(Font::MONOSPACE).color(TEXT_MUTED).width(70),
                            text(line.author.clone()).size(11).width(120),
                            text(line.date.clone()).size(11).color(TEXT_MUTED).width(200),
                            text(line.content.clone()).size(11).font(Font::MONOSPACE).width(Length::Fill),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([3, 10])
                    .style(canvas_box),
                );
            }

            column![
                container(
                    scrollable(blame_list)
                        .height(400)
                )
                .padding(12)
                .style(surface_card),
            ]
            .spacing(12)
            .into()
        };

        let content = column![header, body].spacing(12);

        container(content)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_AMBER))
            .into()
    }

    fn view_stashes_panel(&self) -> Element<'_, Message> {
        let header: Column<'_, Message> = column![
            row![
                text("📦 Stashes").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowStashesPanel)
                    .style(secondary_btn)
                    .padding([4, 8]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text_input("Stash name (optional)...", &self.stash_name_input)
                    .on_input(Message::StashNameChanged)
                    .style(dark_input)
                    .padding(8)
                    .size(13)
                    .width(300),
                button(text("Save Stash").size(12))
                    .on_press(Message::StashSave(self.stash_name_input.clone()))
                    .style(primary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8),
        ]
        .spacing(12);

        let body: Element<'_, Message> = if self.stash_entries.is_empty() {
            container(text("No stashes found").size(12).color(TEXT_MUTED))
                .padding(20)
                .style(canvas_box)
                .into()
        } else {
            let mut stash_list = column![].spacing(6);
            for (idx, stash) in self.stash_entries.iter().enumerate() {
                stash_list = stash_list.push(
                    container(
                        row![
                            text(stash.ref_name.clone()).size(12).font(Font::MONOSPACE).color(ACCENT_BLUE),
                            text(stash.relative_time.clone()).size(11).color(TEXT_MUTED).width(150),
                            text(stash.message.clone()).size(12).width(Length::Fill),
                            button(text("Apply").size(11))
                                .on_press(Message::StashApply(idx))
                                .style(primary_btn)
                                .padding([4, 10]),
                            button(text("Drop").size(11))
                                .on_press(Message::StashDrop(idx))
                                .style(pill_btn(ACCENT_RED))
                                .padding([4, 10]),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([10, 12])
                    .style(canvas_box),
                );
            }

            column![
                header,
                scrollable(stash_list).height(300),
            ]
            .spacing(12)
            .into()
        };

        container(body)
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_GREEN))
            .into()
    }

    fn view_profile_health_checklist(&self) -> Element<'_, Message> {
        let health = self.profile_health.as_ref();
        let checks = vec![
            ("token_valid", "Token Valid", "OAuth token authenticates & returns user info"),
            ("scopes_check", "Scopes Check", "Required scopes: repo, read:org, workflow, notifications, admin:public_key, admin:ssh_signing_key"),
            ("rate_limit", "Rate Limit", "X-RateLimit-Remaining / Limit / Reset"),
            ("vault_sync", "Vault Sync", "Credential vault (Windows CredMgr / Keychain / Secret Service) is accessible"),
            ("git_helper", "Git Credential Helper", "git-credential-gitrutero is installed & configured"),
            ("ssh_auth", "SSH Auth", "ssh -T git@host succeeds"),
            ("commit_signing", "Commit Signing", "GPG/SSH signing key configured & commit.gpgsign=true"),
            ("org_bindings", "Org Bindings", "Local repo user.email matches bound AccountProfile email"),
        ];

        let header = column![
            row![
                text("🏥 Profile Health Checklist").size(18),
                horizontal_space(),
                button(text("✕").size(12))
                    .on_press(Message::ShowProfileHealthChecklist)
                    .style(secondary_btn)
                    .padding([4, 8]),
                button(text("🔄 Re-run Check").size(12))
                    .on_press(Message::RunProfileHealthCheck)
                    .style(primary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12);

        let check_rows = column(
            checks.iter().map(|(name, label, _desc)| {
                let check = health.and_then(|h| {
                    match *name {
                        "token_valid" => Some(&h.token_valid),
                        "scopes_check" => Some(&h.scopes_check),
                        "rate_limit" => Some(&h.rate_limit),
                        "vault_sync" => Some(&h.vault_sync),
                        "git_helper" => Some(&h.git_helper),
                        "ssh_auth" => Some(&h.ssh_auth),
                        "commit_signing" => Some(&h.commit_signing),
                        "org_bindings" => Some(&h.org_bindings),
                        _ => None,
                    }
                });

                let (status_color, status_icon, status_text) = match check.map(|c| c.status) {
                    Some(HealthStatus::Pass) => (ACCENT_GREEN, "✓", "Pass"),
                    Some(HealthStatus::Warn) => (ACCENT_AMBER, "⚠", "Warn"),
                    Some(HealthStatus::Fail) => (ACCENT_RED, "✗", "Fail"),
                    _ => (TEXT_MUTED, "?", "Unknown"),
                };

                let message = check.map(|c| c.message.as_str()).unwrap_or("Run health check to see details");
                let details = check.and_then(|c| c.details.as_deref());
                let fix_action = check.and_then(|c| c.fix_action.as_deref());

                let mut row_content = column![
                    row![
                        text(status_icon).size(14).color(status_color),
                        text(*label).size(13).width(Length::FillPortion(2)),
                        text(message).size(12).color(TEXT_MUTED).width(Length::FillPortion(4)),
                        text(status_text).size(12).color(status_color).width(Length::FillPortion(1)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                ]
                .spacing(4);

                if let Some(d) = details {
                    row_content = row_content.push(text(d).size(11).color(TEXT_MUTED));
                }

                if let Some(fix) = fix_action {
                    row_content = row_content.push(
                        button(text(format!("🔧 Fix: {}", fix)).size(11))
                            .on_press(Message::FixHealthCheck(name.to_string()))
                            .style(pill_btn(ACCENT_BLUE))
                            .padding([4, 8]),
                    );
                }

                container(row_content)
                    .padding([10, 12])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(Color::from_rgba(status_color.r, status_color.g, status_color.b, 0.08))),
                        border: Border {
                            color: Color::from_rgba(status_color.r, status_color.g, status_color.b, 0.3),
                            width: 1.0,
                            radius: 8.0.into(),
                        },
                        text_color: Some(TEXT_PRIMARY),
                        ..Default::default()
                    })
                    .into()
            }).collect::<Vec<_>>()
        )
        .spacing(8);

        container(column![header, check_rows].spacing(12))
            .width(Length::Fill)
            .padding(24)
            .style(highlight_box(ACCENT_GREEN))
            .into()
    }

    fn view_merge_lab(&self) -> Element<'_, Message> {
        let mut col = column![text("3-Way Merge & Conflict Lab").size(18)].spacing(12);
        if self.conflicts.is_empty() {
            col = col.push(
                container(
                    column![
                        text("✓ Zero merge conflicts in the active repository").size(14).color(ACCENT_GREEN),
                        text("Whenever a merge or rebase hits conflict markers (<<<<<<< / ======= / >>>>>>>), GitRutero automatically opens each conflict block here for 1-click resolution.")
                            .size(12)
                            .color(TEXT_MUTED),
                    ]
                    .spacing(6),
                )
                .padding(16)
                .style(surface_card),
            );
        } else {
            for (fi, file) in self.conflicts.iter().enumerate() {
                let mut fcol = column![
                    row![
                        text(file.path.clone()).size(14).font(Font::MONOSPACE),
                        horizontal_space(),
                        button(text("Save & Stage Resolved File").size(12))
                            .on_press(Message::ApplyConflictsToDisk(fi))
                            .style(primary_btn)
                            .padding([6, 12]),
                    ]
                ]
                .spacing(10);

                for (bi, blk) in file.blocks.iter().enumerate() {
                    fcol = fcol.push(
                        row![
                            container(
                                column![
                                    row![
                                        text(format!("Current ({})", blk.ours_label)).size(12).color(ACCENT_BLUE),
                                        horizontal_space(),
                                        button(text("Accept Current").size(11))
                                            .on_press(Message::ResolveConflict(fi, bi, ConflictResolution::Ours))
                                            .style(pill_btn(ACCENT_BLUE))
                                            .padding([3, 8]),
                                    ],
                                    text(blk.ours_lines.join("\n")).size(12).font(Font::MONOSPACE),
                                ]
                                .spacing(6),
                            )
                            .width(Length::FillPortion(1))
                            .padding(10)
                            .style(highlight_box(ACCENT_BLUE)),
                            container(
                                column![
                                    row![
                                        text(format!("Incoming ({})", blk.theirs_label)).size(12).color(ACCENT_AMBER),
                                        horizontal_space(),
                                        button(text("Accept Incoming").size(11))
                                            .on_press(Message::ResolveConflict(fi, bi, ConflictResolution::Theirs))
                                            .style(pill_btn(ACCENT_AMBER))
                                            .padding([3, 8]),
                                        button(text("Accept Both").size(11))
                                            .on_press(Message::ResolveConflict(fi, bi, ConflictResolution::Both))
                                            .style(secondary_btn)
                                            .padding([3, 8]),
                                    ]
                                    .spacing(6),
                                    text(blk.theirs_lines.join("\n")).size(12).font(Font::MONOSPACE),
                                ]
                                .spacing(6),
                            )
                            .width(Length::FillPortion(1))
                            .padding(10)
                            .style(highlight_box(ACCENT_AMBER)),
                        ]
                        .spacing(10),
                    );
                }
                col = col.push(container(fcol).padding(14).style(surface_card));
            }
        }
        col.into()
    }

    fn view_time_machine(&self) -> Element<'_, Message> {
        let mut undo_col = column![text("Time-Machine Operation Timeline").size(14)].spacing(8);
        if self.store.data.undo_history.is_empty() {
            undo_col = undo_col.push(
                text("Commits and repository mutations performed in GitRutero appear here for 1-click rewind.")
                    .size(12)
                    .color(TEXT_MUTED),
            );
        } else {
            for u in &self.store.data.undo_history {
                undo_col = undo_col.push(
                    container(
                        row![
                            column![
                                text(u.description.clone()).size(13),
                                text(format!("{} • {}", u.timestamp, u.previous_head_sha))
                                    .size(11)
                                    .font(Font::MONOSPACE)
                                    .color(TEXT_MUTED),
                            ]
                            .spacing(2),
                            horizontal_space(),
                            button(text("Restore").size(12))
                                .on_press(Message::RestoreUndo(u.id.clone()))
                                .style(primary_btn)
                                .padding([5, 10]),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding(10)
                    .style(canvas_box),
                );
            }
        }

        let mut wt_col = column![
            row![
                text("Active Git Worktrees").size(14),
                horizontal_space(),
            ],
            row![
                text_input("New worktree branch...", &self.new_worktree_branch)
                    .on_input(Message::NewWorktreeBranchChanged)
                    .style(dark_input)
                    .padding(6)
                    .size(12),
                button(text("+ New Worktree").size(12))
                    .on_press(Message::CreateWorktree)
                    .style(primary_btn)
                    .padding([6, 10]),
            ]
            .spacing(6),
        ]
        .spacing(8);

        for wt in &self.worktrees {
            wt_col = wt_col.push(
                container(
                    column![
                        text(wt.path.clone()).size(12).font(Font::MONOSPACE),
                        text(format!("Branch: {} • {}", wt.branch, wt.head_sha))
                            .size(11)
                            .color(TEXT_MUTED),
                    ]
                    .spacing(2),
                )
                .padding(10)
                .style(canvas_box),
            );
        }

        column![
            text("Time-Machine Universal Undo & Git Worktrees").size(18),
            row![
                container(undo_col)
                    .width(Length::FillPortion(1))
                    .padding(14)
                    .style(surface_card),
                container(wt_col)
                    .width(Length::FillPortion(1))
                    .padding(14)
                    .style(surface_card),
            ]
            .spacing(12),
        ]
        .spacing(12)
        .into()
    }

    fn view_profile_analytics(&self) -> Element<'_, Message> {

        // Compute analytics if not already computed
        let analytics = self.profile_analytics.as_ref().unwrap_or_else(|| {
            &*Box::leak(Box::new(compute_profile_analytics(&self.store)))
        });

        let header = column![
            text("📊 Profile Analytics").size(18),
            text("Deep account-wide analytics with permanent >14-day retention").size(12).color(TEXT_MUTED),
            row![
                button(text("📋 Copy Standup").size(12))
                    .on_press(Message::GenerateStandupMarkdown)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("🏆 Weekly Brag Doc").size(12))
                    .on_press(Message::GenerateWeeklyBragDoc)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("Export JSON").size(12))
                    .on_press(Message::ExportAnalyticsJson)
                    .style(secondary_btn)
                    .padding([6, 12]),
                button(text("Export CSV").size(12))
                    .on_press(Message::ExportAnalyticsCsv)
                    .style(secondary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8),
        ]
        .spacing(10);

        // Time-of-day coding histogram
        let coding_hours_card = container(
            column![
                text("⏰ Coding Time-of-Day (Last 90 Days)").size(14),
                canvas(HeatmapProgram {
                    counts: {
                        let mut v = vec![0u32; 24];
                        for (h, c) in &analytics.coding_time_histogram {
                            if *h < 24 { v[*h as usize] = *c as u32; }
                        }
                        v
                    },
                    reveal_progress: self.anim_progress,
                    selected_cell: None,
                    anim_clock: self.anim_clock,
                    on_select_cell: Message::SelectHeatmapCell,
                })
                .width(Length::Fill)
                .height(80),
                row![
                    text("Midnight").size(10).color(TEXT_MUTED),
                    horizontal_space(),
                    text("Noon").size(10).color(TEXT_MUTED),
                    horizontal_space(),
                    text("Midnight").size(10).color(TEXT_MUTED),
                ],
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        // Language distribution
        let total_bytes: u64 = analytics.language_distribution.values().sum();
        let lang_card = container(
            column![
                text("🌐 Language Distribution").size(14),
                row(
                    analytics
                        .language_distribution
                        .iter()
                        .map(|(lang, bytes)| {
                            let pct = if total_bytes > 0 { *bytes as f64 / total_bytes as f64 * 100.0 } else { 0.0 };
                            let width = (pct * 2.0).max(20.0) as u16;
                            container(
                                column![
                                    text(format!("{} {:.1}%", lang, pct)).size(11),
                                    container(horizontal_space())
                                        .width(width)
                                        .height(8)
                                        .style(highlight_box(ACCENT_BLUE)),
                                ]
                                .spacing(4),
                            )
                            .padding([4, 8])
                            .style(canvas_box)
                            .into()
                        })
                        .collect::<Vec<_>>()
                )
                .spacing(8)
                .wrap(),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        // Commit streak
        let streak_card = container(
            column![
                text("🔥 Commit Streak").size(14),
                row![
                    text(format!("Current: {} days", analytics.commit_streaks.current_streak)).size(28).color(ACCENT_AMBER),
                    horizontal_space(),
                    text(format!("Longest: {} days", analytics.commit_streaks.longest_streak)).size(28).color(ACCENT_GREEN),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        // Repo contributions
        let mut repos_vec: Vec<_> = analytics.repo_contributions.iter().collect();
        repos_vec.sort_by(|a, b| b.1.commits.cmp(&a.1.commits));
        let contributions_card = container(
            column![
                text("📁 Top Repositories by Commits").size(14),
                column(
                    repos_vec
                        .iter()
                        .take(10)
                        .map(|(repo, contrib)| {
                            row![
                                text(*repo).size(12).font(Font::MONOSPACE).width(Length::FillPortion(3)),
                                text(format!("{} commits", contrib.commits)).size(12).color(TEXT_MUTED).width(Length::FillPortion(1)),
                                text(format!("+{} -{}", contrib.additions, contrib.deletions)).size(12).color(TEXT_MUTED).width(Length::FillPortion(1)),
                                text(contrib.last_commit.as_deref().unwrap_or("—")).size(11).color(TEXT_MUTED).width(Length::FillPortion(2)),
                            ]
                            .spacing(8)
                            .into()
                        })
                        .collect::<Vec<_>>()
                )
                .spacing(4),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        // Traffic spikes (anomalies)
        let spikes_card = container(
            column![
                text("⚡ Traffic Spikes (Z-Score > 2.5)").size(14),
                column(
                    analytics
                        .traffic_spikes
                        .iter()
                        .take(10)
                        .map(|s| {
                            row![
                                text(&s.date).size(12).color(ACCENT_RED).width(Length::FillPortion(2)),
                                text(&s.metric).size(12).width(Length::FillPortion(1)),
                                text(format!("{}", s.value)).size(12).width(Length::FillPortion(1)),
                                text(format!("z={:.1}", s.z_score)).size(12).color(ACCENT_RED).width(Length::FillPortion(1)),
                                text(format!("μ={:.0} σ={:.0}", s.mean, s.std_dev)).size(11).color(TEXT_MUTED).width(Length::FillPortion(2)),
                            ]
                            .spacing(8)
                            .into()
                        })
                        .collect::<Vec<_>>()
                )
                .spacing(4),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        // Summary stats
        let summary_card = container(
            column![
                text("📈 Summary").size(14),
                row![
                    text(format!("Total Commits: {}", analytics.total_commits)).size(14).color(ACCENT_BLUE),
                    horizontal_space(),
                    text(format!("Lines: +{} / -{}", analytics.total_additions, analytics.total_deletions)).size(14).color(TEXT_MUTED),
                    horizontal_space(),
                    text(format!("Active Days: {}", analytics.active_days)).size(14).color(ACCENT_GREEN),
                ],
            ]
            .spacing(8),
        )
        .padding(14)
        .style(surface_card);

        let grid = column![
            row![
                container(coding_hours_card).width(Length::FillPortion(1)),
                container(streak_card).width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                container(lang_card).width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                container(contributions_card).width(Length::FillPortion(1)),
                container(summary_card).width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                container(spikes_card).width(Length::FillPortion(1)),
            ]
            .spacing(12),
        ]
        .spacing(12);

        column![header, grid].spacing(12).into()
    }

    fn view_inspector(&self) -> Element<'_, Message> {
        let content = match self.page {
            PageId::Home => column![
                text("Daily Pulse Inspector").size(14),
                container(
                    column![
                        text("14-Day Archive Protection").size(12).color(ACCENT_BLUE),
                        text(format!(
                            "GitHub drops traffic data older than 14 days. GitRutero currently preserves {} days locally.",
                            self.store.total_archived_days()
                        ))
                        .size(11)
                        .color(TEXT_MUTED),
                    ]
                    .spacing(4),
                )
                .padding(10)
                .style(canvas_box),
            ],
            PageId::Graph => {
                let selected_card = if let Some(c) = self
                    .commits
                    .iter()
                    .find(|c| Some(c.sha.as_str()) == self.selected_commit_sha.as_deref())
                {
                    container(
                        column![
                            text(format!("Commit {}", c.short_sha)).size(13).color(ACCENT_BLUE),
                            text(c.message.clone()).size(12),
                            text(format!("Author: {}", c.author)).size(11).color(TEXT_MUTED),
                            text(format!("Time: {}", c.relative_time)).size(11).color(TEXT_MUTED),
                            text(format!("Parents: {}", c.parents.len())).size(11).color(TEXT_MUTED),
                        ]
                        .spacing(4),
                    )
                    .padding(10)
                    .style(canvas_box)
                } else {
                    container(text("Click any commit node on the Metro Graph to inspect.").size(11).color(TEXT_MUTED))
                        .padding(10)
                        .style(canvas_box)
                };
                column![text("Commit Inspector").size(14), selected_card]
            }
            _ => column![
                text("Context Inspector").size(14),
                container(
                    column![
                        text(format!("Repo: {}", self.active_repo_name)).size(12),
                        text(format!("Branch: {}", self.active_branch)).size(12).color(ACCENT_BLUE),
                        text(format!("Changed files: {}", self.changed_files.len()))
                            .size(11)
                            .color(TEXT_MUTED),
                    ]
                    .spacing(4),
                )
                .padding(10)
                .style(canvas_box),
            ],
        };

        container(content.spacing(10))
            .width(250)
            .height(Length::Fill)
            .padding(12)
            .style(sidebar_style)
            .into()
    }

    fn view_footer(&self) -> Element<'_, Message> {
        let undo_label = self
            .store
            .data
            .undo_history
            .first()
            .map(|u| format!("⟲ Undo: {}", u.description))
            .unwrap_or_else(|| "⟲ Undo Ready (⌘Z)".into());

        let main_row = row![
            button(text(undo_label).size(11))
                .on_press(Message::UndoLatest)
                .style(secondary_btn)
                .padding([3, 8]),
            horizontal_space(),
            text("X-Ray:").size(11).color(TEXT_MUTED),
            text(self.command_xray.clone())
                .size(11)
                .font(Font::MONOSPACE)
                .color(ACCENT_BLUE),
            button(text("Copy").size(11))
                .on_press(Message::CopyXRay)
                .style(secondary_btn)
                .padding([2, 7]),
            horizontal_space(),
            text(format!("● {} • wgpu 120Hz", self.vault.backend_label()))
                .size(11)
                .color(ACCENT_GREEN),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if self.lazygit_mode && self.show_key_hint_strip {
            let hints = container(
                row![
                    text("Lazygit Mode — ").size(11).color(ACCENT_AMBER),
                    text("q").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" quit  ").size(11).color(TEXT_MUTED),
                    text("s").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" stage  ").size(11).color(TEXT_MUTED),
                    text("u").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" unstage  ").size(11).color(TEXT_MUTED),
                    text("c").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" commit  ").size(11).color(TEXT_MUTED),
                    text("p").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" push  ").size(11).color(TEXT_MUTED),
                    text("f").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" pull  ").size(11).color(TEXT_MUTED),
                    text("b").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" branch  ").size(11).color(TEXT_MUTED),
                    text("d").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" discard  ").size(11).color(TEXT_MUTED),
                    text("g").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" graph  ").size(11).color(TEXT_MUTED),
                    text("h").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" home  ").size(11).color(TEXT_MUTED),
                    text("r").size(11).font(Font::MONOSPACE).color(ACCENT_BLUE),
                    text(" sync").size(11).color(TEXT_MUTED),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([4, 12])
            .style(pill_badge(ACCENT_AMBER));

            column![main_row, hints].spacing(4).into()
        } else if self.lazygit_mode {
            // Minimal indicator
            column![
                main_row,
                container(text("Lazygit Mode ON — Press 'q' to exit, '?' for hints").size(10).color(ACCENT_AMBER))
                    .padding([2, 12])
            ]
            .spacing(2)
            .into()
        } else {
            container(main_row)
                .width(Length::Fill)
                .padding([6, 14])
                .style(sidebar_style)
                .into()
        }
    }

    fn view_palette_overlay(&self) -> Element<'_, Message> {
        let q = self.palette_query.to_lowercase();
        let mut list = column![].spacing(6);
        for (p, lbl) in [
            (PageId::Home, "Page: Home / Daily Pulse"),
            (PageId::Changes, "Page: Changes & Hunks"),
            (PageId::Graph, "Page: Metro Graph & Stacks"),
            (PageId::PullRequests, "Page: Pull Requests"),
            (PageId::Actions, "Page: Actions / CI"),
            (PageId::SyncCenter, "Page: Repo Sync Center & Auth"),
            (PageId::MergeLab, "Page: 3-Way Merge Lab"),
            (PageId::TimeMachine, "Page: Time-Machine & Worktrees"),
        ] {
            if q.is_empty() || lbl.to_lowercase().contains(&q) {
                list = list.push(
                    button(text(lbl).size(13))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(secondary_btn)
                        .on_press(Message::Navigate(p)),
                );
            }
        }
        for r in self.repos.iter().take(12) {
            if q.is_empty() || r.full_name.to_lowercase().contains(&q) {
                list = list.push(
                    button(text(format!("Repo: {}", r.full_name)).size(13).font(Font::MONOSPACE))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(secondary_btn)
                        .on_press(Message::SelectRepo(r.full_name.clone())),
                );
            }
        }

        container(
            container(
                column![
                    row![
                        text("Command Palette").size(14),
                        horizontal_space(),
                        button(text("Esc").size(11))
                            .on_press(Message::TogglePalette)
                            .style(secondary_btn)
                            .padding([3, 8]),
                    ],
                    text_input("Type a page or repository name...", &self.palette_query)
                        .on_input(Message::PaletteQueryChanged)
                        .style(dark_input)
                        .padding(8)
                        .size(13),
                    scrollable(list).height(280),
                ]
                .spacing(10),
            )
            .width(560)
            .padding(16)
            .style(highlight_box(ACCENT_BLUE)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .padding(40)
        .into()
    }

    fn view_auth_overlay(&self) -> Element<'_, Message> {
        let mut accs = column![].spacing(6);
        for acc in &self.store.data.accounts {
            let scopes_str = if acc.scopes.is_empty() {
                "Fine-grained / OAuth".to_string()
            } else {
                acc.scopes.join(", ")
            };
            let quota_str = match (acc.rate_limit_remaining, acc.rate_limit_limit) {
                (Some(rem), Some(lim)) => format!(" • API {rem}/{lim}"),
                _ => String::new(),
            };
            let ssh_str = if acc.signing_enabled {
                " • SSH Signing ✓"
            } else {
                ""
            };
            accs = accs.push(
                container(
                    row![
                        column![
                            text(format!("@{} ({})", acc.username, acc.host)).size(13),
                            text(format!("{}{}{}", acc.email, quota_str, ssh_str))
                                .size(11)
                                .color(TEXT_MUTED),
                            text(format!("Scopes: {scopes_str}"))
                                .size(11)
                                .color(ACCENT_BLUE),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        button(text(if acc.active { "Active ✓" } else { "Switch" }).size(11))
                            .on_press(Message::SwitchAccount(acc.id.clone()))
                            .style(nav_btn(acc.active))
                            .padding([4, 10]),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(8)
                .style(canvas_box),
            );
        }

        let device_row: Element<'_, Message> = if let Some(ref dp) = self.device_prompt {
            row![
                text(format!("Code: {}  (Browser opened — auto-polling...)", dp.user_code))
                    .size(12)
                    .color(ACCENT_BLUE),
                horizontal_space(),
                button(text("Check Now").size(12))
                    .on_press(Message::PollDeviceFlow)
                    .style(primary_btn)
                    .padding([5, 10]),
            ]
            .align_y(Alignment::Center)
            .into()
        } else {
            row![
                button(text("1. Auto-Import from Git / gh CLI").size(12))
                    .on_press(Message::ImportSystemCredentials)
                    .style(pill_btn(ACCENT_GREEN))
                    .padding([6, 12]),
                button(text("2. Sign In via Browser (OAuth)").size(12))
                    .on_press(Message::StartDeviceFlow)
                    .style(primary_btn)
                    .padding([6, 12]),
                button(text("3. Create Token on GitHub ↗").size(12))
                    .on_press(Message::OpenTokenPage)
                    .style(secondary_btn)
                    .padding([6, 12]),
            ]
            .spacing(8)
            .into()
        };

        container(
            container(
                column![
                    row![
                        text("GitHub Sign-In, Credentials & SSH Access").size(15),
                        horizontal_space(),
                        button(text("Close").size(11))
                            .on_press(Message::ToggleAuthModal)
                            .style(secondary_btn)
                            .padding([4, 10]),
                    ],
                    accs,
                    row![
                        text_input("Host (github.com or GHES)", &self.auth_host)
                            .on_input(Message::AuthHostChanged)
                            .style(dark_input)
                            .padding(7)
                            .size(12),
                        text_input("OAuth Client ID", &self.auth_client_id)
                            .on_input(Message::AuthClientIdChanged)
                            .style(dark_input)
                            .padding(7)
                            .size(12),
                    ]
                    .spacing(8),
                    device_row,
                    row![
                        text_input("Paste GitHub Personal Access Token (PAT)...", &self.auth_pat)
                            .on_input(Message::AuthPatChanged)
                            .secure(true)
                            .style(dark_input)
                            .padding(7)
                            .size(12),
                        button(text("Sign In with PAT").size(12))
                            .on_press(Message::LoginWithPat)
                            .style(primary_btn)
                            .padding([7, 12]),
                    ]
                    .spacing(8),
                    row![
                        text_input("Add workspace folder path (e.g. C:\\Projects)...", &self.workspace_root_input)
                            .on_input(Message::WorkspaceRootInputChanged)
                            .style(dark_input)
                            .padding(7)
                            .size(12),
                        button(text("Add Root").size(12))
                            .on_press(Message::AddWorkspaceRoot)
                            .style(secondary_btn)
                            .padding([7, 12]),
                    ]
                    .spacing(8),
                    row![
                        button(text(if self.store.data.credential_helper_installed {
                            "✓ Credential Helper Active"
                        } else {
                            "Enable Git Credential Helper"
                        }).size(12))
                            .on_press(Message::InstallCredentialHelper)
                            .style(pill_btn(ACCENT_GREEN))
                            .padding([6, 12]),
                        button(text("1-Click Ed25519 SSH & Signing").size(12))
                            .on_press(Message::SetupSshAndSigning)
                            .style(pill_btn(ACCENT_BLUE))
                            .padding([6, 12]),
                    ]
                    .spacing(8),
                    text(self.auth_status.clone()).size(11).color(ACCENT_AMBER),
                ]
                .spacing(10),
            )
            .width(680)
            .padding(18)
            .style(highlight_box(ACCENT_BLUE)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .padding(32)
        .into()
    }

    fn view_notifications_overlay(&self) -> Element<'_, Message> {
        let mut list = column![].spacing(6);
        if self.notifications.is_empty() {
            list = list.push(text("No unread GitHub notifications.").size(12).color(TEXT_MUTED));
        } else {
            for n in &self.notifications {
                list = list.push(
                    container(
                        column![
                            text(format!("{} • {}", n.reason, n.repo_full_name))
                                .size(11)
                                .color(ACCENT_BLUE),
                            text(n.title.clone()).size(12),
                        ]
                        .spacing(2),
                    )
                    .padding(8)
                    .style(canvas_box),
                );
            }
        }

        container(
            container(
                column![
                    row![
                        text("GitHub Inbox").size(14),
                        horizontal_space(),
                        button(text("✕").size(11))
                            .on_press(Message::ToggleNotifDrawer)
                            .style(secondary_btn)
                            .padding([3, 8]),
                    ],
                    scrollable(list).height(260),
                    button(text("Mark All Read").size(12))
                        .width(Length::Fill)
                        .on_press(Message::MarkAllNotifsRead)
                        .style(secondary_btn)
                        .padding([6, 10]),
                ]
                .spacing(10),
            )
            .width(340)
            .padding(14)
            .style(highlight_box(BORDER_HAIRLINE)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .padding(48)
        .into()
    }
}

pub fn run_gui(initial_repo: Option<PathBuf>) -> iced::Result {
    iced::application(
        "GitRutero — Rust Git & GitHub Client",
        GitRuteroApp::update,
        GitRuteroApp::view,
    )
    .theme(GitRuteroApp::theme)
    .subscription(GitRuteroApp::subscription)
    .window_size((1380.0, 860.0))
    .run_with(move || GitRuteroApp::new(initial_repo))
}
