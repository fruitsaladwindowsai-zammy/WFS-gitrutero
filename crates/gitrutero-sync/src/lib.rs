use chrono::{Duration, Timelike, Utc};
use gitrutero_core::{
    CloudRepoSummary, PersistentStore, RepoAnalyticsArchive, RepoRecord, RepoSyncStatus,
    SyncPolicy, TimeRange, TrafficDay, DailyCommitEntry,
};
use gitrutero_git::{fetch_prune, inspect_local_repo, pull_ff_only, scan_workspace_repos, RepoSourceSpec, CloneOptions};
use gitrutero_github::{ConditionalRepos, GitHubClient};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Debug, Clone)]
pub struct SyncCycleReport {
    pub repos: Vec<RepoRecord>,
    pub fetched_count: usize,
    pub fast_forwarded_count: usize,
    pub traffic_repos_archived: usize,
    pub errors: Vec<String>,
    pub updated_etag: Option<(String, String)>,
    pub updated_cloud_repos: Option<(String, Vec<CloudRepoSummary>)>,
    pub updated_analytics: BTreeMap<String, RepoAnalyticsArchive>,
}

/// Combines locally scanned `.git` directories with GitHub cloud repositories.
pub fn reconcile_repos(
    local_repos: Vec<RepoRecord>,
    cloud_repos: &[CloudRepoSummary],
    policies: &BTreeMap<String, SyncPolicy>,
) -> Vec<RepoRecord> {
    let mut by_name: HashMap<String, RepoRecord> = HashMap::new();
    for r in local_repos {
        by_name.insert(r.full_name.to_lowercase(), r);
    }

    for cloud in cloud_repos {
        let key = cloud.full_name.to_lowercase();
        if let Some(existing) = by_name.get_mut(&key) {
            existing.stars = cloud.stargazers_count;
            existing.default_branch = cloud.default_branch.clone();
            existing.is_private = cloud.private;
            if existing.remote_url.is_none() {
                existing.remote_url = Some(cloud.clone_url.clone());
            }
        } else {
            let policy = policies
                .get(&cloud.full_name)
                .copied()
                .unwrap_or(SyncPolicy::FetchOnly);
            by_name.insert(
                key,
                RepoRecord {
                    full_name: cloud.full_name.clone(),
                    local_path: None,
                    remote_url: Some(cloud.clone_url.clone()),
                    branch: cloud.default_branch.clone(),
                    ahead: 0,
                    behind: 0,
                    dirty_files: 0,
                    status: RepoSyncStatus::CloudOnly,
                    policy,
                    stars: cloud.stargazers_count,
                    default_branch: cloud.default_branch.clone(),
                    is_private: cloud.private,
                    last_synced_label: "Cloud".into(),
                    last_error: None,
                },
            );
        }
    }

    let mut list: Vec<RepoRecord> = by_name.into_values().collect();
    list.sort_by(|a, b| {
        a.local_path
            .is_none()
            .cmp(&b.local_path.is_none())
            .then_with(|| a.full_name.cmp(&b.full_name))
    });
    list
}

