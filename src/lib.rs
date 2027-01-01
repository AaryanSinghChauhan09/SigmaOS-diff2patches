#![forbid(unsafe_code)]
//! diff2patches-compatible .diff.gz patch extractor — a faithful port of
//! the devscripts bash script. Delegates to `zcat`, `lsdiff`, and
//! `filterdiff` exactly like the reference.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn progname(argv0: &str) -> &str {
    argv0.rsplit('/').next().unwrap_or(argv0)
}

fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

fn usage(prog: &str) -> String {
    format!(
        "Usage: {prog} [options] FILE.diff.gz\n  Options:\n    --help          Show this message\n    --version       Show version and copyright information\n  debian/control must exist on the current path for this script to work\n  If debian/patches exists and is a directory, patches are extracted there,\n  otherwise they are extracted under debian/ (unless the environment variable\n  DEB_PATCHES is defined and points to a valid directory, in which case\n  patches are extracted there).\n"
    )
}

fn version(prog: &str) -> String {
    format!(
        "This is {prog}, from the Debian devscripts package, version 2.23.7ubuntu0.2\nThis code is copyright 2007, 2008 by Raphael Geissert, all rights reserved.\nThis program comes with ABSOLUTELY NO WARRANTY.\nYou are free to redistribute this code under the terms of the\nGNU General Public License, version 3 or later.\n"
    )
}

/// `which lsdiff` — PATH lookup.
fn which_lsdiff() -> bool {
    Command::new("which")
        .arg("lsdiff")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn is_executable(p: &Path) -> bool {
    fs::metadata(p)
        .map(|m| {
            m.is_file() && {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    m.permissions().mode() & 0o111 != 0
                }
                #[cfg(not(unix))]
                {
                    true
                }
            }
        })
        .unwrap_or(false)
}

/// `zcat FILE | lsdiff --strip 1 | grep -v ^debian/`
/// Returns (matching lines joined, pipeline exit status).
/// Pipeline status = grep's status: 1 when it outputs nothing.
fn extract_files(diffgz: &str) -> (Vec<String>, i32) {
    // zcat -> lsdiff --strip 1 -> grep -v ^debian/
    let mut zcat = match Command::new("zcat")
        .arg(diffgz)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return (Vec::new(), -1),
    };
    let zcat_out = zcat.stdout.take();
    let mut lsdiff = match Command::new("lsdiff")
        .arg("--strip")
        .arg("1")
        .stdin(zcat_out.map(Stdio::from).unwrap_or(Stdio::null()))
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => {
            let _ = zcat.wait();
            return (Vec::new(), -1);
        }
    };
    let lsdiff_out = lsdiff.stdout.take();
    // grep -v ^debian/ — keep lines NOT starting with "debian/".
    // `for file in $FILES` word-splits on IFS (space/tab/newline), so
    // collect raw lines then split.
    let mut raw_lines: Vec<String> = Vec::new();
    if let Some(rd) = lsdiff_out {
        let reader = BufReader::new(rd);
        for line in reader.lines() {
            let line = line.unwrap_or_default();
            if !line.starts_with("debian/") {
                raw_lines.push(line);
            }
        }
    }
    let _ = zcat.wait();
    let _ = lsdiff.wait();
    let lines: Vec<String> = raw_lines
        .join("\n")
        .split([' ', '\t', '\n'])
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    // grep -v exits 1 when it selects nothing.
    let grep_status = if lines.is_empty() { 1 } else { 0 };
    // Pipeline status is the LAST command's (grep) status.
    (lines, grep_status)
}

