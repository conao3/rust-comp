//! Unified diff parser for rust-comp.
//!
//! Parses standard unified diff format (as produced by `git diff`) into
//! a structured representation that can be serialized and sent to the
//! React frontend via Tauri commands.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DiffLineType {
    Context,
    Added,
    Removed,
    NoNewline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    #[serde(rename = "type")]
    pub line_type: DiffLineType,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_line_number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_line_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffHunk {
    pub header: String,
    pub old_start: u32,
    pub old_count: u32,
    pub new_start: u32,
    pub new_count: u32,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Added,
    Deleted,
    Modified,
    Renamed,
    Copied,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffFile {
    pub old_path: String,
    pub new_path: String,
    pub status: FileStatus,
    pub binary: bool,
    pub additions: u32,
    pub deletions: u32,
    pub hunks: Vec<DiffHunk>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// Detect programming language from file extension, or from the name `Dockerfile`.
pub fn detect_language(path: &str) -> Option<String> {
    let path = std::path::Path::new(path);
    if path
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("dockerfile"))
    {
        return Some("dockerfile".to_string());
    }
    let ext = path.extension().and_then(|e| e.to_str())?;
    let lang = match ext.to_lowercase().as_str() {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" => "javascript",
        "py" => "python",
        "rb" => "ruby",
        "go" => "go",
        "java" => "java",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" => "cpp",
        "cs" => "csharp",
        "swift" => "swift",
        "kt" => "kotlin",
        "sh" | "bash" | "zsh" => "bash",
        "json" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "md" => "markdown",
        "html" | "htm" => "html",
        "css" => "css",
        "scss" | "sass" => "scss",
        "xml" => "xml",
        "sql" => "sql",
        "dockerfile" => "dockerfile",
        "nix" => "nix",
        "ex" | "exs" => "elixir",
        "erl" => "erlang",
        "hs" => "haskell",
        "ml" | "mli" => "ocaml",
        "lua" => "lua",
        "php" => "php",
        "r" => "r",
        "dart" => "dart",
        "vue" => "vue",
        "svelte" => "svelte",
        _ => return None,
    };
    Some(lang.to_string())
}

/// Parse a range without allocating or trusting the declared count as a size.
fn parse_range(range: &str) -> Option<(u32, u32)> {
    let (start, count) = range.split_once(',').unwrap_or((range, "1"));
    if !start
        .bytes()
        .chain(count.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let start: u32 = start.parse().ok()?;
    let count: u32 = count.parse().ok()?;
    if count > 0 {
        start.checked_add(count - 1)?;
    }
    Some((start, count))
}

/// Parse `@@ -a,b +c,d @@`, or a combined header with one old range per parent.
/// A combined hunk is described by its first parent and the merge result.
fn parse_hunk_header(header: &str) -> Option<PendingHunk> {
    let parents = header.bytes().take_while(|&b| b == b'@').count();
    let (marker, rest) = header.split_at(parents);
    let parents = parents.checked_sub(1).filter(|&n| n > 0)?;
    let (ranges, tail) = rest.strip_prefix(' ')?.split_once(&format!(" {marker}"))?;
    if !tail.is_empty() && !tail.starts_with(' ') && !tail.starts_with('\t') {
        return None;
    }
    let (old, new) = ranges.rsplit_once(' ')?;
    let old = old
        .split(' ')
        .map(|range| parse_range(range.strip_prefix('-')?))
        .collect::<Option<Vec<_>>>()?;
    if old.len() != parents {
        return None;
    }
    let (old_start, old_count) = old[0];
    let (new_start, new_count) = parse_range(new.strip_prefix('+')?)?;
    Some(PendingHunk {
        data: DiffHunk {
            header: header.to_string(),
            old_start,
            old_count,
            new_start,
            new_count,
            lines: Vec::new(),
        },
        old_remaining: old.into_iter().map(|(_, count)| count).collect(),
        new_remaining: new_count,
    })
}

/// Git uses C-style quotes, including octal escapes for non-ASCII UTF-8 bytes.
fn decode_path(path: &str) -> String {
    let Some(inner) = path.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
        return path.to_string();
    };
    let mut bytes = inner.bytes();
    let mut decoded = Vec::with_capacity(inner.len());
    while let Some(byte) = bytes.next() {
        if byte != b'\\' {
            decoded.push(byte);
            continue;
        }
        let Some(escaped) = bytes.next() else {
            return path.to_string();
        };
        let byte = match escaped {
            b'\\' | b'"' => escaped,
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            first @ b'0'..=b'3' => {
                let (Some(second @ b'0'..=b'7'), Some(third @ b'0'..=b'7')) =
                    (bytes.next(), bytes.next())
                else {
                    return path.to_string();
                };
                (first - b'0') * 64 + (second - b'0') * 8 + (third - b'0')
            }
            _ => return path.to_string(),
        };
        decoded.push(byte);
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn patch_path(path: &str, prefix: &str) -> String {
    let decoded = decode_path(path.split_once('\t').map_or(path, |(name, _)| name));
    if decoded == "/dev/null" {
        String::new()
    } else {
        decoded.strip_prefix(prefix).unwrap_or(&decoded).to_string()
    }
}

fn git_header_paths(header: &str) -> (&str, &str) {
    if header.starts_with('"') {
        let mut escaped = false;
        for (i, byte) in header.bytes().enumerate().skip(1) {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                return (&header[..=i], header[i + 1..].trim_start());
            }
        }
    }
    // Unquoted paths can contain spaces (including another " b/" inside a name).
    // Prefer identical paths; rename/copy metadata supplies any differing names.
    let mut candidates = header.match_indices(" b/");
    if let Some(first) = candidates.next() {
        let split = std::iter::once(first)
            .chain(candidates)
            .map(|(i, _)| i)
            .find(|&i| header[..i].strip_prefix("a/") == Some(&header[i + 3..]))
            .unwrap_or(first.0);
        (&header[..split], &header[split + 1..])
    } else {
        header.split_once(" \"").map_or_else(
            || header.split_once(' ').unwrap_or((header, header)),
            |(old, new)| (old, &header[header.len() - new.len() - 1..]),
        )
    }
}

/// Split the two names in `Binary files OLD and NEW differ`.
fn binary_notice_paths<'a>(line: &'a str) -> Option<(&'a str, &'a str)> {
    let names = line
        .strip_prefix("Binary files ")?
        .strip_suffix(" differ")?;
    // Names can contain " and ". Prefer the same path below two different roots.
    let mut splits = names
        .match_indices(" and ")
        .map(|(i, separator)| (&names[..i], &names[i + separator.len()..]));
    let first = splits.clone().next()?;
    let same = splits.find(|(old, new)| {
        let below_root = |path: &'a str| path.split_once('/').map(|(_, rest)| rest);
        below_root(old).is_some_and(|old| below_root(new) == Some(old))
    });
    Some(same.unwrap_or(first))
}

fn make_file(old_path: String, new_path: String) -> DiffFile {
    DiffFile {
        old_path,
        new_path,
        status: FileStatus::Modified,
        binary: false,
        additions: 0,
        deletions: 0,
        hunks: Vec::new(),
        language: None,
    }
}

struct PendingHunk {
    data: DiffHunk,
    /// Lines left in each parent. An ordinary diff has one parent.
    old_remaining: Vec<u32>,
    new_remaining: u32,
}

impl PendingHunk {
    fn accept(&mut self, line: &str, file: &mut DiffFile) -> bool {
        // GNU diff translates the text after the backslash.
        if let Some(notice) = line.strip_prefix("\\ ") {
            if self.data.lines.is_empty() {
                return false;
            }
            self.push(DiffLineType::NoNewline, notice, None, None);
            return true;
        }
        // Each parent has one marker column. Some tools trim blank context lines.
        let parents = self.old_remaining.len();
        let (markers, content) = if line.is_empty() {
            (None, line)
        } else {
            match line.split_at_checked(parents) {
                Some((markers, content)) => (Some(markers.as_bytes()), content),
                None => return false,
            }
        };
        let has = |marker| markers.is_some_and(|m| m.contains(&marker));
        if markers.is_some_and(|m| m.iter().any(|b| !b" +-".contains(b))) || has(b'+') && has(b'-')
        {
            return false;
        }
        let (line_type, old_marker) = if has(b'-') {
            (DiffLineType::Removed, b'-')
        } else if has(b'+') {
            (DiffLineType::Added, b' ')
        } else {
            (DiffLineType::Context, b' ')
        };
        let in_old = |parent: usize| markers.map_or(b' ', |m| m[parent]) == old_marker;
        let in_new = line_type != DiffLineType::Removed;
        if in_new && self.new_remaining == 0
            || (0..parents).any(|parent| in_old(parent) && self.old_remaining[parent] == 0)
        {
            return false;
        }

        let old_line_number =
            in_old(0).then(|| self.data.old_start + (self.data.old_count - self.old_remaining[0]));
        let new_line_number =
            in_new.then(|| self.data.new_start + (self.data.new_count - self.new_remaining));
        for parent in (0..parents).filter(|&parent| in_old(parent)) {
            self.old_remaining[parent] -= 1;
        }
        self.new_remaining -= u32::from(in_new);
        match line_type {
            DiffLineType::Added => file.additions = file.additions.saturating_add(1),
            DiffLineType::Removed => file.deletions = file.deletions.saturating_add(1),
            _ => {}
        }
        self.push(line_type, content, old_line_number, new_line_number);
        true
    }

    fn push(&mut self, line_type: DiffLineType, content: &str, old: Option<u32>, new: Option<u32>) {
        self.data.lines.push(DiffLine {
            line_type,
            content: content.to_string(),
            old_line_number: old,
            new_line_number: new,
        });
    }
}

fn finish_file(files: &mut Vec<DiffFile>, file: &mut Option<DiffFile>) {
    if let Some(mut file) = file.take() {
        let path = if file.new_path.is_empty() {
            &file.old_path
        } else {
            &file.new_path
        };
        file.language = detect_language(path);
        files.push(file);
    }
}

/// Parse Git, combined, and ordinary unified patches. Unsupported records are skipped.
pub fn parse_diff(diff_text: &str) -> Vec<DiffFile> {
    let mut files = Vec::new();
    let mut file: Option<DiffFile> = None;
    let mut hunk: Option<PendingHunk> = None;
    let mut has_file_headers = false;
    let mut lines = diff_text.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(current) = file.as_mut() {
            if let Some(mut active) = hunk.take() {
                if active.accept(line, current) {
                    hunk = Some(active);
                    continue;
                }
                current.hunks.push(active.data);
            }
        }

        if let Some(header) = line.strip_prefix("diff --git ") {
            finish_file(&mut files, &mut file);
            let (old, new) = git_header_paths(header);
            file = Some(make_file(patch_path(old, "a/"), patch_path(new, "b/")));
            has_file_headers = false;
        } else if let Some(path) = line
            .strip_prefix("diff --cc ")
            .or_else(|| line.strip_prefix("diff --combined "))
        {
            finish_file(&mut files, &mut file);
            let path = decode_path(path);
            file = Some(make_file(path.clone(), path));
            has_file_headers = false;
        } else if let (Some(old), Some(new)) = (
            line.strip_prefix("--- "),
            lines.peek().and_then(|line| line.strip_prefix("+++ ")),
        ) {
            let old = patch_path(old, "a/");
            let new = patch_path(new, "b/");
            lines.next();
            if has_file_headers {
                finish_file(&mut files, &mut file);
            }
            let current = file.get_or_insert_with(|| make_file(String::new(), String::new()));
            current.old_path = old;
            current.new_path = new;
            if current.old_path.is_empty() {
                current.status = FileStatus::Added;
            } else if current.new_path.is_empty() {
                current.status = FileStatus::Deleted;
            }
            has_file_headers = true;
        } else if let (true, Some((old, new))) = (
            // A Git header introduces its own notice. Without one, the notice is a file.
            has_file_headers || file.is_none(),
            binary_notice_paths(line),
        ) {
            finish_file(&mut files, &mut file);
            let mut binary = make_file(patch_path(old, "a/"), patch_path(new, "b/"));
            binary.binary = true;
            if binary.old_path.is_empty() {
                binary.status = FileStatus::Added;
            } else if binary.new_path.is_empty() {
                binary.status = FileStatus::Deleted;
            }
            file = Some(binary);
            has_file_headers = true;
        } else if let Some(current) = file.as_mut() {
            if line.starts_with("new file mode ") {
                current.old_path.clear();
                current.status = FileStatus::Added;
            } else if line.starts_with("deleted file mode ") {
                current.new_path.clear();
                current.status = FileStatus::Deleted;
            } else if let Some(path) = line.strip_prefix("rename from ") {
                current.status = FileStatus::Renamed;
                current.old_path = decode_path(path);
            } else if let Some(path) = line.strip_prefix("rename to ") {
                current.new_path = decode_path(path);
            } else if let Some(path) = line.strip_prefix("copy from ") {
                current.status = FileStatus::Copied;
                current.old_path = decode_path(path);
            } else if let Some(path) = line.strip_prefix("copy to ") {
                current.new_path = decode_path(path);
            } else if line == "GIT binary patch"
                || (line.starts_with("Binary files ") && line.ends_with(" differ"))
            {
                current.binary = true;
            } else {
                hunk = parse_hunk_header(line);
            }
        }
    }
    if let (Some(current), Some(active)) = (file.as_mut(), hunk) {
        current.hunks.push(active.data);
    }
    finish_file(&mut files, &mut file);
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_diff() {
        let diff = r#"diff --git a/src/main.rs b/src/main.rs
index abc1234..def5678 100644
--- a/src/main.rs
+++ b/src/main.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!("hello");
+    println!("hello, world!");
+    println!("from rust");
 }
"#;
        let files = parse_diff(diff);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].new_path, "src/main.rs");
        assert_eq!(files[0].additions, 2);
        assert_eq!(files[0].deletions, 1);
    }

    #[test]
    fn detects_dockerfile_by_name_and_extension() {
        for path in ["Dockerfile", "dir/Dockerfile", "build.dockerfile"] {
            assert_eq!(detect_language(path).as_deref(), Some("dockerfile"));
        }
        for path in ["Makefile", "Dockerfile/README", "notes.txt", ""] {
            assert_eq!(detect_language(path), None);
        }
    }

    #[test]
    fn sample_patch_hunks_match_their_declared_counts() {
        let sample = include_str!("../../test/sample.patch");
        let files = parse_diff(sample);
        assert_eq!(files.len(), 7);
        let hunks: Vec<_> = files.iter().flat_map(|file| &file.hunks).collect();
        let body_lines = sample
            .lines()
            .filter(|line| {
                line.starts_with([' ', '+', '-'])
                    && !line.starts_with("--- ")
                    && !line.starts_with("+++ ")
            })
            .count();
        assert_eq!(
            hunks.iter().map(|hunk| hunk.lines.len()).sum::<usize>(),
            body_lines
        );
        for hunk in hunks {
            let old = hunk.lines.iter().filter(|l| l.old_line_number.is_some());
            let new = hunk.lines.iter().filter(|l| l.new_line_number.is_some());
            assert_eq!(old.count(), hunk.old_count as usize, "{}", hunk.header);
            assert_eq!(new.count(), hunk.new_count as usize, "{}", hunk.header);
        }
    }

    #[test]
    fn test_new_file() {
        let diff = r#"diff --git a/new_file.txt b/new_file.txt
new file mode 100644
index 0000000..e69de29
--- /dev/null
+++ b/new_file.txt
@@ -0,0 +1,2 @@
+Hello
+World
"#;
        let files = parse_diff(diff);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].status, FileStatus::Added);
        assert_eq!(files[0].additions, 2);
    }

    #[test]
    fn test_no_newline_at_end_of_file() {
        let diff = r#"diff --git a/file.txt b/file.txt
index abc1234..def5678 100644
--- a/file.txt
+++ b/file.txt
@@ -1 +1 @@
-old
+new
\ No newline at end of file
"#;
        let files = parse_diff(diff);
        assert_eq!(files.len(), 1);
        let no_newline = files[0].hunks[0]
            .lines
            .iter()
            .find(|l| l.line_type == DiffLineType::NoNewline)
            .expect("expected a NoNewline line");
        assert_eq!(no_newline.content, "No newline at end of file");
        assert_eq!(no_newline.old_line_number, None);
        assert_eq!(no_newline.new_line_number, None);
    }

    #[test]
    fn counts_header_like_lines_in_crlf_hunks() {
        let diff = concat!(
            "diff --git a/hello world.txt b/hello world.txt\r\n",
            "--- a/hello world.txt\t\r\n+++ b/hello world.txt\t\r\n",
            "@@ -10,2 +12,2 @@ example\r\n",
            "--- a/not-a-header\r\n+++ b/not-a-header\r\n same\r\n",
            "\r\nmail footer\r\n"
        );
        let files = parse_diff(diff);
        let file = &files[0];
        assert_eq!(file.old_path, "hello world.txt");
        assert_eq!(file.new_path, "hello world.txt");
        assert_eq!((file.additions, file.deletions), (1, 1));
        let lines = &file.hunks[0].lines;
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].content, "-- a/not-a-header");
        assert_eq!(lines[1].content, "++ b/not-a-header");
        assert_eq!(lines[2].old_line_number, Some(11));
        assert_eq!(lines[2].new_line_number, Some(13));
    }

    #[test]
    fn preserves_copy_rename_binary_and_mode_only_metadata() {
        let diff = r#"diff --git a/original.bin b/copied.bin
similarity index 100%
copy from original.bin
copy to copied.bin
Binary files a/original.bin and b/copied.bin differ
diff --git "a/caf\303\251.txt" "b/caf\303\251.rs"
similarity index 100%
rename from "caf\303\251.txt"
rename to "caf\303\251.rs"
diff --git a/logo.png b/logo.png
new file mode 100644
GIT binary patch
literal 1
A00000
diff --git a/some b/folder/file name.sh b/some b/folder/file name.sh
old mode 100644
new mode 100755
"#;
        let files = parse_diff(diff);
        assert_eq!(files.len(), 4);
        assert_eq!(files[0].status, FileStatus::Copied);
        assert!(files[0].binary);
        assert_eq!(files[0].new_path, "copied.bin");
        assert_eq!(files[1].status, FileStatus::Renamed);
        assert_eq!(files[1].old_path, "café.txt");
        assert_eq!(files[1].new_path, "café.rs");
        assert_eq!(files[1].language.as_deref(), Some("rust"));
        assert_eq!(files[2].status, FileStatus::Added);
        assert_eq!(files[2].old_path, "");
        assert!(files[2].binary);
        assert_eq!(files[3].old_path, "some b/folder/file name.sh");
        assert_eq!(files[3].old_path, files[3].new_path);
        assert!(files.iter().all(|file| file.hunks.is_empty()));
    }

    #[test]
    fn accepts_multiple_plain_unified_files_with_timestamps() {
        let diff = concat!(
            "--- /dev/null\t2000-01-01\n+++ notes.txt\t2000-01-02\n",
            "@@ -0,0 +1 @@\n+written\n",
            "--- old.rs\t2000-01-01\n+++ /dev/null\t2000-01-02\n",
            "@@ -1 +0,0 @@\n-deleted"
        );
        let files = parse_diff(diff);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].status, FileStatus::Added);
        assert_eq!(files[0].new_path, "notes.txt");
        assert_eq!(files[1].status, FileStatus::Deleted);
        assert_eq!(files[1].language.as_deref(), Some("rust"));
        assert_eq!(files[1].new_path, "");
    }

    #[test]
    fn handles_large_hunks_without_preallocating_declared_size() {
        let mut diff = "diff --git a/large b/large\n@@ -0,0 +1,10000 @@\n".to_string();
        diff.push_str(&"+addition\n".repeat(10_000));
        let files = parse_diff(&diff);
        assert_eq!(files[0].additions, 10_000);
        assert_eq!(files[0].hunks[0].lines[9999].new_line_number, Some(10_000));

        let diff = "diff --git a/x b/x\n@@ -0,0 +1,4294967295 @@\n+one\n";
        assert_eq!(parse_diff(diff)[0].additions, 1);
    }

    #[test]
    fn checks_the_end_of_ranges_and_ignores_empty_input() {
        let diff = concat!(
            "diff --git a/x b/x\n",
            "@@ -4294967295,2 +1 @@\n-unusable\n",
            "@@ -4294967295 +4294967295 @@\n-old\n+new\n"
        );
        let files = parse_diff(diff);
        assert_eq!(files[0].hunks.len(), 1);
        assert_eq!(files[0].hunks[0].lines[1].new_line_number, Some(u32::MAX));
        assert!(parse_diff("").is_empty());
        assert!(parse_diff("\r\n\r\n").is_empty());
    }

    #[test]
    fn parses_the_documented_sample_patch() {
        let files = parse_diff(include_str!("../../test/sample.patch"));
        assert!(!files.is_empty());
        assert!(files.iter().all(|file| !file.hunks.is_empty()));
    }

    #[test]
    fn serializes_binary_metadata_and_line_numbers_for_the_viewer() {
        let diff = concat!(
            "diff --git a/logo.png b/logo.png\n",
            "new file mode 100644\nBinary files /dev/null and b/logo.png differ\n",
            "diff --git a/notes.txt b/notes.txt\n",
            "--- a/notes.txt\n+++ b/notes.txt\n@@ -4 +8 @@\n-old\n+new\n"
        );
        let files = serde_json::to_value(parse_diff(diff)).unwrap();
        assert_eq!(files[0]["newPath"], "logo.png");
        assert_eq!(files[0]["oldPath"], "");
        assert_eq!(files[0]["status"], "added");
        assert_eq!(files[0]["binary"], true);
        assert_eq!(files[1]["hunks"][0]["lines"][0]["type"], "removed");
        assert_eq!(files[1]["hunks"][0]["lines"][0]["oldLineNumber"], 4);
        assert_eq!(files[1]["hunks"][0]["lines"][1]["newLineNumber"], 8);
    }

    #[test]
    fn binary_notices_without_a_git_header_are_separate_files() {
        let diff = concat!(
            "diff -ru a/a.txt b/a.txt\n--- a/a.txt\t2000-01-01\n+++ b/a.txt\t2000-01-01\n",
            "@@ -1 +1 @@\n-1\n+2\n",
            "Binary files a/logo.png and b/logo.png differ\n",
            "Binary files a/x and y.bin and b/x and y.bin differ\n"
        );
        let files = parse_diff(diff);
        assert_eq!(files.len(), 3);
        assert!(files.iter().all(|f| f.status == FileStatus::Modified));
        assert!(!files[0].binary);
        assert_eq!(files[0].hunks.len(), 1);
        assert!(files[1].binary && files[2].binary);
        assert_eq!(files[1].old_path, "logo.png");
        assert_eq!(files[1].new_path, "logo.png");
        assert_eq!(files[2].new_path, "x and y.bin");
    }

    #[test]
    fn binary_notices_report_added_and_deleted_files() {
        let files = parse_diff(concat!(
            "Binary files /dev/null and b/new.png differ\n",
            "Binary files a/old.png and /dev/null differ\n"
        ));
        assert_eq!(files[0].status, FileStatus::Added);
        assert_eq!(files[1].status, FileStatus::Deleted);
    }

    #[test]
    fn a_binary_notice_alone_is_a_changed_file() {
        let files = parse_diff("Binary files old/logo.png and new/logo.png differ\n");
        assert_eq!(files.len(), 1);
        assert!(files[0].binary);
        assert_eq!(files[0].old_path, "old/logo.png");
        assert_eq!(files[0].new_path, "new/logo.png");
    }

    #[test]
    fn localized_missing_newline_notices_do_not_end_the_hunk() {
        let diff = concat!(
            "--- a.txt\n+++ b.txt\n@@ -1 +1 @@\n-old\n",
            "\\ Kein Zeilenumbruch am Dateiende.\n+new\n",
            "\\ Kein Zeilenumbruch am Dateiende.\n"
        );
        let files = parse_diff(diff);
        assert_eq!((files[0].additions, files[0].deletions), (1, 1));
        let lines = &files[0].hunks[0].lines;
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[1].line_type, DiffLineType::NoNewline);
        assert_eq!(lines[1].content, "Kein Zeilenumbruch am Dateiende.");
    }

    #[test]
    fn parses_merge_conflicts_as_combined_diffs() {
        let diff = concat!(
            "diff --git a/a.sh b/a.sh\nold mode 100644\nnew mode 100755\n",
            "diff --cc f b.txt\nindex e788115,42b8e7a..0000000\n",
            "--- a/f b.txt\n+++ b/f b.txt\n@@@ -1,4 -1,3 +1,7 @@@ ctx\n",
            "  one\n- gone\n++<<<<<<< HEAD\n +ours\n++=======\n+ theirs\n",
            "++>>>>>>> o\n  three\n",
            "diff --git a/z b/z\n--- a/z\n+++ b/z\n@@ -1 +1 @@\n-1\n+2\n"
        );
        let files = parse_diff(diff);
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].new_path, "a.sh");
        assert!(files[0].hunks.is_empty());
        let file = &files[1];
        assert_eq!(file.old_path, "f b.txt");
        assert_eq!(file.new_path, "f b.txt");
        assert_eq!(file.status, FileStatus::Modified);
        assert_eq!((file.additions, file.deletions), (5, 1));
        let hunk = &file.hunks[0];
        assert_eq!((hunk.old_start, hunk.old_count), (1, 4));
        assert_eq!((hunk.new_start, hunk.new_count), (1, 7));
        let numbers: Vec<_> = hunk
            .lines
            .iter()
            .map(|l| (l.content.as_str(), l.old_line_number, l.new_line_number))
            .collect();
        assert_eq!(
            numbers,
            [
                ("one", Some(1), Some(1)),
                ("gone", Some(2), None),
                ("<<<<<<< HEAD", None, Some(2)),
                ("ours", Some(3), Some(3)),
                ("=======", None, Some(4)),
                ("theirs", None, Some(5)),
                (">>>>>>> o", None, Some(6)),
                ("three", Some(4), Some(7)),
            ]
        );
        assert_eq!(files[2].additions, 1);
    }

    #[test]
    fn combined_diffs_without_hunks_keep_their_own_record() {
        let diff = concat!(
            "diff --cc logo.png\nindex 1,2..3\nBinary files differ\n",
            "diff --combined gone.rs\nindex 1,2..0\ndeleted file mode 100644,100644\n",
            "--- a/gone.rs\n+++ /dev/null\n@@@ -1,1 -1,1 +0,0 @@@\n--old\n"
        );
        let files = parse_diff(diff);
        assert_eq!(files.len(), 2);
        assert!(files[0].binary);
        assert_eq!(files[0].new_path, "logo.png");
        assert_eq!(files[1].status, FileStatus::Deleted);
        assert_eq!(files[1].old_path, "gone.rs");
        assert_eq!(files[1].deletions, 1);
        let bad = "diff --cc x\n@@@ -1 +1 @@@\n++a\n@@@@ -1 -1 +1 @@@@\n+++a\n";
        assert!(parse_diff(bad)[0].hunks.is_empty());
    }
}
