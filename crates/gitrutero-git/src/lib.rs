use chrono::Local;
use gitrutero_core::{
    ChangedFile, CommitNode, ConflictResolution, CredentialVault, DailyCommitEntry,
    DailyWorkSummary, MergeConflictBlock, MergeConflictFile, PersistentStore, RepoRecord,
    RepoSyncStatus, SyncPolicy, WorktreeInfo,
};

pub use gitrutero_core::models::RebaseAction;
pub use gitrutero_core::models::RebaseEntry;
use gitrutero_diff::{build_single_hunk_patch, build_single_line_patch, parse_unified_diff, DiffLineKind, FileDiff};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

// Archive handling imports
use flate2::read::GzDecoder;
use tar::Archive;
use zip::ZipArchive;

// ========================================================================
// Universal Repository Source Specification (Milestone 2)
// ========================================================================

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RepoSourceSpec {
    pub provider: RepoProvider,
    pub host: String,
    pub owner: String,
    pub repo: String,
    pub branch: Option<String>,
    pub is_archive: bool,
    pub archive_url: Option<String>,
    pub auth_override: Option<AuthOverride>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum RepoProvider {
    GitHub,
    GitHubEnterprise,
    GitLab,
    Bitbucket,
    Gitea,
    Forgejo,
    Codeberg,
    AzureDevOps,
    SourceHut,
    GenericGit,
    Local,
    Archive,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AuthOverride {
    pub username: String,
    pub token: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CloneOptions {
    pub depth: Option<usize>,
    pub treeless: bool,
    pub recurse_submodules: bool,
    pub lfs_pull: bool,
    pub dest_dir: PathBuf,
    pub branch: Option<String>,
}

impl Default for CloneOptions {
    fn default() -> Self {
        Self {
            depth: None,
            treeless: false,
            recurse_submodules: false,
            lfs_pull: false,
            dest_dir: PathBuf::from("."),
            branch: None,
        }
    }
}

/// Parse a repository source string into a RepoSourceSpec
pub fn parse_repo_source(input: &str) -> Result<RepoSourceSpec, String> {
    let input = input.trim();

    // Check for archive URLs first
    if input.ends_with(".zip") || input.ends_with(".tar.gz") || input.ends_with(".tgz") {
        return parse_archive_source(input);
    }

    // Check for local file:// or bare repo path
    if input.starts_with("file://") {
        return parse_local_source(input);
    }
    if input.starts_with('/') || (input.len() >= 2 && input.chars().nth(1) == Some(':')) {
        // Windows absolute path like C:\path or Unix /path
        if Path::new(input).join(".git").exists() || Path::new(input).exists() {
            return parse_local_source(input);
        }
    }

    // SSH format: git@host:owner/repo.git
    if let Some(rest) = input.strip_prefix("git@") {
        if let Some((host, path)) = rest.split_once(':') {
            let (owner, repo) = parse_owner_repo(path)?;
            return Ok(RepoSourceSpec {
                provider: detect_provider(host),
                host: host.to_string(),
                owner,
                repo,
                branch: None,
                is_archive: false,
                archive_url: None,
                auth_override: None,
            });
        }
    }

    // SSH URL format: ssh://git@host/owner/repo.git
    if let Some(rest) = input.strip_prefix("ssh://") {
        if let Some((host, path)) = rest.split_once('/') {
            let (owner, repo) = parse_owner_repo(path)?;
            return Ok(RepoSourceSpec {
                provider: detect_provider(host),
                host: host.to_string(),
                owner,
                repo,
                branch: None,
                is_archive: false,
                archive_url: None,
                auth_override: None,
            });
        }
    }

    // HTTP/HTTPS URLs
    if let Some(rest) = input.strip_prefix("https://") {
        return parse_https_source(rest, "https");
    }
    if let Some(rest) = input.strip_prefix("http://") {
        return parse_https_source(rest, "http");
    }

    // Simple shorthand: owner/repo (default to GitHub)
    if input.matches('/').count() == 1 && !input.contains('.') && !input.contains(':') {
        let (owner, repo) = parse_owner_repo(input)?;
        return Ok(RepoSourceSpec {
            provider: RepoProvider::GitHub,
            host: "github.com".to_string(),
            owner,
            repo,
            branch: None,
            is_archive: false,
            archive_url: None,
            auth_override: None,
        });
    }

    Err(format!("Unable to parse repository source: {}", input))
}

fn parse_owner_repo(path: &str) -> Result<(String, String), String> {
    let clean = path.trim_end_matches(".git");
    let parts: Vec<&str> = clean.split('/').collect();
    if parts.len() >= 2 {
        Ok((parts[parts.len() - 2].to_string(), parts[parts.len() - 1].to_string()))
    } else {
        Err("Invalid owner/repo format".to_string())
    }
}


fn detect_provider(host: &str) -> RepoProvider {
    let host_lower = host.to_lowercase();
    if host_lower.contains("github") {
        if host_lower == "github.com" {
            RepoProvider::GitHub
        } else {
            RepoProvider::GitHubEnterprise
        }
    } else if host_lower.contains("gitlab") {
        RepoProvider::GitLab
    } else if host_lower.contains("bitbucket") {
        RepoProvider::Bitbucket
    } else if host_lower.contains("gitea") || host_lower.contains("forgejo") {
        RepoProvider::Gitea
    } else if host_lower.contains("codeberg") {
        RepoProvider::Codeberg
    } else if host_lower.contains("dev.azure") || host_lower.contains("visualstudio") {
        RepoProvider::AzureDevOps
    } else if host_lower.contains("sr.ht") {
        RepoProvider::SourceHut
    } else {
        RepoProvider::GenericGit
    }
}

fn parse_https_source(rest: &str, _scheme: &str) -> Result<RepoSourceSpec, String> {
    let (host, path) = rest.split_once('/')
        .ok_or_else(|| "Invalid HTTPS URL".to_string())?;

    let provider = detect_provider(host);

    // Strip branch from path if present (/tree/branch or /blob/branch)
    let (clean_path, branch) = strip_branch_path(path);

    // Handle different provider URL structures
    let (owner, repo) = match provider {
        RepoProvider::GitHub | RepoProvider::GitHubEnterprise => {
            parse_owner_repo(&clean_path)?
        }
        RepoProvider::GitLab => {
            // GitLab supports nested groups: group/subgroup/repo
            parse_owner_repo(&clean_path)?
        }
        RepoProvider::Bitbucket => {
            // Bitbucket: workspace/repo
            parse_owner_repo(&clean_path)?
        }
        RepoProvider::Gitea | RepoProvider::Forgejo | RepoProvider::Codeberg => {
            // Gitea/Forgejo/Codeberg: owner/repo
            parse_owner_repo(&clean_path)?
        }
        RepoProvider::AzureDevOps => {
            // Azure DevOps: org/project/_git/repo
            let parts: Vec<&str> = clean_path.split('/').collect();
            if parts.len() >= 4 && parts[2] == "_git" {
                Ok((parts[1].to_string(), parts[3].to_string()))
            } else {
                parse_owner_repo(&clean_path)
            }?
        }
        RepoProvider::SourceHut => {
            // SourceHut: ~user/repo
            let clean = clean_path.trim_start_matches('~');
            parse_owner_repo(&clean)?
        }
        _ => parse_owner_repo(&clean_path)?,
    };

    Ok(RepoSourceSpec {
        provider,
        host: host.to_string(),
        owner,
        repo,
        branch,
        is_archive: false,
        archive_url: None,
        auth_override: None,
    })
}

fn strip_branch_path(path: &str) -> (String, Option<String>) {
    // GitHub/GitLab/Bitbucket: /tree/branch or /blob/branch
    if let Some(idx) = path.find("/tree/") {
        let base = &path[..idx];
        let branch = path[idx + 6..].split('/').next().map(|s| s.to_string());
        return (base.to_string(), branch);
    }
    if let Some(idx) = path.find("/blob/") {
        let base = &path[..idx];
        let branch = path[idx + 6..].split('/').next().map(|s| s.to_string());
        return (base.to_string(), branch);
    }
    // GitLab: /-/tree/branch
    if let Some(idx) = path.find("/-/tree/") {
        let base = &path[..idx];
        let branch = path[idx + 8..].split('/').next().map(|s| s.to_string());
        return (base.to_string(), branch);
    }
    // Azure DevOps: /_git/repo?version=GBbranch
    if let Some(idx) = path.find("?version=") {
        let base = &path[..idx];
        let version = &path[idx + 9..];
        let branch = version.strip_prefix("GB").map(|s| s.to_string());
        return (base.to_string(), branch);
    }
    (path.to_string(), None)
}

fn parse_archive_source(url: &str) -> Result<RepoSourceSpec, String> {
    let (host, _) = url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .and_then(|u| u.split_once('/'))
        .ok_or_else(|| "Invalid archive URL".to_string())?;

    let provider = detect_provider(host);
    let repo_name = url.split('/').last().unwrap_or("repo").trim_end_matches(".zip").trim_end_matches(".tar.gz").trim_end_matches(".tgz");

    Ok(RepoSourceSpec {
        provider,
        host: host.to_string(),
        owner: "archive".to_string(),
        repo: repo_name.to_string(),
        branch: None,
        is_archive: true,
        archive_url: Some(url.to_string()),
        auth_override: None,
    })
}

fn parse_local_source(path: &str) -> Result<RepoSourceSpec, String> {
    let clean = path.strip_prefix("file://").unwrap_or(path);
    let path_buf = Path::new(clean);
    let repo_name = path_buf.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("local-repo")
        .to_string();

    Ok(RepoSourceSpec {
        provider: RepoProvider::Local,
        host: "local".to_string(),
        owner: "local".to_string(),
        repo: repo_name,
        branch: None,
        is_archive: false,
        archive_url: None,
        auth_override: None,
    })
}

/// Build git clone command from RepoSourceSpec and CloneOptions
pub fn build_clone_command(spec: &RepoSourceSpec, options: &CloneOptions) -> Vec<String> {
    let mut cmd = vec!["git".to_string(), "clone".to_string()];

    // Progress flag
    cmd.push("--progress".to_string());

    // Depth
    if let Some(depth) = options.depth {
        cmd.push("--depth".to_string());
        cmd.push(depth.to_string());
    } else if options.treeless {
        cmd.push("--filter=blob:none".to_string());
    }

    // Submodules
    if options.recurse_submodules {
        cmd.push("--recurse-submodules".to_string());
    }

    // Branch
    if let Some(branch) = &options.branch {
        cmd.push("--branch".to_string());
        cmd.push(branch.clone());
    } else if let Some(branch) = &spec.branch {
        cmd.push("--branch".to_string());
        cmd.push(branch.clone());
    }

    // URL
    let url = build_clone_url(spec);
    cmd.push(url);

    // Destination
    cmd.push(options.dest_dir.to_string_lossy().to_string());

    cmd
}

fn build_clone_url(spec: &RepoSourceSpec) -> String {
    if spec.is_archive {
        return spec.archive_url.clone().unwrap_or_default();
    }

    match spec.provider {
        RepoProvider::GitHub => format!("https://github.com/{}/{}.git", spec.owner, spec.repo),
        RepoProvider::GitHubEnterprise => format!("https://{}/{}/{}.git", spec.host, spec.owner, spec.repo),
        RepoProvider::GitLab => format!("https://{}/{}/{}.git", spec.host, spec.owner, spec.repo),
        RepoProvider::Bitbucket => format!("https://bitbucket.org/{}/{}.git", spec.owner, spec.repo),
        RepoProvider::Gitea | RepoProvider::Forgejo | RepoProvider::Codeberg => {
            format!("https://{}/{}/{}.git", spec.host, spec.owner, spec.repo)
        }
        RepoProvider::AzureDevOps => format!("https://{}/{}/_git/{}.git", spec.host, spec.owner, spec.repo),
        RepoProvider::SourceHut => format!("https://git.sr.ht/~{}/{}", spec.owner, spec.repo),
        RepoProvider::GenericGit => format!("https://{}/{}/{}.git", spec.host, spec.owner, spec.repo),
        RepoProvider::Local => spec.repo.clone(),
        RepoProvider::Archive => spec.archive_url.clone().unwrap_or_default(),
    }
}

/// Clone with live progress streaming
pub fn clone_with_progress(
    spec: &RepoSourceSpec,
    options: &CloneOptions,
    progress_tx: tokio::sync::mpsc::UnboundedSender<CloneProgress>,
) -> Result<(), String> {

    let cmd = build_clone_command(spec, options);
    let mut child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn git clone: {}", e))?;

    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;

    // Read stderr line by line for progress
    let reader = std::io::BufReader::new(stderr);
    for line in reader.lines() {
        let line = line.map_err(|e| e.to_string())?;
        if let Some(progress) = parse_clone_progress(&line) {
            let _ = progress_tx.send(progress);
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        // LFS pull if requested
        if options.lfs_pull {
            let _ = run_git(&options.dest_dir, &["lfs", "pull"]);
        }
        let _ = progress_tx.send(CloneProgress::Complete);
        Ok(())
    } else {
        Err("Clone failed".to_string())
    }
}

/// Download and extract archive (.zip, .tar.gz, .tgz)
pub async fn download_and_extract_archive(
    url: &str,
    dest_dir: &Path,
    progress_tx: tokio::sync::mpsc::UnboundedSender<ArchiveProgress>,
) -> Result<(), String> {
    let client = reqwest::Client::new();

    // Send starting progress
    let _ = progress_tx.send(ArchiveProgress::Starting);

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download archive: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download failed with status: {}", response.status()));
    }

    let total_size = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut bytes = Vec::new();

    let mut stream = response.bytes_stream();
    use futures_util::StreamExt as _;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| format!("Stream error: {}", e))?;
        downloaded += chunk.len() as u64;
        bytes.extend_from_slice(&chunk);

        if total_size > 0 {
            let percent = ((downloaded as f64 / total_size as f64) * 100.0) as u32;
            let _ = progress_tx.send(ArchiveProgress::Downloading {
                percent: percent.min(100),
                downloaded,
                total: total_size,
            });
        }
    }

    let _ = progress_tx.send(ArchiveProgress::Extracting);

    // Extract based on file extension
    let url_lower = url.to_lowercase();
    if url_lower.ends_with(".zip") {
        extract_zip(&bytes, dest_dir, &progress_tx).await?;
    } else if url_lower.ends_with(".tar.gz") || url_lower.ends_with(".tgz") {
        extract_tar_gz(&bytes, dest_dir, &progress_tx).await?;
    } else {
        return Err("Unsupported archive format".to_string());
    }

    let _ = progress_tx.send(ArchiveProgress::Complete);
    Ok(())
}

async fn extract_zip(
    bytes: &[u8],
    dest_dir: &Path,
    progress_tx: &tokio::sync::mpsc::UnboundedSender<ArchiveProgress>,
) -> Result<(), String> {
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Failed to open zip: {}", e))?;

    let total_files = archive.len();
    for i in 0..total_files {
        let mut file = archive.by_index(i).map_err(|e| format!("Failed to read zip entry: {}", e))?;
        let outpath = dest_dir.join(file.name());

        if file.is_dir() {
            fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut outfile = fs::File::create(&outpath).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut outfile).map_err(|e| e.to_string())?;
        }

        let percent = ((i + 1) as f64 / total_files as f64 * 100.0) as u32;
        let _ = progress_tx.send(ArchiveProgress::ExtractingProgress {
            percent,
            current: i + 1,
            total: total_files,
        });
    }
    Ok(())
}

