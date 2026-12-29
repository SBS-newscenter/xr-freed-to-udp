//! `dashboard/setup/run.sh`, the service's one entry point, tried in a copy
//! of the package's shape so that no real program is started.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A package's top folder of the test's own, holding only a copy of `run.sh`.
fn tree(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xrfd-run-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("dashboard/setup")).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../setup/run.sh");
    fs::copy(script, root.join("dashboard/setup/run.sh")).unwrap();
    root
}

fn run(root: &Path, arguments: &[&str]) -> Output {
    Command::new("bash")
        .arg(root.join("dashboard/setup/run.sh"))
        .args(arguments)
        .current_dir("/")
        .output()
        .unwrap()
}

#[test]
fn run_script_says_what_is_missing_where_there_is_no_program() {
    // Red when a start in a tree that is no package fails without saying so.
    let root = tree("no-program");
    let output = run(&root, &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no unpacked release"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn run_script_starts_the_program_from_the_top_folder_with_its_arguments() {
    // Red when the program is started from another folder, where it would
    // find no server.toml, or the arguments are dropped on the way.
    let root = tree("packed");
    let program = root.join("xrfd-dashboard");
    fs::write(&program, "#!/bin/sh\npwd -P\necho \"$*\"\n").unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();

    let output = run(&root, &["--port", "9999"]);
    let printed = String::from_utf8_lossy(&output.stdout);
    let mut lines = printed.lines();
    let started_in = PathBuf::from(lines.next().unwrap());
    assert_eq!(started_in, fs::canonicalize(&root).unwrap());
    assert_eq!(lines.next(), Some("--port 9999"));
    let _ = fs::remove_dir_all(&root);
}
