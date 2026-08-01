use std::fs;

use assert_cmd::Command;

const CONFIG_NAME: &str = "telem.toml";
#[test]
fn init_create_default_config() {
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
}
