//! AAA integration tests for SigmaOS-diff2patches.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_diff2patches"))
}

fn fixture(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("d2p-test-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("debian/patches")).unwrap();
    fs::write(dir.join("debian/control"), "Source: pkg\nVersion: 1.0-1\n").unwrap();
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (String, i32) {
    let out = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (s, out.status.code().unwrap_or(-1))
}

#[test]
fn help_and_version() {
    let d = fixture("help");
    let (out, rc) = run(&d, &["--help"]);
    assert!(out.starts_with("Usage: diff2patches"));
    assert_eq!(rc, 0);
    let (out, rc) = run(&d, &["--version"]);
    assert!(out.contains("devscripts package, version 2.23.7"));
    assert_eq!(rc, 0);
}

#[test]
fn missing_diffgz() {
    let d = fixture("missing");
    let (out, rc) = run(&d, &["nope.diff.gz"]);
    assert_eq!(out, "Couldn't find nope.diff.gz, aborting!\n");
    assert_eq!(rc, 1);
}

#[test]
fn no_args_uses_unspecified_name() {
    let d = fixture("noargs");
    let (out, rc) = run(&d, &[]);
    assert_eq!(out, "Couldn't find an unspecified .diff.gz, aborting!\n");
    assert_eq!(rc, 1);
}

#[test]
fn missing_debian_control() {
    let dir = env::temp_dir().join(format!("d2p-nocontrol-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("x.diff.gz"), b"notgzip").unwrap();
    let (out, rc) = run(&dir, &["x.diff.gz"]);
    assert_eq!(out, "Couldn't find debian/control!\n");
    assert_eq!(rc, 1);
}

#[test]
fn extracts_patches_from_diffgz() {
    let d = fixture("extract");
    // Build a real .diff.gz with one debian/ file and one source file.
    let a = d.join("a");
    let b = d.join("b");
    fs::create_dir_all(a.join("debian")).unwrap();
    fs::create_dir_all(b.join("debian")).unwrap();
    fs::write(a.join("debian/rules"), "old\n").unwrap();
    fs::write(b.join("debian/rules"), "new\n").unwrap();
    fs::write(a.join("foo.c"), "old\n").unwrap();
    fs::write(b.join("foo.c"), "new\n").unwrap();
    let diff = Command::new("diff")
        .args(["-ruN", "a", "b"])
        .current_dir(&d)
        .output()
        .unwrap();
    let gz = Command::new("gzip")
        .args(["-c"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut c| {
            use std::io::Write;
            c.stdin.take().unwrap().write_all(&diff.stdout)?;
            c.wait_with_output()
        })
        .unwrap();
    fs::write(d.join("pkg.diff.gz"), &gz.stdout).unwrap();

    let (out, rc) = run(&d, &["pkg.diff.gz"]);
    assert!(out.contains("Patches will be extracted under debian/patches/"));
    assert!(out.contains("Extracting foo.c...done"));
    assert!(!out.contains("debian/rules"));
    assert_eq!(rc, 0);
    assert!(d.join("debian/patches/foo.c.patch").exists());
}
