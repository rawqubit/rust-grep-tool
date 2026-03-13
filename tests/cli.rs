use assert_cmd::Command;
use predicates::prelude::*;
use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn test_missing_pattern_argument() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("rust-grep-tool")?;
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
    Ok(())
}

#[test]
fn test_find_pattern_in_file() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("test.txt");
    let mut file = File::create(&file_path)?;
    writeln!(file, "Hello World\nThis is a test\nRust is awesome")?;

    let mut cmd = Command::cargo_bin("rust-grep-tool")?;
    cmd.arg("test")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("This is a test"))
        .stdout(predicate::str::contains("Hello World").not());

    Ok(())
}

#[test]
fn test_ignore_case() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("test.txt");
    let mut file = File::create(&file_path)?;
    writeln!(file, "Hello World\nThis is a test\nRust is awesome")?;

    let mut cmd = Command::cargo_bin("rust-grep-tool")?;
    cmd.arg("rUsT")
        .arg(dir.path())
        .arg("--ignore-case")
        .assert()
        .success()
        .stdout(predicate::str::contains("Rust is awesome"));

    Ok(())
}

#[test]
fn test_line_number() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("test.txt");
    let mut file = File::create(&file_path)?;
    writeln!(file, "Hello World\nThis is a test\nRust is awesome")?;

    let mut cmd = Command::cargo_bin("rust-grep-tool")?;
    cmd.arg("test")
        .arg(dir.path())
        .arg("--line-number")
        .assert()
        .success()
        .stdout(predicate::str::contains("2:This is a test"));

    Ok(())
}

#[test]
fn test_empty_match_behavior() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let file_path = dir.path().join("test.txt");
    let mut file = File::create(&file_path)?;
    writeln!(file, "Hello World\nThis is a test\nRust is awesome")?;

    let mut cmd = Command::cargo_bin("rust-grep-tool")?;
    cmd.arg("nonexistentpattern")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    Ok(())
}
