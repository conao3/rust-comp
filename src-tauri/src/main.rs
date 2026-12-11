// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{self, Read};

fn main() {
    launch(read_diff_input(), rust_comp_lib::run_with_initial_diff);
}

/// Reads the diff text the launcher was given.
fn read_diff_input() -> String {
    let args: Vec<String> = std::env::args().collect();

    // Determine the diff text source:
    // 1. If stdin is not a TTY (piped), read from stdin
    // 2. If a file path is given as an argument, read from file
    // 3. Otherwise, default to `git diff` in current directory

    if is_stdin_piped() {
        // git diff | comp
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .expect("Failed to read stdin");
        buf
    } else if args.len() >= 2 && std::path::Path::new(&args[1]).exists() {
        // comp path/to/file.diff
        std::fs::read_to_string(&args[1]).expect("Failed to read diff file")
    } else if args.len() >= 2 {
        // comp HEAD~1 -- src/  (forward args to git diff)
        let repo_path = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        rust_comp_lib::diff_util::run_git_diff(&repo_path, &args[1..]).unwrap_or_default()
    } else {
        // comp  (no args: git diff HEAD in current dir)
        let repo_path = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        rust_comp_lib::diff_util::run_git_diff(&repo_path, &[]).unwrap_or_default()
    }
}

/// The whole startup path after the diff text is read: hands the diff to `start_app` in memory.
/// Nothing on this path writes the diff to a file.
fn launch(diff_text: String, start_app: impl FnOnce(Option<String>)) {
    start_app(prepare_initial_diff(diff_text));
}

fn prepare_initial_diff(diff_text: String) -> Option<String> {
    if diff_text.is_empty() {
        None
    } else {
        Some(diff_text)
    }
}

/// Returns true if stdin is piped (not a terminal).
fn is_stdin_piped() -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        libc_isatty(io::stdin().as_raw_fd()) == 0
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(unix)]
extern "C" {
    fn isatty(fd: i32) -> i32;
}

#[cfg(unix)]
fn libc_isatty(fd: i32) -> i32 {
    unsafe { isatty(fd) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read test TMPDIR")
            .map(|entry| entry.expect("read test TMPDIR entry").path())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn test_startup_creates_no_temp_patch_file() {
        let base =
            std::env::temp_dir().join(format!("rust-comp-test-tmpdir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("create test TMPDIR");

        let prev_tmpdir = std::env::var_os("TMPDIR");
        let prev_diff_path = std::env::var_os("COMP_DIFF_PATH");
        unsafe {
            std::env::set_var("TMPDIR", &base);
            std::env::remove_var("COMP_DIFF_PATH");
        }

        let mut started = Vec::new();
        let mut entries_at_start = Vec::new();
        let mut diff_path_at_start = None;
        launch("diff --git a/a b/a\n".to_string(), |initial_diff| {
            entries_at_start = entries(&base);
            diff_path_at_start = std::env::var_os("COMP_DIFF_PATH");
            started.push(initial_diff);
        });
        let entries_after = entries(&base);

        unsafe {
            match prev_tmpdir {
                Some(v) => std::env::set_var("TMPDIR", v),
                None => std::env::remove_var("TMPDIR"),
            }
            match prev_diff_path {
                Some(v) => std::env::set_var("COMP_DIFF_PATH", v),
                None => std::env::remove_var("COMP_DIFF_PATH"),
            }
        }
        let _ = std::fs::remove_dir_all(&base);

        assert_eq!(started, vec![Some("diff --git a/a b/a\n".to_string())]);
        assert!(
            entries_at_start.is_empty(),
            "expected no file in TMPDIR when the app starts, found {entries_at_start:?}"
        );
        assert!(
            entries_after.is_empty(),
            "expected no file in TMPDIR after startup, found {entries_after:?}"
        );
        assert_eq!(
            diff_path_at_start, None,
            "startup must hand the diff over in memory, not through COMP_DIFF_PATH"
        );
    }

    #[test]
    fn test_startup_with_empty_diff_starts_without_initial_diff() {
        let mut started = Vec::new();
        launch(String::new(), |initial_diff| started.push(initial_diff));
        assert_eq!(started, vec![None]);
    }
}
