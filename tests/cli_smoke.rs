use std::process::Command;

use tempfile::NamedTempFile;

#[test]
fn plain_stdout_and_dump_ir_work() {
    let file = NamedTempFile::new().unwrap();
    std::fs::write(file.path(), "# Smoke\n\nHello **Rust**.").unwrap();
    let exe = env!("CARGO_BIN_EXE_crabmark");

    let plain = Command::new(exe)
        .arg(file.path())
        .arg("--plain")
        .arg("--width")
        .arg("40")
        .output()
        .unwrap();
    assert!(
        plain.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain.stderr)
    );
    assert!(String::from_utf8_lossy(&plain.stdout).contains("Smoke"));

    let ansi = Command::new(exe)
        .arg(file.path())
        .arg("--stdout")
        .arg("--width")
        .arg("40")
        .output()
        .unwrap();
    assert!(
        ansi.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ansi.stderr)
    );

    let dump = Command::new(exe)
        .arg(file.path())
        .arg("--dump-ir")
        .output()
        .unwrap();
    assert!(
        dump.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&dump.stderr)
    );
    assert!(String::from_utf8_lossy(&dump.stdout).contains("Document"));
}

#[test]
fn missing_file_reports_error() {
    let exe = env!("CARGO_BIN_EXE_crabmark");
    let output = Command::new(exe)
        .arg("/tmp/crabmark-definitely-missing.md")
        .arg("--plain")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed to read file"));
}
