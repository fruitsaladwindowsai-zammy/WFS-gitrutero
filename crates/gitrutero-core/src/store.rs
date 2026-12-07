use crate::models::{
    AccountProfile, CloudRepoSummary, ComplexityMode, PopularPathStat, ReferrerStat,
    RepoAnalyticsArchive, SyncPolicy, TrafficDay, UndoRecord,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreData {
    pub accounts: Vec<AccountProfile>,
    pub workspace_roots: Vec<String>,
    pub repo_policies: BTreeMap<String, SyncPolicy>,
    pub etags: BTreeMap<String, String>,
    #[serde(default)]
    pub cached_cloud_repos: BTreeMap<String, Vec<CloudRepoSummary>>,
    pub analytics: BTreeMap<String, RepoAnalyticsArchive>,
    pub undo_history: Vec<UndoRecord>,
    pub complexity_mode: ComplexityMode,
    pub auto_sync_enabled: bool,
    pub credential_helper_installed: bool,
    #[serde(default)]
    pub onboarding_complete: bool,
}

impl Default for StoreData {
    fn default() -> Self {
        let mut default_roots = Vec::new();
        if let Some(docs) = dirs::document_dir() {
            let proj = docs.join("Projects");
            if proj.exists() {
                default_roots.push(proj.to_string_lossy().to_string());
            } else {
                default_roots.push(docs.to_string_lossy().to_string());
            }
        }
        Self {
            accounts: Vec::new(),
            workspace_roots: default_roots,
            repo_policies: BTreeMap::new(),
            etags: BTreeMap::new(),
            cached_cloud_repos: BTreeMap::new(),
            analytics: BTreeMap::new(),
            undo_history: Vec::new(),
            complexity_mode: ComplexityMode::Flow,
            auto_sync_enabled: true,
            credential_helper_installed: false,
            onboarding_complete: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PersistentStore {
    path: PathBuf,
    pub data: StoreData,
}

impl PersistentStore {
    pub fn default_path() -> PathBuf {
        let base = dirs::data_local_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("gitrutero").join("store.json")
    }

    pub fn load_default() -> Self {
        Self::load_from(Self::default_path())
    }

    pub fn load_from(path: PathBuf) -> Self {
        let data = if path.exists() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<StoreData>(&s).ok())
                .unwrap_or_default()
        } else {
            StoreData::default()
        };
        Self { path, data }
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let payload = serde_json::to_string_pretty(&self.data)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        fs::write(&tmp, payload)?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Merges newly fetched GitHub traffic days into the permanent archive.
    /// Existing days older than GitHub's 14-day window are NEVER deleted.
    pub fn upsert_traffic(
        &mut self,
        repo_full_name: &str,
        days: Vec<TrafficDay>,
        referrers: Vec<ReferrerStat>,
        popular_paths: Vec<PopularPathStat>,
        stars: u32,
        forks: u32,
        release_downloads: u64,
        updated_at: String,
    ) {
        let entry = self
            .data
            .analytics
            .entry(repo_full_name.to_string())
            .or_insert_with(|| RepoAnalyticsArchive {
                full_name: repo_full_name.to_string(),
                ..Default::default()
            });

        for day in days {
            let slot = entry.daily.entry(day.date.clone()).or_default();
            slot.date = day.date;
            slot.views = slot.views.max(day.views);
            slot.unique_visitors = slot.unique_visitors.max(day.unique_visitors);
            slot.clones = slot.clones.max(day.clones);
            slot.unique_cloners = slot.unique_cloners.max(day.unique_cloners);
        }

        if !referrers.is_empty() {
            entry.referrers = referrers;
        }
        if !popular_paths.is_empty() {
            entry.popular_paths = popular_paths;
        }
        entry.stars = stars;
        entry.forks = forks;
        entry.release_downloads = release_downloads;
        entry.last_updated = updated_at;
    }

    pub fn record_undo(&mut self, record: UndoRecord) {
        self.data.undo_history.insert(0, record);
        if self.data.undo_history.len() > 100 {
            self.data.undo_history.truncate(100);
        }
    }

    pub fn active_account(&self) -> Option<&AccountProfile> {
        self.data
            .accounts
            .iter()
            .find(|a| a.active)
            .or_else(|| self.data.accounts.first())
    }

    pub fn upsert_account(&mut self, mut profile: AccountProfile) {
        if profile.active {
            for acc in &mut self.data.accounts {
                acc.active = false;
            }
        }
        if let Some(existing) = self
            .data
            .accounts
            .iter_mut()
            .find(|a| a.username == profile.username && a.host == profile.host)
        {
            *existing = profile;
        } else {
            if self.data.accounts.is_empty() {
                profile.active = true;
            }
            self.data.accounts.push(profile);
        }
    }

    pub fn total_archived_days(&self) -> usize {
        self.data
            .analytics
            .values()
            .flat_map(|a| a.daily.keys())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_traffic_beyond_14_days() {
        let tmp = std::env::temp_dir().join("gitrutero_test_store.json");
        let _ = fs::remove_file(&tmp);
        let mut store = PersistentStore::load_from(tmp.clone());

        store.upsert_traffic(
            "zaman/WFS-gitrutero",
            vec![
                TrafficDay {
                    date: "2026-10-01".into(),
                    views: 500,
                    unique_visitors: 210,
                    clones: 80,
                    unique_cloners: 40,
                },
                TrafficDay {
                    date: "2026-12-05".into(),
                    views: 900,
                    unique_visitors: 400,
                    clones: 120,
                    unique_cloners: 60,
                },
            ],
            vec![],
            vec![],
            120,
            15,
            30,
            "2026-12-05".into(),
        );

        // Simulate subsequent 14-day GitHub payload that no longer includes 2026-10-01.
        store.upsert_traffic(
            "zaman/WFS-gitrutero",
            vec![TrafficDay {
                date: "2026-12-06".into(),
                views: 1100,
                unique_visitors: 520,
                clones: 150,
                unique_cloners: 75,
            }],
            vec![],
            vec![],
            124,
            16,
            35,
            "2026-12-06".into(),
        );
        store.save().unwrap();

        let reloaded = PersistentStore::load_from(tmp.clone());
        let arc = reloaded.data.analytics.get("zaman/WFS-gitrutero").unwrap();
        assert_eq!(arc.daily.len(), 3);
        assert_eq!(arc.daily["2026-10-01"].views, 500);
        assert_eq!(arc.daily["2026-12-06"].clones, 150);
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn onboarding_complete_defaults_to_false_when_missing_in_json() {
        let tmp = std::env::temp_dir().join("gitrutero_test_onboarding.json");
        let _ = fs::remove_file(&tmp);
        // Minimal JSON WITHOUT the onboarding_complete field
        let json = r#"{"accounts":[],"workspace_roots":[],"repo_policies":{},"etags":{},"analytics":{},"undo_history":[],"complexity_mode":"Flow","auto_sync_enabled":true,"credential_helper_installed":false}"#;
        fs::write(&tmp, json).unwrap();

        let store = PersistentStore::load_from(tmp.clone());
        assert_eq!(store.data.onboarding_complete, false, "onboarding_complete should default to false when missing from JSON");
        let _ = fs::remove_file(&tmp);
    }
}
