# 04 — Detailed Profile Analytics & Persistent (>14-Day) Telemetry

> [← README](../README.md) · [Architecture](../ARCHITECTURE.md) · [Configuration](../CONFIGURATION.md) · [Contributing](../CONTRIBUTING.md)

GitHub purges repository Traffic (`views` and `clones`) after **14 rolling days**, and splits user productivity across dozens of web pages. GitRutero's **Profile Analytics** (featured on **Home / Daily Pulse** plus a dedicated **`Profile Analytics`** drilldown tab in `Flow`/`Pro`) gives developers a complete, permanent, interactive command center of their engineering output and repository impact.

---

## 1. Two-Tier Analytics Architecture

### Tier 1 — Account / Profile Portfolio Analytics (All Repos Combined)
Displayed on **Home / Daily Pulse** and **Profile Overview**:
1. **Profile Header & Sync Summary:**
   - Verified `@username`, display name, bio/company, followers/following count, public + private repo count, active streak (`18-day commit streak`), and last synced timestamp.
   - Multi-account switcher: view analytics for `All Accounts`, `@personal`, or `@work`.
2. **Today's & Selected-Day Work Summary:**
   - **Commits Authored:** Count across *all* local + remote repos, broken down by repository (`zaman/WFS-gitrutero: 5`, `acme/api: 3`).
   - **Code Churn:** `+additions / -deletions` lines and files touched today.
   - **PR & Review Velocity:** PRs opened, PRs merged, inline reviews submitted, comments written today / this week.
   - **CI Health Today:** Workflow runs triggered by you (`Passed / Failed / Running`).
   - **1-Click Export:** `[📋 Copy Daily Standup]` and `[📝 Export Weekly Brag Doc]` in Markdown.
3. **Permanent Traffic & Clones Archive (`7D | 14D | 30D | 90D | 1Y | All-Time`):**
   - **Rolling Odometer KPIs + Delta Badges:**
     - `Total Views` + `Unique Visitors` + `% change vs previous period`
     - `Total Clones` + `Unique Cloners` + `% change vs previous period`
     - `Stars Δ` + `Forks Δ` + `Release Binary Downloads`
   - **Interactive Dual-Series Area Chart (`TrafficChartProgram`):**
     - Smooth animated curve draw with **14-day GitHub cutoff vertical dashed line** separating live GitHub data from **locally archived (>14-day) history**.
     - Hover crosshair showing exact `Date | Views | Unique Visitors | Clones | Unique Cloners`.
     - **Spike / Anomaly Markers:** Automatically flags days where views or clones exceed `2.5×` the 14-day rolling median (e.g., `"🔥 Dec 5: 3.4× clone spike"`).
4. **52-Week / 16-Week Clickable Activity Heatmap (`HeatmapProgram`):**
   - Shows commits + PRs per day across all local & cloud repos.
   - Clicking any day updates the **Work Summary** card to show that exact day's commits, repos, and traffic!
5. **Coding Rhythm & Language Breakdown (`Pro` Analytics Tab):**
   - **Time-of-Day / Day-of-Week Bar Chart:** Derived from local `git log --format=%at` timestamps across all local repos (e.g., peak hours `10:00–12:00` and `21:00–23:00`).
   - **Language Distribution Bar:** Aggregated bytes/files across GitHub repos (`GET /repos/{owner}/{repo}/languages`) rendered as a sleek stacked color bar (`Rust 64%`, `TypeScript 22%`, `SQL 8%`, `Other 6%`).

---

## 2. Tier 2 — Per-Repository Deep Analytics Drilldown

Clicking any repo in **Top Repositories** or opening **Analytics** for the active repo shows:
1. **Views vs. Clones Timeline (Repo-Scoped)** with full historical retention (`>14 days`).
2. **Top Referrers Table (`GET /traffic/popular/referrers`):**
   - Tracks referral domains (`github.com`, `news.ycombinator.com`, `reddit.com`, `google.com`, `x.com`) with historical snapshots persisted per sync cycle!
3. **Most Popular Paths (`GET /traffic/popular/paths`):**
   - Shows which README, docs, or source files visitors view most (`count` & `uniques`).
4. **Release Asset Downloads (`GET /repos/{owner}/{repo}/releases`):**
   - Aggregates `assets[].download_count` per release tag (`v0.1.0`, `v0.2.0`) and per OS binary (`.msi`, `.dmg`, `.AppImage`).
5. **Contributor & Bus-Factor Breakdown (`git shortlog -sn` + GitHub stats):**
   - Top committers, commit share `%`, and recent activity sparklines.

---

## 3. Data Persistence & Retention Rules (`gitrutero-core::store`)

1. **Upsert Key:** `(repo_full_name, utc_date_YYYY_MM_DD)` in `StoreData.analytics: BTreeMap<String, RepoAnalyticsArchive>`.
2. **Never Prune Old Days:** Because GitHub only returns the trailing 14 days, `upsert_traffic` MUST merge incoming days using `.max(...)` on `views`, `unique_visitors`, `clones`, and `unique_cloners` while preserving all older dates forever.
3. **Referrer & Path History Accumulation:** Store historical referrer/path snapshots (`referrers_history: BTreeMap<String, Vec<ReferrerStat>>` keyed by week/month) in addition to latest top-10 so trend shifts over months are never lost.
4. **Portable Backup & Export:**
   - **CSV Export:** `date,repo,views,unique_visitors,clones,unique_cloners,stars,release_downloads`
   - **JSON Archive Export / Import:** Full `RepoAnalyticsArchive` bundle for migrating between machines.
   - **Optional Private Gist / Dot-Repo Sync (`Pro`):** Compress `analytics` snapshot (`zstd`/gzip + base64 or JSON) to a user-owned private GitHub Gist so analytics history syncs seamlessly across Windows, macOS, and Linux!
5. **Permission-Safe Fallback:** GitHub restricts `/traffic/*` endpoints to repos with `push` or `admin` access. For read-only/starred repos, gracefully collect and display `stars`, `forks`, `open_issues`, `releases`, `languages`, and `commit_activity` without showing errors.
