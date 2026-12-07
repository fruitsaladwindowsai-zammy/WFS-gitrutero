use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub content: String,
    pub changed_range: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    pub header: String,
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDiff {
    pub path: String,
    pub file_header: Vec<String>,
    pub hunks: Vec<DiffHunk>,
}

pub fn parse_unified_diff(raw: &str, fallback_path: &str) -> FileDiff {
    let mut file_header = Vec::new();
    let mut hunks = Vec::new();
    let mut current: Option<DiffHunk> = None;
    let mut old_cursor = 0usize;
    let mut new_cursor = 0usize;
    let mut path = fallback_path.to_string();

    for line in raw.lines() {
        if line.starts_with("diff --git")
            || line.starts_with("index ")
            || line.starts_with("--- ")
            || line.starts_with("+++ ")
        {
            if let Some(rest) = line.strip_prefix("+++ b/") {
                path = rest.to_string();
            }
            if current.is_none() {
                file_header.push(line.to_string());
            }
            continue;
        }

        if line.starts_with("@@ ") {
            if let Some(h) = current.take() {
                hunks.push(h);
            }
            let (os, oc, ns, nc) = parse_hunk_header(line);
            old_cursor = os;
            new_cursor = ns;
            current = Some(DiffHunk {
                header: line.to_string(),
                old_start: os,
                old_count: oc,
                new_start: ns,
                new_count: nc,
                lines: Vec::new(),
            });
            continue;
        }

        if let Some(hunk) = current.as_mut() {
            if let Some(rest) = line.strip_prefix('+') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(new_cursor),
                    content: rest.to_string(),
                    changed_range: None,
                });
                new_cursor += 1;
            } else if let Some(rest) = line.strip_prefix('-') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(old_cursor),
                    new_line: None,
                    content: rest.to_string(),
                    changed_range: None,
                });
                old_cursor += 1;
            } else if let Some(rest) = line.strip_prefix(' ') {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(old_cursor),
                    new_line: Some(new_cursor),
                    content: rest.to_string(),
                    changed_range: None,
                });
                old_cursor += 1;
                new_cursor += 1;
            } else if line != "\\ No newline at end of file" {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(old_cursor),
                    new_line: Some(new_cursor),
                    content: line.to_string(),
                    changed_range: None,
                });
                old_cursor += 1;
                new_cursor += 1;
            }
        }
    }

    if let Some(h) = current.take() {
        hunks.push(h);
    }

    for hunk in &mut hunks {
        annotate_word_spans(&mut hunk.lines);
    }

    FileDiff {
        path,
        file_header,
        hunks,
    }
}

fn parse_hunk_header(header: &str) -> (usize, usize, usize, usize) {
    // Format: @@ -42,6 +42,9 @@ ...
    let parts: Vec<&str> = header.split_whitespace().collect();
    let parse_pair = |token: Option<&&str>, prefix: char| -> (usize, usize) {
        let Some(t) = token else { return (1, 0) };
        let trimmed = t.trim_start_matches(prefix);
        let mut split = trimmed.split(',');
        let start = split.next().and_then(|s| s.parse().ok()).unwrap_or(1);
        let count = split.next().and_then(|s| s.parse().ok()).unwrap_or(1);
        (start, count)
    };
    let (os, oc) = parse_pair(parts.get(1), '-');
    let (ns, nc) = parse_pair(parts.get(2), '+');
    (os, oc, ns, nc)
}

