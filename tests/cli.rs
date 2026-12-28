// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-ctrlaltdel.

use std::process::{Command, Output};

fn bin() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sigmaos-ctrlaltdel"));
    c.env_clear().env("PATH", "/usr/bin:/bin");
    c
}

fn run(args: &[&str]) -> Output {
    bin().args(args).output().expect("spawn ctrlaltdel")
}

#[test]
fn no_args_reads_proc() {
    // /proc/sys/kernel/ctrl-alt-del is 0 or 1 on Linux hosts
    let out = run(&[]);
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s == "soft\n" || s == "hard\n" || s == "implicit hard\n");
    assert!(out.status.success() || out.status.code() == Some(1));
}

#[test]
fn hard_and_soft_attempt_reboot() {
    for arg in ["hard", "soft"] {
        let out = run(&[arg]);
        // unprivileged: EPERM from reboot(2); root: success
        if out.status.success() {
            continue;
        }
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("reboot:"), "{arg}: {err}");
        assert_eq!(out.status.code(), Some(1));
    }
}

#[test]
fn unknown_argument_fails() {
    let out = run(&["bogus"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown argument: bogus"));
}

#[test]
fn extra_operands_ignored() {
    // only argv[1] matters
    let out = run(&["bogus", "hard", "soft"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown argument: bogus"));
}

#[test]
fn help_and_version() {
    for flag in ["--help", "-h", "--version", "-V"] {
        let out = run(&[flag]);
        assert!(out.status.success(), "{flag}");
    }
    let v = run(&["--version"]);
    assert!(String::from_utf8_lossy(&v.stdout).contains("ctrlaltdel"));
}

#[test]
fn invalid_option_fails() {
    let out = run(&["-x"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid option"));
}

#[test]
fn dashdash_operand() {
    // "--" permutes to argv[1] -> unknown argument: --
    let out = run(&["--", "hard"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown argument: --"));
}
