use assert_cmd::Command;

#[test]
fn init_create_default_config() {
    let dir = tempfile::tempdir().unwrap();
    Command::cargo_bin("telem")
        .unwrap()
        .args(&["config", "init"])
        .current_dir(&dir)
        .assert()
        .success();
}
