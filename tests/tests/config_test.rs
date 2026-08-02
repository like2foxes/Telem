use std::{
    fs::{self, File},
    io::Read,
};

use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;

const CONFIG_NAME: &str = "telem.toml";
#[test]
fn init_create_default_config_once() {
    let dir = tempfile::tempdir().unwrap();
    Command::cargo_bin("telem")
        .unwrap()
        .args(&["config", "init"])
        .current_dir(&dir)
        .assert()
        .success();

    let default_config_exist = fs::read_dir(dir.path())
        .unwrap()
        .any(|ent| ent.unwrap().file_name() == CONFIG_NAME);

    assert!(default_config_exist);

    Command::cargo_bin("telem")
        .unwrap()
        .args(&["config", "init"])
        .current_dir(&dir)
        .assert()
        .failure()
        .stderr(contains(format!(
            "File exists: {}",
            dir.path().to_str().unwrap()
        )));
}
