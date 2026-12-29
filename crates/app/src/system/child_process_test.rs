use std::{path::Path, process::Stdio};

use super::*;

// RG-257 : le programme s'arrête avec ce qui l'a lancé.
#[test]
fn a_dropped_child_is_stopped() {
    let mut command = Command::new("sleep");
    let guarded = spawn(command.arg("60").stdin(Stdio::null())).expect("started");
    let process = format!("/proc/{}", guarded.child.id());
    assert!(Path::new(&process).exists());
    drop(guarded);
    assert!(!Path::new(&process).exists());
}