/// `zcat FILE | filterdiff -i FILE -p1 > OUT` — returns pipeline status
/// (filterdiff's, the last command).
fn run_filterdiff(diffgz: &str, file: &str, out_path: &Path) -> i32 {
    let mut zcat = match Command::new("zcat")
        .arg(diffgz)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return 127,
    };
    let zcat_out = zcat.stdout.take();
    let out = match fs::File::create(out_path) {
        Ok(f) => f,
        Err(_) => {
            let _ = zcat.wait();
            return 1;
        }
    };
    let status = Command::new("filterdiff")
        .arg("-i")
        .arg(file)
        .arg("-p1")
        .stdin(zcat_out.map(Stdio::from).unwrap_or(Stdio::null()))
        .stdout(Stdio::from(out))
        .stderr(Stdio::inherit())
        .status();
    let _ = zcat.wait();
    match status {
        Ok(s) => s.code().unwrap_or(128 + s.signal().unwrap_or(0)),
        Err(_) => 127,
    }
}

/// `readlink -f PATH` — canonicalize to absolute path.
fn readlink_f(p: &str) -> String {
    let abs = if Path::new(p).is_absolute() {
        PathBuf::from(p)
    } else {
        env::current_dir().unwrap_or_default().join(p)
    };
    // Resolve symlinks component-wise like readlink -f.
    let mut resolved = PathBuf::new();
    for comp in abs.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                resolved.pop();
            }
            std::path::Component::RootDir => resolved.push("/"),
            std::path::Component::Normal(c) => {
                let next = resolved.join(c);
                if let Ok(target) = fs::read_link(&next) {
                    if target.is_absolute() {
                        resolved = target;
                    } else {
                        resolved = resolved.join(target);
                    }
                } else {
                    resolved = next;
                }
            }
            std::path::Component::Prefix(_) => {}
        }
    }
    resolved.to_string_lossy().into_owned()
}

/// Run diff2patches; returns process exit code. `prog` is argv[0].
pub fn run(args: &[String], prog: &str) -> i32 {
    let prog_short = progname(prog).to_string();
    let first = args.first().map(|s| s.as_str()).unwrap_or("");
    match first {
        "--help" => {
            print!("{}", usage(&prog_short));
            return 0;
        }
        "--version" => {
            print!("{}", version(&prog_short));
            return 0;
        }
        _ => {}
    }

    if !which_lsdiff() {
        println!("lsdiff was not found in $PATH, package patchutils probably not installed!");
        return 1;
    }

    let mut diffgz = first.to_string();
    if !Path::new(&diffgz).is_file() {
        if diffgz.is_empty() {
            diffgz = "an unspecified .diff.gz".to_string();
        }
        println!("Couldn't find {}, aborting!", diffgz);
        return 1;
    }

    // debian/control check: dh_testdir if present, else file check.
    let dh = Path::new("/usr/bin/dh_testdir");
    if is_executable(dh) {
        let st = Command::new(dh).status();
        match st {
            Ok(s) if s.success() => {}
            _ => return 1,
        }
    } else if !Path::new("debian/control").is_file() {
        println!("Couldn't find debian/control!");
        return 1;
    }

    // DEB_PATCHES resolution.
    let deb_patches_env = env::var("DEB_PATCHES").unwrap_or_default();
    let deb_patches = if deb_patches_env.is_empty() || !Path::new(&deb_patches_env).is_dir() {
        if Path::new("debian/patches").is_dir() {
            "debian/patches".to_string()
        } else {
            "debian".to_string()
        }
    } else {
        readlink_f(&deb_patches_env)
    };

    println!("Patches will be extracted under {}/", deb_patches);

    let (files, pipe_status) = extract_files(&diffgz);
    if pipe_status != 0 {
        println!(
            "{} doesn't contain any patch outside debian/",
            basename(&diffgz)
        );
    }

    for file in files {
        if file.is_empty() {
            continue;
        }
        print!("Extracting {}...", file);
        let _ = io::stdout().flush();
        // $DEB_PATCHES/$(echo "$file" | sed 's#/#___#g').patch
        let new_name = format!("{}/{}.patch", deb_patches, file.replace('/', "___"));
        let rc = run_filterdiff(&diffgz, &file, Path::new(&new_name));
        if rc != 0 {
            // set -e: pipeline failure aborts before `echo done`.
            return rc;
        }
        println!("done");
    }

    0
}
