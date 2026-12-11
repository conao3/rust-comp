//! rust-comp: Local diff viewer powered by Tauri v2 + React.
//!
//! Tauri commands exposed to the React frontend.

mod diff;

/// Public re-export of diff utilities for use by the CLI binary (main.rs).
pub mod diff_util {
    pub use crate::diff::run_git_diff;
}

use diff::{parse_diff, run_git_diff, DiffFile};

/// Initial diff text handed from the CLI launcher in memory.
pub struct InitialDiff(pub Option<String>);

/// Parse a unified diff string and return structured diff data.
#[tauri::command]
fn cmd_parse_diff(diff_text: String) -> Vec<DiffFile> {
    parse_diff(&diff_text)
}

/// Run `git diff` in a repository directory and return structured diff data.
/// `args` are forwarded directly to `git diff` (e.g., ["HEAD~1", "--", "src/"]).
#[tauri::command]
fn cmd_git_diff(repo_path: String, args: Vec<String>) -> Result<Vec<DiffFile>, String> {
    let text = run_git_diff(&repo_path, &args)?;
    Ok(parse_diff(&text))
}

fn resolve_initial_diff(in_memory: Option<&str>) -> Result<String, String> {
    if let Some(diff) = in_memory.filter(|s| !s.is_empty()) {
        Ok(diff.to_string())
    } else if let Ok(path) = std::env::var("COMP_DIFF_PATH") {
        std::fs::read_to_string(&path).map_err(|e| e.to_string())
    } else if let Ok(text) = std::env::var("COMP_DIFF_TEXT") {
        Ok(text)
    } else {
        Ok(String::new())
    }
}

/// Read the initial diff text stored in memory by the CLI launcher,
/// falling back to `COMP_DIFF_PATH` or `COMP_DIFF_TEXT` when set by the caller.
#[tauri::command]
fn cmd_get_initial_diff(state: tauri::State<'_, InitialDiff>) -> Result<String, String> {
    resolve_initial_diff(state.0.as_deref())
}

/// Return the current working directory (for git diff default).
#[tauri::command]
fn cmd_get_cwd() -> String {
    std::env::current_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn run_with_initial_diff(initial_diff: Option<String>) {
    tauri::Builder::default()
        .manage(InitialDiff(initial_diff))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            cmd_parse_diff,
            cmd_git_diff,
            cmd_get_initial_diff,
            cmd_get_cwd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    run_with_initial_diff(None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn test_initial_diff_returns_same_text_on_repeated_calls() {
        let _guard = ENV_LOCK.lock().unwrap();
        let diff = "diff --git a/a.txt b/a.txt\n@@ -1 +1 @@\n-old\n+new\n";
        let state = InitialDiff(Some(diff.to_string()));
        assert_eq!(resolve_initial_diff(state.0.as_deref()).unwrap(), diff);
        assert_eq!(resolve_initial_diff(state.0.as_deref()).unwrap(), diff);
    }

    #[test]
    fn test_caller_supplied_comp_diff_path_is_read_and_preserved() {
        let _guard = ENV_LOCK.lock().unwrap();
        let path = std::env::temp_dir().join(format!(
            "rust-comp-caller-supplied-{}.patch",
            std::process::id()
        ));
        let expected = "diff --git a/sample.txt b/sample.txt\n+hello\n";
        std::fs::write(&path, expected).expect("write caller patch file");

        let prev_path = std::env::var_os("COMP_DIFF_PATH");
        let prev_text = std::env::var_os("COMP_DIFF_TEXT");
        unsafe {
            std::env::set_var("COMP_DIFF_PATH", &path);
            std::env::remove_var("COMP_DIFF_TEXT");
        }

        let first = resolve_initial_diff(None);
        let second = resolve_initial_diff(None);
        let still_exists = path.exists();

        unsafe {
            match prev_path {
                Some(v) => std::env::set_var("COMP_DIFF_PATH", v),
                None => std::env::remove_var("COMP_DIFF_PATH"),
            }
            match prev_text {
                Some(v) => std::env::set_var("COMP_DIFF_TEXT", v),
                None => std::env::remove_var("COMP_DIFF_TEXT"),
            }
        }
        let _ = std::fs::remove_file(&path);

        assert_eq!(first.unwrap(), expected);
        assert_eq!(second.unwrap(), expected);
        assert!(
            still_exists,
            "caller-supplied COMP_DIFF_PATH must not be deleted"
        );
    }

    #[test]
    fn test_initial_diff_precedence() {
        let _guard = ENV_LOCK.lock().unwrap();
        let path =
            std::env::temp_dir().join(format!("rust-comp-precedence-{}.patch", std::process::id()));
        std::fs::write(&path, "from-path").expect("write precedence patch file");

        let prev_path = std::env::var_os("COMP_DIFF_PATH");
        let prev_text = std::env::var_os("COMP_DIFF_TEXT");
        unsafe {
            std::env::set_var("COMP_DIFF_PATH", &path);
            std::env::set_var("COMP_DIFF_TEXT", "from-text");
        }

        let with_memory = resolve_initial_diff(Some("from-memory"));
        let with_empty_memory = resolve_initial_diff(Some(""));

        unsafe {
            std::env::remove_var("COMP_DIFF_PATH");
        }
        let with_text_only = resolve_initial_diff(None);

        unsafe {
            std::env::remove_var("COMP_DIFF_TEXT");
        }
        let with_none = resolve_initial_diff(None);

        unsafe {
            match prev_path {
                Some(v) => std::env::set_var("COMP_DIFF_PATH", v),
                None => std::env::remove_var("COMP_DIFF_PATH"),
            }
            match prev_text {
                Some(v) => std::env::set_var("COMP_DIFF_TEXT", v),
                None => std::env::remove_var("COMP_DIFF_TEXT"),
            }
        }
        let _ = std::fs::remove_file(&path);

        assert_eq!(with_memory.unwrap(), "from-memory");
        assert_eq!(with_empty_memory.unwrap(), "from-path");
        assert_eq!(with_text_only.unwrap(), "from-text");
        assert_eq!(with_none.unwrap(), "");
    }
}
