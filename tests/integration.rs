use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("api_clean_shell")
        .unwrap()
        .assert()
        .success();
}