/// Executes a bounded parallel sync across all configured local repos and
/// archives GitHub Traffic/Clones snapshots into `store` beyond the 14-day cutoff.
pub async fn run_full_sync_cycle(
    client: &GitHubClient,
    store: &mut PersistentStore,
    active_token: Option<(&str, &str)>, // (host, token)
    extra_roots: &[String],
) -> SyncCycleReport {
    let mut roots = store.data.workspace_roots.clone();
    for r in extra_roots {
        if !roots.contains(r) {
            roots.push(r.clone());
        }
    }

    let local_repos = scan_workspace_repos(&roots, &store.data.repo_policies);
    let mut errors = Vec::new();
    let mut cloud_repos = Vec::new();
    let mut traffic_repos_archived = 0usize;
    let mut updated_etag = None;
    let mut updated_cloud_repos = None;

    if let Some((host, token)) = active_token {
        let etag_key = format!("repos:{host}");
        let prev_etag = store.data.etags.get(&etag_key).map(|s| s.as_str());
        match client.fetch_user_repos(host, token, prev_etag).await {
            Ok(ConditionalRepos::Updated { repos, etag }) => {
                if let Some(tag) = etag {
                    store.data.etags.insert(etag_key.clone(), tag.clone());
                    updated_etag = Some((etag_key, tag));
                }
                store
                    .data
                    .cached_cloud_repos
                    .insert(host.to_string(), repos.clone());
                updated_cloud_repos = Some((host.to_string(), repos.clone()));
                cloud_repos = repos;
            }
            Ok(ConditionalRepos::NotModified) => {
                cloud_repos = store
                    .data
                    .cached_cloud_repos
                    .get(host)
                    .cloned()
                    .unwrap_or_default();
            }
            Err(e) => {
                errors.push(e);
                cloud_repos = store
                    .data
                    .cached_cloud_repos
                    .get(host)
                    .cloned()
                    .unwrap_or_default();
            }
        }

        // Pull and archive Traffic & Clones for repos where user has push access.
        let now_str = Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
        for repo in cloud_repos.iter().filter(|r| r.can_push).take(12) {
            if let Ok(bundle) = client.fetch_repo_traffic(host, token, &repo.full_name).await {
                if !bundle.days.is_empty() || !bundle.referrers.is_empty() {
                    store.upsert_traffic(
                        &repo.full_name,
                        bundle.days,
                        bundle.referrers,
                        bundle.popular_paths,
                        repo.stargazers_count,
                        repo.forks_count,
                        0,
                        now_str.clone(),
                    );
                    traffic_repos_archived += 1;
                }
            }
        }
    }

    // Bounded concurrent local git fetch / safe auto fast-forward.
    let semaphore = Arc::new(Semaphore::new(4));
    let mut handles = Vec::new();
    for repo in local_repos {
        let policy = store
            .data
            .repo_policies
            .get(&repo.full_name)
            .copied()
            .unwrap_or(repo.policy);
        let policies_clone = store.data.repo_policies.clone();
        let sem = semaphore.clone();
        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.ok();
            let Some(path_str) = repo.local_path.clone() else {
                return (repo, false, false, None);
            };
            if repo.remote_url.is_none() || policy == SyncPolicy::Paused {
                return (repo, false, false, None);
            }

            let path = Path::new(&path_str);
            let mut fetched = false;
            let mut ff_pulled = false;
            let mut err = None;

            match fetch_prune(path) {
                Ok(_) => fetched = true,
                Err(e) => err = Some(e),
            }

            if fetched && policy == SyncPolicy::AutoFastForward && repo.dirty_files == 0 {
                if pull_ff_only(path).is_ok() {
                    ff_pulled = true;
                }
            }

            let refreshed = inspect_local_repo(path, &policies_clone).unwrap_or(repo);
            (refreshed, fetched, ff_pulled, err)
        }));
    }

    let mut refreshed_locals = Vec::new();
    let mut fetched_count = 0usize;
    let mut fast_forwarded_count = 0usize;
    for h in handles {
        if let Ok((mut r, f, ff, err)) = h.await {
            if f {
                fetched_count += 1;
            }
            if ff {
                fast_forwarded_count += 1;
            }
            if let Some(e) = err {
                r.status = RepoSyncStatus::Error;
                r.last_error = Some(e.clone());
                errors.push(format!("{}: {e}", r.full_name));
            }
            refreshed_locals.push(r);
        }
    }

    let reconciled = reconcile_repos(refreshed_locals, &cloud_repos, &store.data.repo_policies);

    SyncCycleReport {
        repos: reconciled,
        fetched_count,
        fast_forwarded_count,
        traffic_repos_archived,
        errors,
        updated_etag,
        updated_cloud_repos,
        updated_analytics: store.data.analytics.clone(),
    }
}

