use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ComplexityMode {
    #[default]
    Easy,
    Flow,
    Pro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PageId {
    #[default]
    Home,
    Changes,
    Graph,
    PullRequests,
    Actions,
    SyncCenter,
    MergeLab,
    TimeMachine,
    ProfileAnalytics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TimeRange {
    Days7,
    #[default]
    Days30,
    Days90,
    Year1,
    AllTime,
}

impl TimeRange {
    pub fn days(self) -> Option<usize> {
        match self {
            TimeRange::Days7 => Some(7),
            TimeRange::Days30 => Some(30),
            TimeRange::Days90 => Some(90),
            TimeRange::Year1 => Some(365),
            TimeRange::AllTime => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TimeRange::Days7 => "7D",
            TimeRange::Days30 => "30D",
            TimeRange::Days90 => "90D",
            TimeRange::Year1 => "1Y",
            TimeRange::AllTime => "All",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SyncPolicy {
    #[default]
    FetchOnly,
    AutoFastForward,
    AutoClone,
    Paused,
}

impl SyncPolicy {
    pub const ALL: [SyncPolicy; 4] = [
        SyncPolicy::FetchOnly,
        SyncPolicy::AutoFastForward,
        SyncPolicy::AutoClone,
        SyncPolicy::Paused,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SyncPolicy::FetchOnly => "Fetch Only",
            SyncPolicy::AutoFastForward => "Auto Fast-Fwd",
            SyncPolicy::AutoClone => "Auto-Clone",
            SyncPolicy::Paused => "Paused",
        }
    }
}

impl std::fmt::Display for SyncPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthKind {
    OAuthDevice,
    PersonalAccessToken,
    EnterprisePat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProfile {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub host: String,
    pub auth_kind: AuthKind,
    #[serde(default)]
    pub org_bindings: Vec<String>,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub rate_limit_remaining: Option<u32>,
    #[serde(default)]
    pub rate_limit_limit: Option<u32>,
    #[serde(default)]
    pub ssh_verified: bool,
    #[serde(default)]
    pub signing_enabled: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudRepoSummary {
    pub full_name: String,
    pub clone_url: String,
    pub default_branch: String,
    pub private: bool,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub can_push: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepoSyncStatus {
    Synced,
    Fetching,
    DirtyBehind,
    CloudOnly,
    LocalOnly,
    Error,
}

impl RepoSyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            RepoSyncStatus::Synced => "Synced",
            RepoSyncStatus::Fetching => "Fetching",
            RepoSyncStatus::DirtyBehind => "Dirty / Behind",
            RepoSyncStatus::CloudOnly => "Cloud Only",
            RepoSyncStatus::LocalOnly => "Local Only",
            RepoSyncStatus::Error => "Sync Error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoRecord {
    pub full_name: String,
    pub local_path: Option<String>,
    pub remote_url: Option<String>,
    pub branch: String,
    pub ahead: u32,
    pub behind: u32,
    pub dirty_files: usize,
    pub status: RepoSyncStatus,
    pub policy: SyncPolicy,
    pub stars: u32,
    pub default_branch: String,
    pub is_private: bool,
    pub last_synced_label: String,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrafficDay {
    pub date: String, // YYYY-MM-DD (UTC)
    pub views: u64,
    pub unique_visitors: u64,
    pub clones: u64,
    pub unique_cloners: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferrerStat {
    pub referrer: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularPathStat {
    pub path: String,
    pub title: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoAnalyticsArchive {
    pub full_name: String,
    pub daily: BTreeMap<String, TrafficDay>,
    pub referrers: Vec<ReferrerStat>,
    pub popular_paths: Vec<PopularPathStat>,
    pub stars: u32,
    pub forks: u32,
    pub release_downloads: u64,
    pub last_updated: String,
    // Milestone 3: Historical analytics that never expire
    #[serde(default)]
    pub referrers_history: BTreeMap<String, Vec<ReferrerStat>>,  // date -> referrers
    #[serde(default)]
    pub paths_history: BTreeMap<String, Vec<PopularPathStat>>,   // date -> paths
    #[serde(default)]
    pub stars_history: BTreeMap<String, u32>,                     // date -> star count
    #[serde(default)]
    pub forks_history: BTreeMap<String, u32>,                     // date -> fork count
    #[serde(default)]
    pub release_downloads_history: BTreeMap<String, u64>,         // date -> downloads
    #[serde(default)]
    pub languages_history: BTreeMap<String, BTreeMap<String, u64>>, // date -> (lang -> bytes)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyCommitEntry {
    pub repo_name: String,
    pub sha: String,
    pub message: String,
    pub date: String, // YYYY-MM-DD
    pub additions: u32,
    pub deletions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DailyWorkSummary {
    pub date: String,
    pub total_commits: usize,
    pub additions: u32,
    pub deletions: u32,
    pub active_repos: Vec<String>,
    pub commits: Vec<DailyCommitEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoRecord {
    pub id: String,
    pub timestamp: String,
    pub repo_path: String,
    pub description: String,
    pub previous_head_sha: String,
    pub command_xray: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangedFile {
    pub path: String,
    pub status_code: String,
    pub staged: bool,
    pub additions: usize,
    pub deletions: usize,
    pub virtual_lane: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitNode {
    pub sha: String,
    pub short_sha: String,
    pub message: String,
    pub author: String,
    pub relative_time: String,
    pub parents: Vec<String>,
    pub refs: Vec<String>,
    pub lane: usize,
    pub pr_number: Option<u32>,
    pub ci_passed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestInfo {
    pub number: u32,
    pub title: String,
    pub author: String,
    pub head_ref: String,
    pub base_ref: String,
    pub state: String,
    pub draft: bool,
    pub additions: u32,
    pub deletions: u32,
    pub changed_files: u32,
    pub review_status: String,
    pub checks_passed: bool,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CiRunInfo {
    pub id: u64,
    pub name: String,
    pub branch: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub actor: String,
    pub created_at: String,
    pub jobs: Vec<CiJobInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CiJobInfo {
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub duration_label: String,
    pub log_excerpt: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: String,
    pub reason: String,
    pub title: String,
    pub repo_full_name: String,
    pub updated_at: String,
    pub unread: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeInfo {
    pub path: String,
    pub branch: String,
    pub head_sha: String,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeConflictBlock {
    pub index: usize,
    pub ours_label: String,
    pub theirs_label: String,
    pub ours_lines: Vec<String>,
    pub theirs_lines: Vec<String>,
    pub base_lines: Vec<String>,
    pub resolution: Option<ConflictResolution>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolution {
    Ours,
    Theirs,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeConflictFile {
    pub path: String,
    pub blocks: Vec<MergeConflictBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StashEntry {
    pub index: usize,
    pub ref_name: String,
    pub branch: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReflogEntry {
    pub sha: String,
    pub selector: String,
    pub action: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlameLine {
    pub line_no: usize,
    pub sha: String,
    pub author: String,
    pub summary: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareRefSummary {
    pub base_ref: String,
    pub head_ref: String,
    pub commits: Vec<CommitNode>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebaseAction {
    Pick,
    Reword,
    Squash,
    Fixup,
    Drop,
}

impl RebaseAction {
    pub fn word(self) -> &'static str {
        match self {
            RebaseAction::Pick => "pick",
            RebaseAction::Reword => "reword",
            RebaseAction::Squash => "squash",
            RebaseAction::Fixup => "fixup",
            RebaseAction::Drop => "drop",
        }
    }

    pub fn next(self) -> Self {
        match self {
            RebaseAction::Pick => RebaseAction::Squash,
            RebaseAction::Squash => RebaseAction::Fixup,
            RebaseAction::Fixup => RebaseAction::Drop,
            RebaseAction::Drop => RebaseAction::Reword,
            RebaseAction::Reword => RebaseAction::Pick,
        }
    }
}

impl std::fmt::Display for RebaseAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.word())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebaseEntry {
    pub sha: String,
    pub short_sha: String,
    pub message: String,
    pub action: RebaseAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrFileDiff {
    pub filename: String,
    pub status: String,
    pub additions: u32,
    pub deletions: u32,
    pub patch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueInfo {
    pub number: u32,
    pub title: String,
    pub author: String,
    pub state: String,
    pub labels: Vec<String>,
    pub comments: u32,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: String,
    pub total_downloads: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmoduleInfo {
    pub name: String,
    pub path: String,
    pub sha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DevHubItem {
    pub repo_full_name: String,
    pub kind: String, // "pr", "issue", "release", "commit", "action"
    pub title: String,
    pub author: String,
    pub updated_at: String,
    pub number: Option<u32>,
    pub state: Option<String>,
    pub url: String,
}

/// Profile Health Report (Milestone 2) - 8 verification checks
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileHealthReport {
    pub token_valid: HealthCheck,
    pub scopes_check: HealthCheck,
    pub rate_limit: HealthCheck,
    pub vault_sync: HealthCheck,
    pub git_helper: HealthCheck,
    pub ssh_auth: HealthCheck,
    pub commit_signing: HealthCheck,
    pub org_bindings: HealthCheck,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HealthCheck {
    pub status: HealthStatus,
    pub message: String,
    pub details: Option<String>,
    pub fix_action: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HealthStatus {
    #[default]
    Unknown,
    Pass,
    Warn,
    Fail,
}
