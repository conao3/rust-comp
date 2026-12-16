//! rust-comp: Local diff viewer powered by Tauri v2 + React.

mod diff;

use diff::{parse_diff, DiffFile};

struct InitialDiff(Vec<DiffFile>);

/// The viewer reads only the patch selected by the launcher. It cannot ask the
/// backend to read another file or start a Git process.
#[tauri::command]
fn cmd_get_initial_diff(state: tauri::State<'_, InitialDiff>) -> Vec<DiffFile> {
    state.0.clone()
}

pub fn run_with_initial_diff(diff_text: &str) {
    tauri::Builder::default()
        .manage(InitialDiff(parse_diff(diff_text)))
        .invoke_handler(tauri::generate_handler![cmd_get_initial_diff])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    run_with_initial_diff("");
}