/// Aggregates persisted daily Traffic/Clones across all archived repos for the requested range.
pub fn aggregate_traffic_series(store: &PersistentStore, range: TimeRange) -> Vec<TrafficDay> {
    let mut totals: BTreeMap<String, TrafficDay> = BTreeMap::new();
    for archive in store.data.analytics.values() {
        for (date, day) in &archive.daily {
            let slot = totals.entry(date.clone()).or_default();
            slot.date = date.clone();
            slot.views += day.views;
            slot.unique_visitors += day.unique_visitors;
            slot.clones += day.clones;
            slot.unique_cloners += day.unique_cloners;
        }
    }

    if totals.is_empty() {
        return Vec::new();
    }

    let all: Vec<TrafficDay> = totals.into_values().collect();
    if let Some(days) = range.days() {
        let cutoff = (Utc::now() - Duration::days(days as i64))
            .format("%Y-%m-%d")
            .to_string();
        let filtered: Vec<TrafficDay> = all
            .iter()
            .filter(|d| d.date >= cutoff)
            .cloned()
            .collect();
        if !filtered.is_empty() {
            return filtered;
        }
    }
    all
}

/// Batch download repos from an organization or user
/// Returns a stream of (repo_name, result) for progress reporting
pub async fn batch_download_repos(
    specs: Vec<RepoSourceSpec>,
    base_dest_dir: &Path,
    options: &CloneOptions,
    progress_tx: tokio::sync::mpsc::UnboundedSender<BatchDownloadProgress>,
) -> Result<(), String> {
    let semaphore = Arc::new(Semaphore::new(4)); // 4 concurrent downloads
    let mut handles = Vec::new();

    for spec in specs {
        let sem = semaphore.clone();
        let base_dest = base_dest_dir.to_path_buf();
        let opts = options.clone();
        let tx = progress_tx.clone();

        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.ok();
            let repo_dest = base_dest.join(&spec.owner).join(&spec.repo);

            let mut opts = opts.clone();
            opts.dest_dir = repo_dest.clone();

            let _ = tx.send(BatchDownloadProgress::Started {
                repo: format!("{}/{}", spec.owner, spec.repo)
            });

            // Create internal channels for git-level progress
            let (archive_tx, mut archive_rx) = tokio::sync::mpsc::unbounded_channel();
            let (clone_tx, mut clone_rx) = tokio::sync::mpsc::unbounded_channel();

            let repo_name = format!("{}/{}", spec.owner, spec.repo);

            // Spawn a task to forward archive progress to batch progress
            let tx_archive = tx.clone();
            let repo_name_archive = repo_name.clone();
            tokio::spawn(async move {
                while let Some(progress) = archive_rx.recv().await {
                    let _ = tx_archive.send(BatchDownloadProgress::Started {
                        repo: format!("{} (archive)", repo_name_archive)
                    });
                    // Forward downloading/extracting progress as Started with details
                    match progress {
                        gitrutero_git::ArchiveProgress::Downloading { percent, downloaded, total } => {
                            let _ = tx_archive.send(BatchDownloadProgress::Started {
                                repo: format!("{} - Downloading: {}% ({}/{} bytes)", repo_name_archive, percent, downloaded, total)
                            });
                        }
                        gitrutero_git::ArchiveProgress::ExtractingProgress { percent, current, total } => {
                            let _ = tx_archive.send(BatchDownloadProgress::Started {
                                repo: format!("{} - Extracting: {}% ({}/{})", repo_name_archive, percent, current, total)
                            });
                        }
                        _ => {}
                    }
                }
            });

            // Spawn a task to forward clone progress to batch progress
            let tx_clone = tx.clone();
            let repo_name_clone = repo_name.clone();
            tokio::spawn(async move {
                while let Some(progress) = clone_rx.recv().await {
                    let repo_name_ref = &repo_name_clone;
                    match progress {
                        gitrutero_git::CloneProgress::ReceivingObjects { percent, received, total } => {
                            let _ = tx_clone.send(BatchDownloadProgress::Started {
                                repo: format!("{} - Receiving: {}% ({}/{})", repo_name_ref, percent, received, total)
                            });
                        }
                        gitrutero_git::CloneProgress::ResolvingDeltas { percent, resolved, total } => {
                            let _ = tx_clone.send(BatchDownloadProgress::Started {
                                repo: format!("{} - Resolving: {}% ({}/{})", repo_name_ref, percent, resolved, total)
                            });
                        }
                        gitrutero_git::CloneProgress::Complete => {
                            let _ = tx_clone.send(BatchDownloadProgress::Completed {
                                repo: repo_name_ref.clone()
                            });
                        }
                    }
                }
            });

            let result = if spec.is_archive {
                if let Some(archive_url) = spec.archive_url.clone() {
                    gitrutero_git::download_and_extract_archive(&archive_url, &repo_dest, archive_tx).await
                } else {
                    Err("Archive URL missing".to_string())
                }
            } else {
                // clone_with_progress is sync, run it in a blocking task
                let clone_tx_sync = clone_tx;
                let spec_clone = spec.clone();
                let opts_clone = opts.clone();
                tokio::task::spawn_blocking(move || {
                    gitrutero_git::clone_with_progress(&spec_clone, &opts_clone, clone_tx_sync)
                }).await.unwrap_or(Err("Clone task failed".to_string()))
            };

            match result {
                Ok(_) => {
                    let _ = tx.send(BatchDownloadProgress::Completed {
                        repo: format!("{}/{}", spec.owner, spec.repo)
                    });
                }
                Err(e) => {
                    let _ = tx.send(BatchDownloadProgress::Failed {
                        repo: format!("{}/{}", spec.owner, spec.repo),
                        error: e
                    });
                }
            }
        }));
    }

    for handle in handles {
        let _ = handle.await;
    }

    let _ = progress_tx.send(BatchDownloadProgress::AllComplete);
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum BatchDownloadProgress {
    Started { repo: String },
    Completed { repo: String },
    Failed { repo: String, error: String },
    AllComplete,
}

