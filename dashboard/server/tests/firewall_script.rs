//! `dashboard/setup/firewall.sh`, root's one step on a host, tried with
//! stand-ins for `id` and `ufw`, so no firewall is read or changed.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A folder of stand-ins, `id` answering `uid` and `ufw` saying `status` and
/// noting every other call in `calls`.
fn stand_ins(name: &str, uid: &str, status: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("firewall-{name}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let ufw = format!(
        "#!/bin/sh\nif [ \"$1\" = status ]; then echo 'Status: {status}'; seq 100000; exit; fi\n\
         echo \"$1 $2\" >>'{}'\n",
        folder.join("calls").display()
    );
    for (program, text) in [("id", format!("#!/bin/sh\necho {uid}\n")), ("ufw", ufw)] {
        let path = folder.join(program);
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    folder
}

/// The script run with `folder`'s stand-ins first on the path, and the rules
/// it asked `ufw` for.
fn run(folder: &Path) -> (Output, String) {
    let path = format!("{}:{}", folder.display(), std::env::var("PATH").unwrap());
    let output = Command::new("bash")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../setup/firewall.sh"))
        .env("PATH", path)
        .output()
        .unwrap();
    let calls = fs::read_to_string(folder.join("calls")).unwrap_or_default();
    (output, calls)
}

#[test]
fn firewall_script_adds_its_two_rules_where_ufw_is_active() {
    // Red when a rule is dropped, or an active ufw with more to say than a
    // pipe holds is taken for an inactive one.
    let (output, calls) = run(&stand_ins("active", "0", "active"));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(calls, "allow 50999/udp\nallow 10000/tcp\n");
}

#[test]
fn firewall_script_changes_nothing_where_ufw_is_inactive() {
    // Red when a rule is added to a firewall nobody turned on.
    let (output, calls) = run(&stand_ins("inactive", "0", "inactive"));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(calls, "");
}

#[test]
fn firewall_script_refuses_an_account_that_is_not_root() {
    // Red when the account's run reports an active firewall as none.
    let (output, calls) = run(&stand_ins("account", "1000", "active"));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("as root"));
    assert_eq!(calls, "");
}