async fn extract_tar_gz(
    bytes: &[u8],
    dest_dir: &Path,
    progress_tx: &tokio::sync::mpsc::UnboundedSender<ArchiveProgress>,
) -> Result<(), String> {
    let cursor = std::io::Cursor::new(bytes);
    let gz = GzDecoder::new(cursor);
    let mut archive = Archive::new(gz);
    let entries: Vec<_> = archive.entries().map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    let total_files = entries.len();

    for (i, mut entry) in entries.into_iter().enumerate() {
        let path = entry.path().map_err(|e| e.to_string())?;
        let outpath = dest_dir.join(path);

        if entry.header().entry_type().is_dir() {
            fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            entry.unpack(&outpath).map_err(|e| e.to_string())?;
        }

        let percent = ((i + 1) as f64 / total_files as f64 * 100.0) as u32;
        let _ = progress_tx.send(ArchiveProgress::ExtractingProgress {
            percent,
            current: i + 1,
            total: total_files,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ArchiveProgress {
    Starting,
    Downloading { percent: u32, downloaded: u64, total: u64 },
    Extracting,
    ExtractingProgress { percent: u32, current: usize, total: usize },
    Complete,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum CloneProgress {
    ReceivingObjects { percent: u32, received: u64, total: u64 },
    ResolvingDeltas { percent: u32, resolved: u64, total: u64 },
    Complete,
}

fn parse_clone_progress(line: &str) -> Option<CloneProgress> {
    let line = line.trim();
    // Receiving objects:  25% (100/400), 1.23 MiB | 2.00 MiB/s
    if line.starts_with("Receiving objects:") {
        if let Some(percent_str) = line.split('%').next().and_then(|s| s.split_whitespace().last()) {
            if let Ok(percent) = percent_str.parse::<u32>() {
                let parts: Vec<&str> = line.split('(').nth(1)?.split('/').collect();
                if parts.len() == 2 {
                    let received = parts[0].parse().unwrap_or(0);
                    let total = parts[1].split(')').next()?.parse().unwrap_or(0);
                    return Some(CloneProgress::ReceivingObjects {
                        percent,
                        received,
                        total,
                    });
                }
            }
        }
    }
    // Resolving deltas:  50% (200/400)
    if line.starts_with("Resolving deltas:") {
        if let Some(percent_str) = line.split('%').next().and_then(|s| s.split_whitespace().last()) {
            if let Ok(percent) = percent_str.parse::<u32>() {
                let parts: Vec<&str> = line.split('(').nth(1)?.split('/').collect();
                if parts.len() == 2 {
                    let resolved = parts[0].parse().unwrap_or(0);
                    let total = parts[1].split(')').next()?.parse().unwrap_or(0);
                    return Some(CloneProgress::ResolvingDeltas {
                        percent,
                        resolved,
                        total,
                    });
                }
            }
        }
    }
    None
}

/// Discover public repos for a user/org from various providers
pub async fn discover_public_org_or_user_repos(
    host: &str,
    owner: &str,
) -> Result<Vec<RepoSourceSpec>, String> {
    let provider = detect_provider(host);
    let client = reqwest::Client::new();
    let mut specs = Vec::new();

    match provider {
        RepoProvider::GitHub | RepoProvider::GitHubEnterprise => {
            let base_url = if provider == RepoProvider::GitHub {
                "https://api.github.com".to_string()
            } else {
                format!("https://{}/api/v3", host)
            };

            // Try orgs first, then users
            for endpoint in [format!("{}/orgs/{}/repos", base_url, owner), format!("{}/users/{}/repos", base_url, owner)] {
                if let Ok(resp) = client.get(&endpoint).send().await {
                    if resp.status().is_success() {
                        if let Ok(repos) = resp.json::<serde_json::Value>().await {
                            if let Some(arr) = repos.as_array() {
                                for repo in arr {
                                    if let (Some(name), Some(full_name)) = (
                                        repo.get("name").and_then(|v| v.as_str()),
                                        repo.get("full_name").and_then(|v| v.as_str()),
                                    ) {
                                        let parts: Vec<&str> = full_name.split('/').collect();
                                        if parts.len() == 2 {
                                            specs.push(RepoSourceSpec {
                                                provider: provider.clone(),
                                                host: host.to_string(),
                                                owner: parts[0].to_string(),
                                                repo: name.to_string(),
                                                branch: None,
                                                is_archive: false,
                                                archive_url: None,
                                                auth_override: None,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                        break; // Found repos, stop trying other endpoint
                    }
                }
            }
        }
        RepoProvider::GitLab => {
            // GitLab API: /api/v4/groups/{group}/projects or /api/v4/users/{user}/projects
            for endpoint in [
                format!("https://{}/api/v4/groups/{}/projects", host, owner),
                format!("https://{}/api/v4/users/{}/projects", host, owner),
            ] {
                if let Ok(resp) = client.get(&endpoint).send().await {
                    if resp.status().is_success() {
                        if let Ok(projects) = resp.json::<serde_json::Value>().await {
                            if let Some(arr) = projects.as_array() {
                                for proj in arr {
                                    if let Some(path) = proj.get("path_with_namespace").and_then(|v| v.as_str()) {
                                        let parts: Vec<&str> = path.split('/').collect();
                                        if parts.len() >= 2 {
                                            specs.push(RepoSourceSpec {
                                                provider: RepoProvider::GitLab,
                                                host: host.to_string(),
                                                owner: parts[..parts.len()-1].join("/"),
                                                repo: parts[parts.len()-1].to_string(),
                                                branch: None,
                                                is_archive: false,
                                                archive_url: None,
                                                auth_override: None,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
        RepoProvider::Gitea | RepoProvider::Forgejo | RepoProvider::Codeberg => {
            // Gitea API: /api/v1/users/{user}/repos or /api/v1/orgs/{org}/repos
            for endpoint in [
                format!("https://{}/api/v1/users/{}/repos", host, owner),
                format!("https://{}/api/v1/orgs/{}/repos", host, owner),
            ] {
                if let Ok(resp) = client.get(&endpoint).send().await {
                    if resp.status().is_success() {
                        if let Ok(repos) = resp.json::<serde_json::Value>().await {
                            if let Some(arr) = repos.as_array() {
                                for repo in arr {
                                    if let Some(name) = repo.get("name").and_then(|v| v.as_str()) {
                                        specs.push(RepoSourceSpec {
                                            provider: provider.clone(),
                                            host: host.to_string(),
                                            owner: owner.to_string(),
                                            repo: name.to_string(),
                                            branch: None,
                                            is_archive: false,
                                            archive_url: None,
                                            auth_override: None,
                                        });
                                    }
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
        _ => {
            return Err("Provider not supported for batch discovery".to_string());
        }
    }

    Ok(specs)
}

fn git_cmd(repo_path: Option<&Path>) -> Command {
    let mut cmd = Command::new("git");
    if let Some(p) = repo_path {
        cmd.current_dir(p);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn run_git(repo_path: &Path, args: &[&str]) -> Result<String, String> {
    let out = git_cmd(Some(repo_path))
        .args(args)
        .output()
        .map_err(|e| format!("failed to spawn git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

pub fn normalize_github_slug(remote_url: &str) -> Option<String> {
    let trimmed = remote_url.trim().trim_end_matches(".git");
    if let Some(rest) = trimmed.strip_prefix("https://github.com/") {
        return Some(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("http://github.com/") {
        return Some(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("git@github.com:") {
        return Some(rest.to_string());
    }
    if let Some(idx) = trimmed.find("://") {
        let after = &trimmed[idx + 3..];
        if let Some(slash) = after.find('/') {
            let slug = &after[slash + 1..];
            if slug.contains('/') {
                return Some(slug.to_string());
            }
        }
    }
    None
}

pub fn scan_workspace_repos(
    roots: &[String],
    policies: &BTreeMap<String, SyncPolicy>,
) -> Vec<RepoRecord> {
    let mut found_paths: Vec<PathBuf> = Vec::new();
    for root in roots {
        let p = PathBuf::from(root);
        if p.join(".git").exists() {
            found_paths.push(p.clone());
        }
        if p.is_dir() {
            collect_git_dirs(&p, 0, 3, &mut found_paths);
        }
    }
    found_paths.sort();
    found_paths.dedup();

    found_paths
        .into_iter()
        .filter_map(|p| inspect_local_repo(&p, policies).ok())
        .collect()
}

fn collect_git_dirs(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
    if depth >= max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || name_str == "node_modules" || name_str == "target" {
            continue;
        }
        if path.join(".git").exists() {
            out.push(path);
        } else {
            collect_git_dirs(&path, depth + 1, max_depth, out);
        }
    }
}

pub fn inspect_local_repo(
    repo_path: &Path,
    policies: &BTreeMap<String, SyncPolicy>,
) -> Result<RepoRecord, String> {
    let status_out = run_git(repo_path, &["status", "--porcelain=v2", "--branch"])?;
    let mut branch = "HEAD".to_string();
    let mut ahead = 0u32;
    let mut behind = 0u32;
    let mut dirty_files = 0usize;

    for line in status_out.lines() {
        if let Some(rest) = line.strip_prefix("# branch.head ") {
            branch = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("# branch.ab ") {
            for part in rest.split_whitespace() {
                if let Some(a) = part.strip_prefix('+') {
                    ahead = a.parse().unwrap_or(0);
                } else if let Some(b) = part.strip_prefix('-') {
                    behind = b.parse().unwrap_or(0);
                }
            }
        } else if !line.starts_with('#') && !line.trim().is_empty() {
            dirty_files += 1;
        }
    }

    let remote_url = run_git(repo_path, &["remote", "get-url", "origin"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let folder_name = repo_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "repo".to_string());

    let full_name = remote_url
        .as_deref()
        .and_then(normalize_github_slug)
        .unwrap_or_else(|| format!("local/{folder_name}"));

    let status = if remote_url.is_none() {
        RepoSyncStatus::LocalOnly
    } else if dirty_files > 0 && behind > 0 {
        RepoSyncStatus::DirtyBehind
    } else {
        RepoSyncStatus::Synced
    };

    let policy = policies
        .get(&full_name)
        .copied()
        .unwrap_or(SyncPolicy::FetchOnly);

    Ok(RepoRecord {
        full_name,
        local_path: Some(repo_path.to_string_lossy().to_string()),
        remote_url,
        branch,
        ahead,
        behind,
        dirty_files,
        status,
        policy,
        stars: 0,
        default_branch: "main".to_string(),
        is_private: false,
        last_synced_label: "Just now".to_string(),
        last_error: None,
    })
}

pub fn read_changed_files(repo_path: &Path) -> Result<Vec<ChangedFile>, String> {
    let out = run_git(repo_path, &["status", "--porcelain=v1"])?;
    let numstat_unstaged = parse_numstat(&run_git(repo_path, &["diff", "--numstat"]).unwrap_or_default());
    let numstat_staged = parse_numstat(&run_git(repo_path, &["diff", "--cached", "--numstat"]).unwrap_or_default());

    let mut files = Vec::new();
    for line in out.lines() {
        if line.len() < 4 {
            continue;
        }
        let x = line.chars().next().unwrap_or(' ');
        let y = line.chars().nth(1).unwrap_or(' ');
        let path = line[3..].trim().trim_matches('"').to_string();

        if x != ' ' && x != '?' {
            let (add, del) = numstat_staged.get(&path).copied().unwrap_or((0, 0));
            files.push(ChangedFile {
                path: path.clone(),
                status_code: x.to_string(),
                staged: true,
                additions: add,
                deletions: del,
                virtual_lane: "feat/default".to_string(),
            });
        }
        if y != ' ' || x == '?' {
            let (add, del) = numstat_unstaged.get(&path).copied().unwrap_or((0, 0));
            files.push(ChangedFile {
                path,
                status_code: if x == '?' { "?".into() } else { y.to_string() },
                staged: false,
                additions: add,
                deletions: del,
                virtual_lane: "Unassigned".to_string(),
            });
        }
    }
    Ok(files)
}

fn parse_numstat(raw: &str) -> HashMap<String, (usize, usize)> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let mut parts = line.split('\t');
        let a = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let d = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        if let Some(p) = parts.next() {
            map.insert(p.to_string(), (a, d));
        }
    }
    map
}

pub fn read_file_diff(repo_path: &Path, file_path: &str, staged: bool) -> Result<FileDiff, String> {
    let args = if staged {
        vec!["diff", "--cached", "--", file_path]
    } else {
        vec!["diff", "--", file_path]
    };
    let raw = run_git(repo_path, &args)?;
    if raw.trim().is_empty() {
        // Untracked file fallback: synthesize added lines preview.
        let full = repo_path.join(file_path);
        if full.is_file() {
            if let Ok(content) = fs::read_to_string(&full) {
                let lines: Vec<&str> = content.lines().take(200).collect();
                let mut synth = format!(
                    "--- /dev/null\n+++ b/{file_path}\n@@ -0,0 +1,{} @@\n",
                    lines.len()
                );
                for l in lines {
                    synth.push('+');
                    synth.push_str(l);
                    synth.push('\n');
                }
                return Ok(parse_unified_diff(&synth, file_path));
            }
        }
    }
    Ok(parse_unified_diff(&raw, file_path))
}

pub fn stage_file(repo_path: &Path, file_path: &str) -> Result<(), String> {
    run_git(repo_path, &["add", "--", file_path]).map(|_| ())
}

pub fn unstage_file(repo_path: &Path, file_path: &str) -> Result<(), String> {
    run_git(repo_path, &["restore", "--staged", "--", file_path]).map(|_| ())
}

pub fn stage_hunk(repo_path: &Path, file_diff: &FileDiff, hunk_index: usize) -> Result<(), String> {
    let patch = build_single_hunk_patch(file_diff, hunk_index)
        .ok_or_else(|| "Hunk index out of bounds".to_string())?;
    let mut child = git_cmd(Some(repo_path))
        .args(["apply", "--cached", "--unidiff-zero", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(patch.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn commit_changes(
    repo_path: &Path,
    summary: &str,
    description: &str,
    amend: bool,
) -> Result<String, String> {
    let full_msg = if description.trim().is_empty() {
        summary.trim().to_string()
    } else {
        format!("{}\n\n{}", summary.trim(), description.trim())
    };
    let mut args = vec!["commit", "-m", &full_msg];
    if amend {
        args.push("--amend");
    }
    run_git(repo_path, &args)
}

pub fn capture_head_sha(repo_path: &Path) -> Option<String> {
    run_git(repo_path, &["rev-parse", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn reset_to_sha(repo_path: &Path, sha: &str) -> Result<String, String> {
    run_git(repo_path, &["reset", "--mixed", sha])
}

pub fn fetch_prune(repo_path: &Path) -> Result<String, String> {
    run_git(repo_path, &["fetch", "--all", "--prune"])
}

pub fn pull_ff_only(repo_path: &Path) -> Result<String, String> {
    run_git(repo_path, &["pull", "--ff-only"])
}

pub fn push_current(repo_path: &Path) -> Result<String, String> {
    run_git(repo_path, &["push"])
}

pub fn list_branches(repo_path: &Path) -> Result<Vec<String>, String> {
    let out = run_git(repo_path, &["branch", "--format=%(refname:short)"])?;
    Ok(out
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

pub fn checkout_branch(repo_path: &Path, branch: &str) -> Result<String, String> {
    run_git(repo_path, &["checkout", branch])
}

pub fn create_and_checkout_branch(repo_path: &Path, branch: &str) -> Result<String, String> {
    run_git(repo_path, &["checkout", "-b", branch])
}

/// Checkout a PR by fetching it from origin and creating a local branch
pub fn checkout_pr(repo_path: &Path, pr_number: u32) -> Result<String, String> {
    run_git(repo_path, &["fetch", "origin", &format!("pull/{pr_number}/head:pr-{pr_number}")])?;
    run_git(repo_path, &["checkout", &format!("pr-{pr_number}")])
}

pub fn clone_repo(url: &str, dest_dir: &Path) -> Result<String, String> {
    if let Some(parent) = dest_dir.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let out = git_cmd(None)
        .args(["clone", url, &dest_dir.to_string_lossy()])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(dest_dir.to_string_lossy().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn read_commit_graph(repo_path: &Path, limit: usize) -> Vec<CommitNode> {
    let limit_arg = format!("-n{limit}");
    let Ok(out) = run_git(
        repo_path,
        &[
            "log",
            "--all",
            &limit_arg,
            "--format=%H%x1f%h%x1f%P%x1f%D%x1f%an%x1f%ar%x1f%s",
        ],
    ) else {
        return Vec::new();
    };

    let mut nodes = Vec::new();
    let mut active_lanes: Vec<String> = Vec::new();

    for line in out.lines() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() < 7 {
            continue;
        }
        let sha = cols[0].to_string();
        let short_sha = cols[1].to_string();
        let parents: Vec<String> = cols[2].split_whitespace().map(|s| s.to_string()).collect();
        let refs: Vec<String> = cols[3]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let author = cols[4].to_string();
        let relative_time = cols[5].to_string();
        let message = cols[6].to_string();

        let lane = active_lanes
            .iter()
            .position(|id| id == &sha)
            .unwrap_or_else(|| {
                active_lanes.push(sha.clone());
                active_lanes.len() - 1
            });

        if let Some(first_parent) = parents.first() {
            active_lanes[lane] = first_parent.clone();
        } else {
            active_lanes.remove(lane);
        }
        for extra in parents.iter().skip(1) {
            if !active_lanes.contains(extra) {
                active_lanes.push(extra.clone());
            }
        }

        let pr_number = extract_pr_number(&message);
        nodes.push(CommitNode {
            sha,
            short_sha,
            message,
            author,
            relative_time,
            parents,
            refs,
            lane: lane.min(5),
            pr_number,
            ci_passed: Some(true),
        });
    }
    nodes
}

fn extract_pr_number(msg: &str) -> Option<u32> {
    if let Some(idx) = msg.find("(#") {
        let rest = &msg[idx + 2..];
        if let Some(end) = rest.find(')') {
            return rest[..end].parse().ok();
        }
    }
    None
}

/// Get all commits since a given number of days ago
pub fn get_commits_since(repo_path: &Path, since: &str) -> Result<Vec<DailyCommitEntry>, String> {
    let out = run_git(
        repo_path,
        &[
            "log",
            &format!("--since={}", since),
            "--format=COMMIT\x1f%h\x1f%ad\x1f%s",
            "--date=format:%Y-%m-%d %H:%M:%S",
            "--numstat",
        ],
    )?;

    let mut commits = Vec::new();
    let mut cur: Option<DailyCommitEntry> = None;

    for line in out.lines() {
        if let Some(rest) = line.strip_prefix("COMMIT\x1f") {
            if let Some(c) = cur.take() {
                commits.push(c);
            }
            let parts: Vec<&str> = rest.split('\x1f').collect();
            if parts.len() >= 3 {
                cur = Some(DailyCommitEntry {
                    repo_name: String::new(), // Will be filled by caller
                    sha: parts[0].to_string(),
                    date: parts[1].to_string(),
                    message: parts[2].to_string(),
                    additions: 0,
                    deletions: 0,
                });
            }
        } else if let Some(c) = cur.as_mut() {
            let mut p = line.split('\t');
            if let (Some(a), Some(d)) = (
                p.next().and_then(|s| s.parse::<u32>().ok()),
                p.next().and_then(|s| s.parse::<u32>().ok()),
            ) {
                c.additions += a;
                c.deletions += d;
            }
        }
    }
    if let Some(c) = cur.take() {
        commits.push(c);
    }

    Ok(commits)
}

pub fn read_today_work(repos: &[RepoRecord]) -> DailyWorkSummary {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let mut commits = Vec::new();
    let mut active_repos = Vec::new();
    let mut total_add = 0u32;
    let mut total_del = 0u32;

    for repo in repos {
        let Some(path_str) = &repo.local_path else {
            continue;
        };
        let path = Path::new(path_str);
        if let Ok(out) = run_git(
            path,
            &[
                "log",
                "--since=midnight",
                "--format=COMMIT%x1f%h%x1f%ad%x1f%s",
                "--date=short",
                "--numstat",
            ],
        ) {
            let mut cur: Option<DailyCommitEntry> = None;
            let mut repo_had_commit = false;
            for line in out.lines() {
                if let Some(rest) = line.strip_prefix("COMMIT\x1f") {
                    if let Some(c) = cur.take() {
                        total_add += c.additions;
                        total_del += c.deletions;
                        commits.push(c);
                    }
                    let parts: Vec<&str> = rest.split('\x1f').collect();
                    if parts.len() >= 3 {
                        repo_had_commit = true;
                        cur = Some(DailyCommitEntry {
                            repo_name: repo.full_name.clone(),
                            sha: parts[0].to_string(),
                            date: parts[1].to_string(),
                            message: parts[2].to_string(),
                            additions: 0,
                            deletions: 0,
                        });
                    }
                } else if let Some(c) = cur.as_mut() {
                    let mut p = line.split('\t');
                    if let (Some(a), Some(d)) = (
                        p.next().and_then(|s| s.parse::<u32>().ok()),
                        p.next().and_then(|s| s.parse::<u32>().ok()),
                    ) {
                        c.additions += a;
                        c.deletions += d;
                    }
                }
            }
            if let Some(c) = cur.take() {
                total_add += c.additions;
                total_del += c.deletions;
                commits.push(c);
            }
            if repo_had_commit || repo.dirty_files > 0 {
                active_repos.push(repo.full_name.clone());
            }
        }
    }

    DailyWorkSummary {
        date: today,
        total_commits: commits.len(),
        additions: total_add,
        deletions: total_del,
        active_repos,
        commits,
    }
}

pub fn list_worktrees(repo_path: &Path) -> Vec<WorktreeInfo> {
    let Ok(out) = run_git(repo_path, &["worktree", "list", "--porcelain"]) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    let mut cur_path = String::new();
    let mut cur_head = String::new();
    let mut cur_branch = String::from("detached");

    for line in out.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            if !cur_path.is_empty() {
                items.push(WorktreeInfo {
                    path: cur_path.clone(),
                    branch: cur_branch.clone(),
                    head_sha: cur_head.clone(),
                    is_primary: items.is_empty(),
                });
            }
            cur_path = p.to_string();
            cur_head.clear();
            cur_branch = "detached".to_string();
        } else if let Some(h) = line.strip_prefix("HEAD ") {
            cur_head = h.chars().take(7).collect();
        } else if let Some(b) = line.strip_prefix("branch refs/heads/") {
            cur_branch = b.to_string();
        }
    }
    if !cur_path.is_empty() {
        items.push(WorktreeInfo {
            path: cur_path,
            branch: cur_branch,
            head_sha: cur_head,
            is_primary: items.is_empty(),
        });
    }
    items
}

pub fn read_conflicted_files(repo_path: &Path) -> Vec<MergeConflictFile> {
    let Ok(out) = run_git(repo_path, &["diff", "--name-only", "--diff-filter=U"]) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for file in out.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        if let Ok(content) = fs::read_to_string(repo_path.join(file)) {
            let blocks = parse_conflict_markers(&content);
            if !blocks.is_empty() {
                result.push(MergeConflictFile {
                    path: file.to_string(),
                    blocks,
                });
            }
        }
    }
    result
}

pub fn parse_conflict_markers(content: &str) -> Vec<MergeConflictBlock> {
    let mut blocks = Vec::new();
    let mut in_ours = false;
    let mut in_theirs = false;
    let mut ours_label = String::new();
    let mut ours = Vec::new();
    let mut theirs = Vec::new();

    for line in content.lines() {
        if let Some(lbl) = line.strip_prefix("<<<<<<< ") {
            in_ours = true;
            in_theirs = false;
            ours_label = lbl.trim().to_string();
            ours.clear();
            theirs.clear();
        } else if line.starts_with("=======") && in_ours {
            in_ours = false;
            in_theirs = true;
        } else if let Some(lbl) = line.strip_prefix(">>>>>>> ") {
            if in_theirs {
                let theirs_label = lbl.trim().to_string();
                blocks.push(MergeConflictBlock {
                    index: blocks.len(),
                    ours_label: ours_label.clone(),
                    theirs_label,
                    ours_lines: ours.clone(),
                    theirs_lines: theirs.clone(),
                    base_lines: Vec::new(),
                    resolution: None,
                });
            }
            in_ours = false;
            in_theirs = false;
        } else if in_ours {
            ours.push(line.to_string());
        } else if in_theirs {
            theirs.push(line.to_string());
        }
    }
    blocks
}

pub fn apply_conflict_resolutions(
    repo_path: &Path,
    file: &MergeConflictFile,
) -> Result<(), String> {
    let full = repo_path.join(&file.path);
    let content = fs::read_to_string(&full).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut block_idx = 0usize;
    let mut skipping = false;

    for line in content.lines() {
        if line.starts_with("<<<<<<< ") {
            skipping = true;
            if let Some(b) = file.blocks.get(block_idx) {
                match b.resolution {
                    Some(ConflictResolution::Ours) => out.extend(b.ours_lines.clone()),
                    Some(ConflictResolution::Theirs) => out.extend(b.theirs_lines.clone()),
                    Some(ConflictResolution::Both) => {
                        out.extend(b.ours_lines.clone());
                        out.extend(b.theirs_lines.clone());
                    }
                    None => out.push(line.to_string()),
                }
            }
            block_idx += 1;
        } else if line.starts_with(">>>>>>> ") && skipping {
            skipping = false;
        } else if !skipping {
            out.push(line.to_string());
        }
    }

    fs::write(&full, out.join("\n") + "\n").map_err(|e| e.to_string())?;
    if file.blocks.iter().all(|b| b.resolution.is_some()) {
        stage_file(repo_path, &file.path)?;
    }
    Ok(())
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Attempts zero-click import of an existing GitHub token from:
/// 1) `gh auth token` (GitHub CLI) if installed
/// 2) OS Git Credential Manager (`manager` / `osxkeychain` / `libsecret` / configured non-gitrutero helper)
pub fn detect_existing_github_credential(host: &str) -> Option<(String, String)> {
    // 1. Check GitHub CLI (`gh`) if present
    let mut gh_cmd = Command::new("gh");
    gh_cmd.args(["auth", "token", "--hostname", host]);
    #[cfg(target_os = "windows")]
    gh_cmd.creation_flags(CREATE_NO_WINDOW);
    if let Ok(out) = gh_cmd.output() {
        if out.status.success() {
            let tok = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !tok.is_empty() {
                return Some(("GitHub CLI (gh)".into(), tok));
            }
        }
    }

    // 2. Query OS Git Credential Manager (without invoking ourselves in a loop)
    let mut helpers: Vec<&str> = Vec::new();
    if cfg!(target_os = "windows") {
        helpers.push("manager");
        helpers.push("manager-core");
        helpers.push("wincred");
    } else if cfg!(target_os = "macos") {
        helpers.push("osxkeychain");
    } else {
        helpers.push("libsecret");
        helpers.push("store");
    }

    for helper in helpers {
        let mut child = match git_cmd(None)
            .args(["-c", &format!("credential.helper={helper}"), "credential", "fill"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => continue,
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = writeln!(stdin, "protocol=https\nhost={host}\n");
        }
        if let Ok(out) = child.wait_with_output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    if let Some(pass) = line.strip_prefix("password=") {
                        let tok = pass.trim().to_string();
                        if !tok.is_empty() {
                            return Some((format!("Git Credential Manager ({helper})"), tok));
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn detect_ssh_public_key() -> Option<(PathBuf, String)> {
    let ssh_dir = dirs::home_dir()?.join(".ssh");
    for name in ["id_ed25519_gitrutero.pub", "id_ed25519.pub", "id_rsa.pub"] {
        let p = ssh_dir.join(name);
        if p.is_file() {
            if let Ok(content) = fs::read_to_string(&p) {
                let trimmed = content.trim().to_string();
                if !trimmed.is_empty() {
                    return Some((p, trimmed));
                }
            }
        }
    }
    None
}

pub fn generate_or_load_ed25519_key(email: &str) -> Result<(PathBuf, String), String> {
    if let Some(existing) = detect_ssh_public_key() {
        return Ok(existing);
    }
    let home = dirs::home_dir().ok_or_else(|| "Could not locate home directory".to_string())?;
    let ssh_dir = home.join(".ssh");
    fs::create_dir_all(&ssh_dir).map_err(|e| e.to_string())?;
    let priv_path = ssh_dir.join("id_ed25519_gitrutero");
    let pub_path = ssh_dir.join("id_ed25519_gitrutero.pub");

    let mut cmd = Command::new("ssh-keygen");
    cmd.args([
        "-t",
        "ed25519",
        "-C",
        email,
        "-f",
        &priv_path.to_string_lossy(),
        "-N",
        "",
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed running ssh-keygen: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let pub_content = fs::read_to_string(&pub_path)
        .map_err(|e| e.to_string())?
        .trim()
        .to_string();
    Ok((pub_path, pub_content))
}

pub fn configure_git_identity_and_signing(
    name: &str,
    email: &str,
    pub_key_path: &Path,
) -> Result<(), String> {
    let key_str = pub_key_path.to_string_lossy().replace('\\', "/");
    for args in [
        vec!["config", "--global", "user.name", name],
        vec!["config", "--global", "user.email", email],
        vec!["config", "--global", "gpg.format", "ssh"],
        vec!["config", "--global", "user.signingkey", &key_str],
        vec!["config", "--global", "commit.gpgsign", "true"],
    ] {
        let out = git_cmd(None)
            .args(&args)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
    }
    Ok(())
}

pub fn is_credential_helper_installed() -> bool {
    git_cmd(None)
        .args(["config", "--global", "--get-all", "credential.helper"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.contains("gitrutero"))
        })
        .unwrap_or(false)
}

/// Safely prepends GitRutero as a credential helper while preserving existing
/// system helpers (like `manager`) as fallback.
pub fn install_global_credential_helper() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let helper_cmd = format!("\"{}\" credential-helper", exe.to_string_lossy().replace('\\', "/"));

    let existing: Vec<String> = git_cmd(None)
        .args(["config", "--global", "--get-all", "credential.helper"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.contains("gitrutero"))
                .collect()
        })
        .unwrap_or_default();

    let _ = git_cmd(None)
        .args(["config", "--global", "--unset-all", "credential.helper"])
        .output();

    let out = git_cmd(None)
        .args(["config", "--global", "--add", "credential.helper", &helper_cmd])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    for prev in existing {
        let _ = git_cmd(None)
            .args(["config", "--global", "--add", "credential.helper", &prev])
            .output();
    }
    Ok(helper_cmd)
}

/// Implements Git's `git-credential` helper protocol (`get`, `store`, `erase`).
pub fn run_credential_helper(op: &str) -> io::Result<()> {
    let stdin = io::stdin();
    let mut attrs = HashMap::new();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            attrs.insert(k.to_string(), v.to_string());
        }
    }

    let host = attrs.get("host").cloned().unwrap_or_else(|| "github.com".into());
    let store = PersistentStore::load_default();
    let vault = CredentialVault::default_vault();

    match op {
        "get" => {
            let matching = store
                .data
                .accounts
                .iter()
                .find(|a| a.host == host && a.active)
                .or_else(|| store.data.accounts.iter().find(|a| a.host == host));
            if let Some(acc) = matching {
                let key = format!("{}:{}", acc.host, acc.username);
                if let Some(token) = vault.load_token(&key) {
                    let mut stdout = io::stdout();
                    writeln!(stdout, "username={}", acc.username)?;
                    writeln!(stdout, "password={token}")?;
                    stdout.flush()?;
                }
            }
        }
        "store" => {
            if let (Some(username), Some(password)) =
                (attrs.get("username"), attrs.get("password"))
            {
                let key = format!("{host}:{username}");
                let _ = vault.store_token(&key, password);
            }
        }
        "erase" => {
            if let Some(username) = attrs.get("username") {
                let key = format!("{host}:{username}");
                let _ = vault.delete_token(&key);
            }
        }
        _ => {}
    }
    Ok(())
}

/// Stage a single line from a hunk using `build_single_line_patch`
pub fn stage_single_line(
    repo_path: &Path,
    file_diff: &FileDiff,
    hunk_idx: usize,
    line_idx: usize,
) -> Result<(), String> {
    let patch = build_single_line_patch(file_diff, hunk_idx, line_idx)
        .ok_or_else(|| "Line index out of bounds".to_string())?;
    let mut child = git_cmd(Some(repo_path))
        .args(["apply", "--cached", "--unidiff-zero", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(patch.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Discard a file (tracked or untracked)
pub fn discard_file(repo_path: &Path, file_path: &str, is_untracked: bool) -> Result<(), String> {
    if is_untracked {
        let full = repo_path.join(file_path);
        if full.exists() {
            fs::remove_file(&full).map_err(|e| e.to_string())?;
        }
        Ok(())
    } else {
        run_git(repo_path, &["checkout", "--", file_path]).map(|_| ())
    }
}

/// Discard a specific hunk from a file
pub fn discard_hunk(repo_path: &Path, file_diff: &FileDiff, hunk_idx: usize) -> Result<(), String> {
    let patch = build_single_hunk_patch(file_diff, hunk_idx)
        .ok_or_else(|| "Hunk index out of bounds".to_string())?;
    // Reverse the patch to discard
    let reversed_patch = reverse_patch(&patch);
    let mut child = git_cmd(Some(repo_path))
        .args(["apply", "--unidiff-zero", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(reversed_patch.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn reverse_patch(patch: &str) -> String {
    let mut out = String::new();
    for line in patch.lines() {
        if line.starts_with('+') {
            out.push('-');
            out.push_str(&line[1..]);
        } else if line.starts_with('-') {
            out.push('+');
            out.push_str(&line[1..]);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Export working tree patch (both staged and unstaged changes)
pub fn export_working_patch(repo_path: &Path) -> Result<String, String> {
    let mut patch = String::new();
    let staged = run_git(repo_path, &["diff", "--cached"])?;
    let unstaged = run_git(repo_path, &["diff"])?;
    if !staged.trim().is_empty() {
        patch.push_str(&staged);
        if !staged.ends_with('\n') {
            patch.push('\n');
        }
    }
    if !unstaged.trim().is_empty() {
        patch.push_str(&unstaged);
    }
    Ok(patch)
}

/// Apply a patch text to the working tree
pub fn apply_patch_text(repo_path: &Path, patch: &str) -> Result<(), String> {
    let mut child = git_cmd(Some(repo_path))
        .args(["apply", "--unidiff-zero", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(patch.as_bytes()).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Generate a smart Conventional Commit message from diff
pub fn draft_commit_message_from_diff(
    files: &[gitrutero_core::ChangedFile],
    diffs: &[FileDiff],
) -> String {
    let mut feat_files = Vec::new();
    let mut fix_files = Vec::new();
    let mut other_files = Vec::new();

    for (file, diff) in files.iter().zip(diffs.iter()) {
        let is_feat = diff
            .hunks
            .iter()
            .any(|h| h.lines.iter().filter(|l| l.kind == DiffLineKind::Added).any(|l| l.content.contains("fn ") || l.content.contains("struct ") || l.content.contains("impl ")));
        let is_fix = diff
            .hunks
            .iter()
            .any(|h| h.lines.iter().filter(|l| l.kind == DiffLineKind::Added).any(|l| l.content.contains("fix") || l.content.contains("bug") || l.content.contains("error")));

        if is_feat {
            feat_files.push(file.path.clone());
        } else if is_fix {
            fix_files.push(file.path.clone());
        } else {
            other_files.push(file.path.clone());
        }
    }

    let scope = if feat_files.len() == 1 {
        feat_files[0].split('/').next().unwrap_or("").to_string()
    } else if fix_files.len() == 1 {
        fix_files[0].split('/').next().unwrap_or("").to_string()
    } else {
        "".to_string()
    };

    if !feat_files.is_empty() {
        format!(
            "feat({}): {}",
            scope,
            feat_files.join(", ")
        )
    } else if !fix_files.is_empty() {
        format!(
            "fix({}): {}",
            scope,
            fix_files.join(", ")
        )
    } else {
        format!(
            "chore({}): update {}",
            scope,
            other_files.join(", ")
        )
    }
}

/// Search commits with optional diff content search
pub fn search_commits(
    repo_path: &Path,
    query: &str,
    search_diff_contents: bool,
    limit: usize,
) -> Result<Vec<CommitNode>, String> {
    let limit_arg = format!("-n{limit}");
    let format_arg = "--format=%H\x1f%h\x1f%P\x1f%D\x1f%an\x1f%ar\x1f%s";
    let args: Vec<&str> = if search_diff_contents {
        vec!["log", "--all", "-S", query, &limit_arg, format_arg]
    } else {
        vec!["log", "--all", "--grep", query, &limit_arg, format_arg]
    };
    let out = run_git(repo_path, &args)?;
    let mut nodes = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() < 7 {
            continue;
        }
        let sha = cols[0].to_string();
        let short_sha = cols[1].to_string();
        let parents: Vec<String> = cols[2].split_whitespace().map(|s| s.to_string()).collect();
        let refs: Vec<String> = cols[3]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let author = cols[4].to_string();
        let relative_time = cols[5].to_string();
        let message = cols[6].to_string();

        let lane = 0;
        let pr_number = extract_pr_number(&message);
        nodes.push(CommitNode {
            sha,
            short_sha,
            message,
            author,
            relative_time,
            parents,
            refs,
            lane,
            pr_number,
            ci_passed: Some(true),
        });
    }
    Ok(nodes)
}

/// List all stashes
pub fn list_stashes(repo_path: &Path) -> Result<Vec<StashInfo>, String> {
    let out = run_git(repo_path, &["stash", "list", "--format=%gd\x1f%gs\x1f%an\x1f%ar"])?;
    let mut stashes = Vec::new();
    for (idx, line) in out.lines().enumerate() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() >= 4 {
            stashes.push(StashInfo {
                index: idx,
                ref_name: cols[0].to_string(),
                message: cols[1].to_string(),
                author: cols[2].to_string(),
                relative_time: cols[3].to_string(),
            });
        }
    }
    Ok(stashes)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StashInfo {
    pub index: usize,
    pub ref_name: String,
    pub message: String,
    pub author: String,
    pub relative_time: String,
}

/// Save a stash with optional name and untracked files
pub fn save_stash(repo_path: &Path, name: Option<&str>, include_untracked: bool) -> Result<(), String> {
    let mut args = vec!["stash", "push"];
    if include_untracked {
        args.push("-u");
    }
    if let Some(n) = name {
        args.push("-m");
        args.push(n);
    }
    run_git(repo_path, &args).map(|_| ())
}

/// Apply a stash by index
pub fn apply_stash(repo_path: &Path, index: usize) -> Result<(), String> {
    run_git(repo_path, &["stash", "apply", &format!("stash@{{{index}}}")]).map(|_| ())
}

/// Pop a stash by index
pub fn pop_stash(repo_path: &Path, index: usize) -> Result<(), String> {
    run_git(repo_path, &["stash", "pop", &format!("stash@{{{index}}}")]).map(|_| ())
}

/// Drop a stash by index
pub fn drop_stash(repo_path: &Path, index: usize) -> Result<(), String> {
    run_git(repo_path, &["stash", "drop", &format!("stash@{{{index}}}")]).map(|_| ())
}

/// Read reflog
pub fn read_reflog(repo_path: &Path, limit: usize) -> Result<Vec<ReflogEntry>, String> {
    let out = run_git(repo_path, &["reflog", "--format=%gd\x1f%gs\x1f%h\x1f%an\x1f%ar", &format!("-n{limit}")])?;
    let mut entries = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() >= 5 {
            entries.push(ReflogEntry {
                ref_name: cols[0].to_string(),
                message: cols[1].to_string(),
                sha: cols[2].to_string(),
                author: cols[3].to_string(),
                relative_time: cols[4].to_string(),
            });
        }
    }
    Ok(entries)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReflogEntry {
    pub ref_name: String,
    pub message: String,
    pub sha: String,
    pub author: String,
    pub relative_time: String,
}

/// Cherry-pick a commit
pub fn cherry_pick_commit(repo_path: &Path, sha: &str) -> Result<(), String> {
    run_git(repo_path, &["cherry-pick", sha]).map(|_| ())
}

/// Revert a commit
pub fn revert_commit(repo_path: &Path, sha: &str) -> Result<(), String> {
    run_git(repo_path, &["revert", "--no-commit", sha]).map(|_| ())
}

/// Create a tag
pub fn create_tag(repo_path: &Path, tag: &str, sha: &str, message: &str) -> Result<(), String> {
    let mut args = vec!["tag", "-a", tag, "-m", message];
    if sha != "HEAD" {
        args.push(sha);
    }
    run_git(repo_path, &args).map(|_| ())
}

/// Read file blame
pub fn read_file_blame(repo_path: &Path, file_path: &str) -> Result<Vec<BlameLine>, String> {
    let out = run_git(repo_path, &["blame", "-L", "1,0", "--", file_path])?;
    let mut lines = Vec::new();
    for line in out.lines() {
        // Format: <sha> <author> <date> <line>
        let parts: Vec<&str> = line.splitn(4, ' ').collect();
        if parts.len() >= 4 {
            let sha = parts[0].trim_start_matches('^').to_string();
            let author = parts[1].trim_matches(|c: char| c == '(' || c == ')').to_string();
            let date = parts[2].trim_matches(|c: char| c == '(' || c == ')').to_string();
            let content = parts[3].to_string();
            lines.push(BlameLine {
                sha,
                author,
                date,
                content,
            });
        }
    }
    Ok(lines)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlameLine {
    pub sha: String,
    pub author: String,
    pub date: String,
    pub content: String,
}

/// Read file history (commits that touched the file)
pub fn read_file_history(repo_path: &Path, file_path: &str) -> Result<Vec<CommitNode>, String> {
    let out = run_git(repo_path, &["log", "--follow", "--format=%H\x1f%h\x1f%P\x1f%D\x1f%an\x1f%ar\x1f%s", "--", file_path])?;
    let mut nodes = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() < 7 {
            continue;
        }
        let sha = cols[0].to_string();
        let short_sha = cols[1].to_string();
        let parents: Vec<String> = cols[2].split_whitespace().map(|s| s.to_string()).collect();
        let refs: Vec<String> = cols[3]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let author = cols[4].to_string();
        let relative_time = cols[5].to_string();
        let message = cols[6].to_string();

        let lane = 0;
        let pr_number = extract_pr_number(&message);
        nodes.push(CommitNode {
            sha,
            short_sha,
            message,
            author,
            relative_time,
            parents,
            refs,
            lane,
            pr_number,
            ci_passed: Some(true),
        });
    }
    Ok(nodes)
}

/// Compare two refs (commits, branches, tags)
pub fn compare_refs(
    repo_path: &Path,
    base_ref: &str,
    head_ref: &str,
) -> Result<CompareRefsResult, String> {
    let commits_out = run_git(repo_path, &["log", "--oneline", &format!("{base_ref}..{head_ref}")])?;
    let commits: Vec<String> = commits_out.lines().map(|l| l.to_string()).collect();

    let diff_out = run_git(repo_path, &["diff", "--name-only", &format!("{base_ref}..{head_ref}")])?;
    let files: Vec<String> = diff_out.lines().map(|l| l.to_string()).collect();

    let diff_stat = run_git(repo_path, &["diff", "--stat", &format!("{base_ref}..{head_ref}")])?;

    Ok(CompareRefsResult {
        base_ref: base_ref.to_string(),
        head_ref: head_ref.to_string(),
        commits,
        files_changed: files,
        diff_stat,
    })
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompareRefsResult {
    pub base_ref: String,
    pub head_ref: String,
    pub commits: Vec<String>,
    pub files_changed: Vec<String>,
    pub diff_stat: String,
}

/// Read rebase candidates (commits on current branch not in onto_ref)
pub fn read_rebase_candidates(repo_path: &Path, onto_ref: &str) -> Result<Vec<RebaseEntry>, String> {
    let current_branch = run_git(repo_path, &["branch", "--show-current"])?;
    let out = run_git(repo_path, &["log", "--format=%H\x1f%h\x1f%s", &format!("{onto_ref}..{current_branch}")])?;
    let mut entries = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\x1f').collect();
        if cols.len() >= 3 {
            entries.push(RebaseEntry {
                sha: cols[0].to_string(),
                short_sha: cols[1].to_string(),
                message: cols[2].to_string(),
                action: RebaseAction::Pick,
            });
        }
    }
    entries.reverse(); // Oldest first for rebase
    Ok(entries)
}

/// Execute interactive rebase
pub fn execute_interactive_rebase(
    repo_path: &Path,
    onto_ref: &str,
    entries: &[RebaseEntry],
) -> Result<(), String> {
    let todo_content: String = entries
        .iter()
        .map(|e| format!("{} {} {}", e.action.to_string().to_lowercase(), e.short_sha, e.message))
        .collect::<Vec<_>>()
        .join("\n");

    let git_dir = run_git(repo_path, &["rev-parse", "--git-dir"])?;
    let git_dir = git_dir.trim();
    let todo_path = Path::new(git_dir).join("rebase-merge").join("git-rebase-todo");

    fs::write(&todo_path, todo_content).map_err(|e| e.to_string())?;

    run_git(repo_path, &["rebase", "--interactive", onto_ref]).map(|_| ())
}

/// Restack a chain of branches
pub fn restack_branch_chain(repo_path: &Path, stack_branches: &[String]) -> Result<(), String> {
    for i in 1..stack_branches.len() {
        let base = &stack_branches[i - 1];
        let branch = &stack_branches[i];
        run_git(repo_path, &["checkout", branch])?;
        run_git(repo_path, &["rebase", base])?;
    }
    Ok(())
}

/// Remove a worktree
pub fn remove_worktree(repo_path: &Path, wt_path: &str) -> Result<(), String> {
    run_git(repo_path, &["worktree", "remove", wt_path, "--force"]).map(|_| ())
}

/// List submodules
pub fn list_submodules(repo_path: &Path) -> Result<Vec<SubmoduleInfo>, String> {
    let out = run_git(repo_path, &["submodule", "status"])?;
    let mut submodules = Vec::new();
    for line in out.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let sha = parts[0].trim_start_matches(|c: char| c == '+' || c == '-' || c == 'U');
            let path = parts[1].to_string();
            let url = run_git(repo_path, &["config", "--file", ".gitmodules", "--get", &format!("submodule.{path}.url")])
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            submodules.push(SubmoduleInfo {
                path,
                sha: sha.to_string(),
                url,
                initialized: !parts[0].starts_with('-'),
            });
        }
    }
    Ok(submodules)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmoduleInfo {
    pub path: String,
    pub sha: String,
    pub url: Option<String>,
    pub initialized: bool,
}

/// Update submodules
pub fn update_submodules(repo_path: &Path) -> Result<(), String> {
    run_git(repo_path, &["submodule", "update", "--init", "--recursive"]).map(|_| ())
}

/// List LFS files
pub fn list_lfs_files(repo_path: &Path) -> Result<Vec<LfsFileInfo>, String> {
    let out = run_git(repo_path, &["lfs", "ls-files"])?;
    let mut files = Vec::new();
    for line in out.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            files.push(LfsFileInfo {
                sha: parts[0].to_string(),
                path: parts[1].to_string(),
            });
        }
    }
    Ok(files)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LfsFileInfo {
    pub sha: String,
    pub path: String,
}

/// Initialize Git Flow
pub fn git_flow_init(repo_path: &Path) -> Result<(), String> {
    run_git(repo_path, &["flow", "init", "-d"]).map(|_| ())
}

/// Open path in terminal
pub fn open_in_terminal(path: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", "cmd", "/K", "cd", "/d", path])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-a", "Terminal", path])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "linux")]
    {
        // Try common terminals
        for term in ["gnome-terminal", "konsole", "xterm", "alacritty", "kitty"] {
            if Command::new(term).args(["--working-directory", path]).spawn().is_ok() {
                return Ok(());
            }
        }
        Err("No terminal found".into())
    }
}

/// Open path in file manager
pub fn open_in_file_manager(path: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Open path in editor
pub fn open_in_editor(path: &str, editor_cmd: &str) -> Result<(), String> {
    let mut cmd = Command::new(editor_cmd);
    cmd.arg(path);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_github_urls() {
        assert_eq!(
            normalize_github_slug("https://github.com/zaman/WFS-gitrutero.git").as_deref(),
            Some("zaman/WFS-gitrutero")
        );
        assert_eq!(
            normalize_github_slug("git@github.com:acme/backend.git").as_deref(),
            Some("acme/backend")
        );
    }

    #[test]
    fn parses_conflict_blocks() {
        let sample = "fn a() {\n<<<<<<< HEAD\nlet x = 1;\n=======\nlet x = 2;\n>>>>>>> main\n}\n";
        let blocks = parse_conflict_markers(sample);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].ours_lines, vec!["let x = 1;"]);
        assert_eq!(blocks[0].theirs_lines, vec!["let x = 2;"]);
    }

    #[test]
    fn test_draft_commit_message_from_diff() {
        use gitrutero_core::ChangedFile;
        use gitrutero_diff::parse_unified_diff;

        let files = vec![
            ChangedFile {
                path: "src/main.rs".to_string(),
                status_code: "M".to_string(),
                staged: true,
                additions: 5,
                deletions: 2,
                virtual_lane: "feat/default".to_string(),
            }
        ];

        let diff = parse_unified_diff(
            r#"diff --git a/src/main.rs b/src/main.rs
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,6 @@
 fn main() {
+    fn new_feature() {}
+    struct Config {}
     println!("Hello");
 }
"#,
            "src/main.rs",
        );

        let msg = draft_commit_message_from_diff(&files, &[diff]);
        assert!(msg.starts_with("feat("));
    }

    #[test]
    fn test_reverse_patch() {
        let patch = "--- a/test.rs\n+++ b/test.rs\n@@ -1,3 +1,3 @@\n fn main() {\n-    let x = 1;\n+    let x = 2;\n }\n";
        let reversed = reverse_patch(patch);
        assert!(reversed.contains("+    let x = 1;"));
        assert!(reversed.contains("-    let x = 2;"));
    }

    #[test]
    fn test_stash_info_serialization() {
        let info = StashInfo {
            index: 0,
            ref_name: "stash@{0}".to_string(),
            message: "WIP on main".to_string(),
            author: "Test User".to_string(),
            relative_time: "2 hours ago".to_string(),
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("stash@{0}"));
    }

    #[test]
    fn test_rebase_action_display() {
        assert_eq!(RebaseAction::Pick.to_string(), "pick");
        assert_eq!(RebaseAction::Squash.to_string(), "squash");
        assert_eq!(RebaseAction::Fixup.to_string(), "fixup");
        assert_eq!(RebaseAction::Drop.to_string(), "drop");
    }
}