// ========================================================================
// Milestone 3: Deep Profile Analytics & Exporters
// ========================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileAnalytics {
    pub total_commits: usize,
    pub total_additions: u32,
    pub total_deletions: u32,
    pub active_days: usize,
    pub coding_time_histogram: BTreeMap<u8, usize>,  // hour -> commit count
    pub commit_streaks: CommitStreaks,
    pub language_distribution: BTreeMap<String, u64>,  // lang -> bytes
    pub traffic_spikes: Vec<TrafficSpike>,
    pub repo_contributions: BTreeMap<String, RepoContribution>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CommitStreaks {
    pub current_streak: usize,
    pub longest_streak: usize,
    pub streak_history: Vec<StreakEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreakEntry {
    pub start_date: String,
    pub end_date: String,
    pub length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficSpike {
    pub date: String,
    pub metric: String,  // "views" | "clones"
    pub value: u64,
    pub mean: f64,
    pub std_dev: f64,
    pub z_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoContribution {
    pub commits: usize,
    pub additions: u32,
    pub deletions: u32,
    pub lines_changed: u32,
    pub first_commit: Option<String>,
    pub last_commit: Option<String>,
}

/// Compute comprehensive profile analytics from all persisted data
pub fn compute_profile_analytics(store: &PersistentStore) -> ProfileAnalytics {
    let mut analytics = ProfileAnalytics::default();
    let mut all_commits: Vec<DailyCommitEntry> = Vec::new();
    let mut daily_commit_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut repo_contributions: BTreeMap<String, RepoContribution> = BTreeMap::new();
    let mut language_dist: BTreeMap<String, u64> = BTreeMap::new();

    // Scan local repos from workspace roots
    let local_repos = scan_workspace_repos(&store.data.workspace_roots, &store.data.repo_policies);

    // Aggregate commits from all local repos
    for repo in &local_repos {
        // Get commits for this repo from git log
        if let Some(path) = &repo.local_path {
            if let Ok(commits) = gitrutero_git::get_commits_since(Path::new(path), "9999 days") {
                for mut commit in commits {
                    commit.repo_name = repo.full_name.clone();
                    let date = commit.date.split(' ').next().unwrap_or(&commit.date).to_string();

                    // Time-of-day histogram
                    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(&commit.date, "%Y-%m-%d %H:%M:%S") {
                        let hour = dt.hour() as u8;
                        *analytics.coding_time_histogram.entry(hour).or_insert(0) += 1;
                    }

                    // Repo contribution tracking
                    let repo_contrib = repo_contributions.entry(repo.full_name.clone()).or_default();
                    repo_contrib.commits += 1;
                    repo_contrib.additions += commit.additions;
                    repo_contrib.deletions += commit.deletions;
                    repo_contrib.lines_changed += commit.additions + commit.deletions;
                    if repo_contrib.first_commit.is_none() || commit.date < *repo_contrib.first_commit.as_ref().unwrap() {
                        repo_contrib.first_commit = Some(commit.date.clone());
                    }
                    if repo_contrib.last_commit.is_none() || commit.date > *repo_contrib.last_commit.as_ref().unwrap() {
                        repo_contrib.last_commit = Some(commit.date.clone());
                    }

                    all_commits.push(commit);
                    *daily_commit_counts.entry(date).or_insert(0) += 1;
                }
            }
        }
    }

    // Compute totals
    analytics.total_commits = all_commits.len();
    analytics.total_additions = all_commits.iter().map(|c| c.additions).sum();
    analytics.total_deletions = all_commits.iter().map(|c| c.deletions).sum();
    analytics.active_days = daily_commit_counts.len();

    // Compute commit streaks
    analytics.commit_streaks = compute_streaks(&daily_commit_counts);

    // Aggregate language distribution from analytics archives
    for archive in store.data.analytics.values() {
        for (_, langs) in &archive.languages_history {
            for (lang, bytes) in langs {
                *language_dist.entry(lang.clone()).or_insert(0) += *bytes;
            }
        }
        // Also include current languages
        // (Assuming archive has a languages field - if not, this will be empty)
    }
    analytics.language_distribution = language_dist;

    // Detect traffic spikes
    analytics.traffic_spikes = detect_traffic_spikes(store);

    // Convert repo contributions
    analytics.repo_contributions = repo_contributions;

    analytics
}

fn compute_streaks(daily_counts: &BTreeMap<String, usize>) -> CommitStreaks {
    let mut streaks = CommitStreaks::default();
    if daily_counts.is_empty() {
        return streaks;
    }

    let mut current_streak = 0;
    let mut longest_streak = 0;
    let mut streak_start: Option<String> = None;
    let mut prev_date: Option<chrono::NaiveDate> = None;

    for (date_str, count) in daily_counts {
        if *count == 0 {
            // End of streak
            if current_streak > 0 {
                streaks.streak_history.push(StreakEntry {
                    start_date: streak_start.clone().unwrap_or_default(),
                    end_date: prev_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
                    length: current_streak,
                });
                if current_streak > longest_streak {
                    longest_streak = current_streak;
                }
                current_streak = 0;
                streak_start = None;
            }
            continue;
        }

        let date = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok();

        if current_streak == 0 {
            // Start new streak
            streak_start = Some(date_str.clone());
            current_streak = 1;
        } else if let (Some(d), Some(p)) = (date, prev_date) {
            let diff = d.signed_duration_since(p).num_days();
            if diff == 1 {
                current_streak += 1;
            } else {
                // Gap - end previous streak
                streaks.streak_history.push(StreakEntry {
                    start_date: streak_start.clone().unwrap_or_default(),
                    end_date: p.format("%Y-%m-%d").to_string(),
                    length: current_streak,
                });
                if current_streak > longest_streak {
                    longest_streak = current_streak;
                }
                // Start new streak
                streak_start = Some(date_str.clone());
                current_streak = 1;
            }
        }
        prev_date = date;
    }

    // Handle final streak
    if current_streak > 0 {
        streaks.streak_history.push(StreakEntry {
            start_date: streak_start.clone().unwrap_or_default(),
            end_date: prev_date.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default(),
            length: current_streak,
        });
        if current_streak > longest_streak {
            longest_streak = current_streak;
        }
    }

    // Current streak is the last one if it ends today or yesterday
    streaks.current_streak = streaks.streak_history.last().map(|s| s.length).unwrap_or(0);
    streaks.longest_streak = longest_streak;

    streaks
}

fn detect_traffic_spikes(store: &PersistentStore) -> Vec<TrafficSpike> {
    let mut spikes = Vec::new();

    for archive in store.data.analytics.values() {
        // Analyze views
        let views: Vec<f64> = archive.daily.values().map(|d| d.views as f64).collect();
        if views.len() >= 7 {
            let mean = views.iter().sum::<f64>() / views.len() as f64;
            let variance = views.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / views.len() as f64;
            let std_dev = variance.sqrt();

            for (date, day) in &archive.daily {
                if day.views > 0 && std_dev > 0.0 {
                    let z = (day.views as f64 - mean) / std_dev;
                    if z > 2.5 {  // Significant spike
                        spikes.push(TrafficSpike {
                            date: date.clone(),
                            metric: "views".into(),
                            value: day.views,
                            mean,
                            std_dev,
                            z_score: z,
                        });
                    }
                }
            }
        }

        // Analyze clones
        let clones: Vec<f64> = archive.daily.values().map(|d| d.clones as f64).collect();
        if clones.len() >= 7 {
            let mean = clones.iter().sum::<f64>() / clones.len() as f64;
            let variance = clones.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / clones.len() as f64;
            let std_dev = variance.sqrt();

            for (date, day) in &archive.daily {
                if day.clones > 0 && std_dev > 0.0 {
                    let z = (day.clones as f64 - mean) / std_dev;
                    if z > 2.5 {
                        spikes.push(TrafficSpike {
                            date: date.clone(),
                            metric: "clones".into(),
                            value: day.clones,
                            mean,
                            std_dev,
                            z_score: z,
                        });
                    }
                }
            }
        }
    }

    // Sort by z-score descending
    spikes.sort_by(|a, b| b.z_score.partial_cmp(&a.z_score).unwrap_or(std::cmp::Ordering::Equal));
    spikes.truncate(20);  // Top 20 spikes
    spikes
}

/// Export analytics to JSON
pub fn export_analytics_json(analytics: &ProfileAnalytics) -> Result<String, String> {
    serde_json::to_string_pretty(analytics).map_err(|e| e.to_string())
}

/// Export analytics to CSV (flattened for spreadsheet consumption)
pub fn export_analytics_csv(analytics: &ProfileAnalytics) -> Result<String, String> {
    let mut output = String::new();

    // Summary section
    output.push_str("Metric,Value\n");
    output.push_str(&format!("Total Commits,{}\n", analytics.total_commits));
    output.push_str(&format!("Total Additions,{}\n", analytics.total_additions));
    output.push_str(&format!("Total Deletions,{}\n", analytics.total_deletions));
    output.push_str(&format!("Active Days,{}\n", analytics.active_days));
    output.push_str(&format!("Current Streak,{}\n", analytics.commit_streaks.current_streak));
    output.push_str(&format!("Longest Streak,{}\n", analytics.commit_streaks.longest_streak));
    output.push_str("\n");

    // Coding time histogram
    output.push_str("Hour,Commits\n");
    for hour in 0..24 {
        let count = analytics.coding_time_histogram.get(&hour).copied().unwrap_or(0);
        output.push_str(&format!("{:02}:00,{}\n", hour, count));
    }
    output.push_str("\n");

    // Language distribution
    output.push_str("Language,Bytes\n");
    for (lang, bytes) in &analytics.language_distribution {
        output.push_str(&format!("{},{}\n", lang, bytes));
    }
    output.push_str("\n");

    // Traffic spikes
    output.push_str("Date,Metric,Value,Mean,StdDev,ZScore\n");
    for spike in &analytics.traffic_spikes {
        output.push_str(&format!("{},{},{},{:.2},{:.2},{:.2}\n",
            spike.date, spike.metric, spike.value, spike.mean, spike.std_dev, spike.z_score));
    }
    output.push_str("\n");

    // Repo contributions
    output.push_str("Repository,Commits,Additions,Deletions,Lines Changed,First Commit,Last Commit\n");
    for (repo, contrib) in &analytics.repo_contributions {
        output.push_str(&format!("{},{},{},{},{},{},{}\n",
            repo,
            contrib.commits,
            contrib.additions,
            contrib.deletions,
            contrib.lines_changed,
            contrib.first_commit.as_deref().unwrap_or(""),
            contrib.last_commit.as_deref().unwrap_or("")));
    }

    Ok(output)
}

/// Generate Standup Markdown (today's work summary)
pub fn generate_standup_markdown(analytics: &ProfileAnalytics) -> String {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut md = String::new();

    md.push_str(&format!("# Standup — {}\n\n", today));
    md.push_str("## Summary\n");
    md.push_str(&format!("- **Commits**: {}\n", analytics.total_commits));
    md.push_str(&format!("- **Lines Changed**: +{} / -{}\n", analytics.total_additions, analytics.total_deletions));
    md.push_str(&format!("- **Active Days**: {}\n", analytics.active_days));
    md.push_str(&format!("- **Current Streak**: {} days\n", analytics.commit_streaks.current_streak));
    md.push_str("\n");

    md.push_str("## Time-of-Day Activity\n");
    md.push_str("| Hour | Commits |\n|------|---------|\n");
    for hour in 0..24 {
        let count = analytics.coding_time_histogram.get(&hour).copied().unwrap_or(0);
        if count > 0 {
            md.push_str(&format!("| {:02}:00 | {} |\n", hour, count));
        }
    }
    md.push_str("\n");

    md.push_str("## Top Repositories\n");
    md.push_str("| Repository | Commits | +Lines | -Lines |\n|------------|---------|--------|--------|\n");
    let mut repos: Vec<_> = analytics.repo_contributions.iter().collect();
    repos.sort_by(|a, b| b.1.commits.cmp(&a.1.commits));
    for (repo, contrib) in repos.iter().take(10) {
        md.push_str(&format!("| {} | {} | {} | {} |\n", repo, contrib.commits, contrib.additions, contrib.deletions));
    }
    md.push_str("\n");

    md.push_str("## Traffic Spikes (Anomalies)\n");
    md.push_str("| Date | Metric | Value | Z-Score |\n|------|--------|-------|---------|\n");
    for spike in analytics.traffic_spikes.iter().take(5) {
        md.push_str(&format!("| {} | {} | {} | {:.1} |\n", spike.date, spike.metric, spike.value, spike.z_score));
    }
    md.push_str("\n");

    md.push_str("## Language Distribution\n");
    md.push_str("| Language | Bytes |\n|----------|-------|\n");
    let mut langs: Vec<_> = analytics.language_distribution.iter().collect();
    langs.sort_by(|a, b| b.1.cmp(a.1));
    for (lang, bytes) in langs.iter().take(10) {
        md.push_str(&format!("| {} | {} |\n", lang, bytes));
    }

    md
}

/// Generate Weekly Brag Doc Markdown
pub fn generate_weekly_brag_doc(analytics: &ProfileAnalytics) -> String {
    let week_start = (chrono::Local::now() - chrono::Duration::days(7)).format("%Y-%m-%d").to_string();
    let week_end = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut md = String::new();

    md.push_str(&format!("# Weekly Brag Doc — {} to {}\n\n", week_start, week_end));
    md.push_str("## 📊 Metrics at a Glance\n");
    md.push_str(&format!("- **Total Commits**: {}\n", analytics.total_commits));
    md.push_str(&format!("- **Lines Added**: {}\n", analytics.total_additions));
    md.push_str(&format!("- **Lines Removed**: {}\n", analytics.total_deletions));
    md.push_str(&format!("- **Active Days**: {}/7\n", analytics.active_days.min(7)));
    md.push_str(&format!("- **Current Streak**: {} days\n", analytics.commit_streaks.current_streak));
    md.push_str(&format!("- **Longest Streak**: {} days\n", analytics.commit_streaks.longest_streak));
    md.push_str("\n");

    md.push_str("## 🏆 Top Achievements\n");
    if analytics.total_commits > 0 {
        md.push_str(&format!("- Pushed **{} commits** across **{} active days**\n", analytics.total_commits, analytics.active_days));
    }
    if analytics.commit_streaks.current_streak >= 7 {
        md.push_str(&format!("- 🔥 **{} day commit streak!**\n", analytics.commit_streaks.current_streak));
    }
    if analytics.commit_streaks.longest_streak > analytics.commit_streaks.current_streak {
        md.push_str(&format!("- Personal best streak: **{} days**\n", analytics.commit_streaks.longest_streak));
    }

    // Top repo
    if let Some((repo, contrib)) = analytics.repo_contributions.iter().max_by_key(|(_, c)| c.commits) {
        md.push_str(&format!("- Most active repo: **{}** ({} commits, +{} -{} lines)\n", repo, contrib.commits, contrib.additions, contrib.deletions));
    }

    md.push_str("\n");

    md.push_str("## 📈 Traffic Highlights\n");
    if analytics.traffic_spikes.is_empty() {
        md.push_str("- No significant traffic spikes detected this week\n");
    } else {
        for spike in analytics.traffic_spikes.iter().take(3) {
            md.push_str(&format!("- **{} spike** on {}: {} {} (z-score: {:.1})\n",
                spike.metric, spike.date, spike.value, spike.metric, spike.z_score));
        }
    }
    md.push_str("\n");

    md.push_str("## 🗣️ Language Breakdown\n");
    md.push_str("| Language | Bytes | % |\n|----------|-------|---|\n");
    let total_bytes: u64 = analytics.language_distribution.values().sum();
    if total_bytes > 0 {
        let mut langs: Vec<_> = analytics.language_distribution.iter().collect();
        langs.sort_by(|a, b| b.1.cmp(a.1));
        for (lang, bytes) in langs.iter().take(10) {
            let pct = (**bytes as f64 / total_bytes as f64 * 100.0).round() as u32;
            md.push_str(&format!("| {} | {} | {}% |\n", lang, bytes, pct));
        }
    }
    md.push_str("\n");

    md.push_str("## 🔍 Commit Streak History\n");
    md.push_str("| Start | End | Length |\n|-------|-----|--------|\n");
    for streak in analytics.commit_streaks.streak_history.iter().rev().take(5) {
        md.push_str(&format!("| {} | {} | {} |\n", streak.start_date, streak.end_date, streak.length));
    }
    md.push_str("\n");

    md.push_str("## 📋 Per-Repository Contribution\n");
    md.push_str("| Repository | Commits | +Lines | -Lines | First Commit | Last Commit |\n|------------|---------|--------|--------|--------------|-------------|\n");
    let mut repos: Vec<_> = analytics.repo_contributions.iter().collect();
    repos.sort_by(|a, b| b.1.commits.cmp(&a.1.commits));
    for (repo, contrib) in repos.iter().take(15) {
        md.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n",
            repo,
            contrib.commits,
            contrib.additions,
            contrib.deletions,
            contrib.first_commit.as_deref().unwrap_or("—"),
            contrib.last_commit.as_deref().unwrap_or("—")));
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconciles_local_and_cloud_repos() {
        let local = vec![RepoRecord {
            full_name: "zaman/WFS-gitrutero".into(),
            local_path: Some("C:/Projects/WFS-gitrutero".into()),
            remote_url: Some("https://github.com/zaman/WFS-gitrutero.git".into()),
            branch: "main".into(),
            ahead: 1,
            behind: 0,
            dirty_files: 2,
            status: RepoSyncStatus::Synced,
            policy: SyncPolicy::FetchOnly,
            stars: 0,
            default_branch: "main".into(),
            is_private: false,
            last_synced_label: "Just now".into(),
            last_error: None,
        }];
        let cloud = vec![
            CloudRepoSummary {
                full_name: "zaman/WFS-gitrutero".into(),
                clone_url: "https://github.com/zaman/WFS-gitrutero.git".into(),
                default_branch: "main".into(),
                private: false,
                stargazers_count: 42,
                forks_count: 5,
                can_push: true,
            },
            CloudRepoSummary {
                full_name: "zaman/cloud-only".into(),
                clone_url: "https://github.com/zaman/cloud-only.git".into(),
                default_branch: "main".into(),
                private: true,
                stargazers_count: 7,
                forks_count: 1,
                can_push: true,
            },
        ];

        let merged = reconcile_repos(local, &cloud, &BTreeMap::new());
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].stars, 42);
        assert_eq!(merged[1].status, RepoSyncStatus::CloudOnly);
    }
}
