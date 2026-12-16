use std::process::{Command, Stdio};

#[test]
fn help_does_not_start_the_gui_or_read_stdin() {
    let output = Command::new(env!("CARGO_BIN_EXE_comp"))
        .arg("--help")
        .stdin(Stdio::null())
        .output()
        .expect("run comp --help");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("Usage: comp"));
}

#[test]
fn reports_git_errors_without_starting_the_gui() {
    let output = Command::new(env!("CARGO_BIN_EXE_comp"))
        .arg("--not-a-comp-option")
        .stdin(Stdio::null())
        .output()
        .expect("run comp with an invalid Git option");
    assert!(!output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("comp: git diff failed"));
}
