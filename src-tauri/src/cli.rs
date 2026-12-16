use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::Command;

pub fn read_diff(
    args: &[OsString],
    stdin_is_terminal: bool,
    stdin: impl Read,
    configured_path: Option<OsString>,
    configured_text: Option<OsString>,
) -> Result<String, String> {
    if let [only] = args {
        let path = Path::new(only);
        if path.is_file() {
            return read_patch(path);
        }
    }
    if !args.is_empty() {
        return run_git_diff(args);
    }
    if let Some(path) = configured_path {
        return read_patch(Path::new(&path));
    }
    if let Some(text) = configured_text {
        return Ok(text.to_string_lossy().into_owned());
    }
    if !stdin_is_terminal {
        let mut bytes = Vec::new();
        let mut stdin = stdin;
        stdin
            .read_to_end(&mut bytes)
            .map_err(|error| format!("could not read standard input: {error}"))?;
        return Ok(String::from_utf8_lossy(&bytes).into_owned());
    }
    run_git_diff(&[])
}

fn read_patch(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path)
        .map_err(|error| format!("could not read patch {}: {error}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn run_git_diff(args: &[OsString]) -> Result<String, String> {
    let output = Command::new("git")
        .args([
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--src-prefix=a/",
            "--dst-prefix=b/",
        ])
        .args(args)
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    // git diff --exit-code / --quiet / --no-index return 1 when files differ.
    if output.status.success() || output.status.code() == Some(1) && output.stderr.is_empty() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!(
            "git diff failed ({}): {}",
            output.status,
            stderr.trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_pipe_is_an_explicit_empty_diff() {
        assert_eq!(read_diff(&[], false, &b""[..], None, None).unwrap(), "");
    }

    #[test]
    fn configured_text_works_when_stdin_is_not_a_terminal() {
        assert_eq!(
            read_diff(&[], false, &b""[..], None, Some("from text".into())).unwrap(),
            "from text"
        );
    }

    #[test]
    fn explicit_patch_path_wins_without_discarding_the_file() {
        let patch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test/sample.patch");
        let args = [patch.as_os_str().to_owned()];
        let expected = include_str!("../../test/sample.patch");
        let actual = read_diff(
            &args,
            false,
            &b"from stdin"[..],
            None,
            Some("from environment".into()),
        )
        .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(std::fs::read_to_string(&patch).unwrap(), expected);
    }

    #[test]
    fn a_patch_can_contain_non_utf8_bytes() {
        assert_eq!(
            read_diff(&[], false, &b"+bytes \xff\n"[..], None, None).unwrap(),
            "+bytes \u{fffd}\n"
        );
    }
}