fn annotate_word_spans(lines: &mut [DiffLine]) {
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i].kind == DiffLineKind::Removed && lines[i + 1].kind == DiffLineKind::Added {
            let (s1, e1, s2, e2) = word_diff_bounds(&lines[i].content, &lines[i + 1].content);
            if e1 > s1 {
                lines[i].changed_range = Some((s1, e1));
            }
            if e2 > s2 {
                lines[i + 1].changed_range = Some((s2, e2));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
}

pub fn word_diff_bounds(old: &str, new: &str) -> (usize, usize, usize, usize) {
    let ob = old.as_bytes();
    let nb = new.as_bytes();
    let mut prefix = 0;
    while prefix < ob.len() && prefix < nb.len() && ob[prefix] == nb[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix + prefix < ob.len()
        && suffix + prefix < nb.len()
        && ob[ob.len() - 1 - suffix] == nb[nb.len() - 1 - suffix]
    {
        suffix += 1;
    }
    (
        prefix,
        ob.len().saturating_sub(suffix),
        prefix,
        nb.len().saturating_sub(suffix),
    )
}

/// Builds a standalone valid patch for a single hunk so `git apply --cached` can stage it.
pub fn build_single_hunk_patch(file_diff: &FileDiff, hunk_index: usize) -> Option<String> {
    let hunk = file_diff.hunks.get(hunk_index)?;
    let mut out = String::new();
    if file_diff.file_header.is_empty() {
        out.push_str(&format!("--- a/{}\n+++ b/{}\n", file_diff.path, file_diff.path));
    } else {
        for h in &file_diff.file_header {
            out.push_str(h);
            out.push('\n');
        }
    }
    out.push_str(&hunk.header);
    out.push('\n');
    for line in &hunk.lines {
        let prefix = match line.kind {
            DiffLineKind::Context => ' ',
            DiffLineKind::Added => '+',
            DiffLineKind::Removed => '-',
        };
        out.push(prefix);
        out.push_str(&line.content);
        out.push('\n');
    }
    Some(out)
}

/// Builds a valid patch that stages ONLY a single added/removed line inside a hunk
/// (Tower / Sublime Merge single-line staging).
pub fn build_single_line_patch(
    file_diff: &FileDiff,
    hunk_index: usize,
    line_index: usize,
) -> Option<String> {
    let hunk = file_diff.hunks.get(hunk_index)?;
    let target = hunk.lines.get(line_index)?;
    if target.kind == DiffLineKind::Context {
        return None;
    }

    let mut patch_lines = Vec::new();
    let mut old_count = 0usize;
    let mut new_count = 0usize;

    for (idx, line) in hunk.lines.iter().enumerate() {
        if idx == line_index {
            match line.kind {
                DiffLineKind::Added => {
                    patch_lines.push(format!("+{}", line.content));
                    new_count += 1;
                }
                DiffLineKind::Removed => {
                    patch_lines.push(format!("-{}", line.content));
                    old_count += 1;
                }
                DiffLineKind::Context => {}
            }
        } else {
            match line.kind {
                DiffLineKind::Context | DiffLineKind::Removed => {
                    patch_lines.push(format!(" {}", line.content));
                    old_count += 1;
                    new_count += 1;
                }
                DiffLineKind::Added => {
                    // Unselected added line does not exist in HEAD yet.
                }
            }
        }
    }

    let mut out = String::new();
    if file_diff.file_header.is_empty() {
        out.push_str(&format!("--- a/{}\n+++ b/{}\n", file_diff.path, file_diff.path));
    } else {
        for h in &file_diff.file_header {
            out.push_str(h);
            out.push('\n');
        }
    }
    out.push_str(&format!(
        "@@ -{},{} +{},{} @@\n",
        hunk.old_start, old_count, hunk.new_start, new_count
    ));
    for l in patch_lines {
        out.push_str(&l);
        out.push('\n');
    }
    Some(out)
}

#[derive(Debug, Clone)]
pub struct SideBySideRow {
    pub left: Option<(usize, String, bool)>,  // (line_no, content, is_removed)
    pub right: Option<(usize, String, bool)>, // (line_no, content, is_added)
}

/// Aligns hunk lines into paired Left (Old) / Right (New) rows for Side-by-Side diff view.
pub fn side_by_side_rows(hunk: &DiffHunk) -> Vec<SideBySideRow> {
    let mut rows = Vec::new();
    let mut removed_buf: Vec<(usize, String)> = Vec::new();
    let mut added_buf: Vec<(usize, String)> = Vec::new();

    let flush_buffers = |rem: &mut Vec<(usize, String)>,
                         add: &mut Vec<(usize, String)>,
                         out: &mut Vec<SideBySideRow>| {
        let len = rem.len().max(add.len());
        for i in 0..len {
            out.push(SideBySideRow {
                left: rem.get(i).map(|(n, s)| (*n, s.clone(), true)),
                right: add.get(i).map(|(n, s)| (*n, s.clone(), true)),
            });
        }
        rem.clear();
        add.clear();
    };

    for line in &hunk.lines {
        match line.kind {
            DiffLineKind::Removed => {
                removed_buf.push((line.old_line.unwrap_or(0), line.content.clone()));
            }
            DiffLineKind::Added => {
                added_buf.push((line.new_line.unwrap_or(0), line.content.clone()));
            }
            DiffLineKind::Context => {
                flush_buffers(&mut removed_buf, &mut added_buf, &mut rows);
                rows.push(SideBySideRow {
                    left: Some((line.old_line.unwrap_or(0), line.content.clone(), false)),
                    right: Some((line.new_line.unwrap_or(0), line.content.clone(), false)),
                });
            }
        }
    }
    flush_buffers(&mut removed_buf, &mut added_buf, &mut rows);
    rows
}

/// Pre-commit guardrail scanning added diff lines for accidental secrets or private keys.
pub fn scan_diff_for_secrets(diff: &FileDiff) -> Vec<String> {
    let patterns = [
        ("GitHub Token", "ghp_"),
        ("GitHub OAuth Token", "gho_"),
        ("AWS Access Key", "AKIA"),
        ("Private Key", "-----BEGIN PRIVATE KEY-----"),
        ("RSA Private Key", "-----BEGIN RSA PRIVATE KEY-----"),
        ("OpenSSH Private Key", "-----BEGIN OPENSSH PRIVATE KEY-----"),
    ];
    let mut warnings = Vec::new();
    for h in &diff.hunks {
        for l in &h.lines {
            if l.kind == DiffLineKind::Added {
                for (label, pat) in patterns {
                    if l.content.contains(pat) {
                        warnings.push(format!(
                            "Potential {label} detected in {} line {}",
                            diff.path,
                            l.new_line.unwrap_or(0)
                        ));
                    }
                }
            }
        }
    }
    warnings
}

/// Splits a hunk containing separated change clusters into smaller logical sub-hunks.
pub fn split_hunk(hunk: &DiffHunk) -> Vec<DiffHunk> {
    let mut clusters: Vec<Vec<DiffLine>> = Vec::new();
    let mut current: Vec<DiffLine> = Vec::new();
    let mut context_run = 0usize;

    for line in &hunk.lines {
        if line.kind == DiffLineKind::Context {
            context_run += 1;
            if context_run >= 2 && current.iter().any(|l| l.kind != DiffLineKind::Context) {
                current.push(line.clone());
                clusters.push(std::mem::take(&mut current));
                context_run = 0;
                continue;
            }
        } else {
            context_run = 0;
        }
        current.push(line.clone());
    }
    if !current.is_empty() {
        clusters.push(current);
    }

    if clusters.len() <= 1 {
        return vec![hunk.clone()];
    }

    clusters
        .into_iter()
        .map(|lines| {
            let old_start = lines.iter().find_map(|l| l.old_line).unwrap_or(hunk.old_start);
            let new_start = lines.iter().find_map(|l| l.new_line).unwrap_or(hunk.new_start);
            let old_count = lines
                .iter()
                .filter(|l| l.kind != DiffLineKind::Added)
                .count();
            let new_count = lines
                .iter()
                .filter(|l| l.kind != DiffLineKind::Removed)
                .count();
            DiffHunk {
                header: format!("@@ -{},{} +{},{} @@", old_start, old_count, new_start, new_count),
                old_start,
                old_count,
                new_start,
                new_count,
                lines,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hunk_and_builds_patch() {
        let raw = "\
diff --git a/src/lib.rs b/src/lib.rs
index 1111111..2222222 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -10,3 +10,4 @@ fn demo() {
 let a = 1;
-let b = 2;
+let b = 42;
+let c = 3;
";
        let diff = parse_unified_diff(raw, "src/lib.rs");
        assert_eq!(diff.hunks.len(), 1);
        assert_eq!(diff.hunks[0].lines.len(), 4);
        let patch = build_single_hunk_patch(&diff, 0).unwrap();
        assert!(patch.contains("+++ b/src/lib.rs"));
        assert!(patch.contains("+let b = 42;"));
    }

    #[test]
    fn splits_separated_changes_into_two_hunks() {
        let raw = "\
@@ -1,7 +1,7 @@
 line1
-old_a
+new_a
 ctx1
 ctx2
-old_b
+new_b
";
        let diff = parse_unified_diff(raw, "a.rs");
        let split = split_hunk(&diff.hunks[0]);
        assert_eq!(split.len(), 2);
    }
}
