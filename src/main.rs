// SPDX-License-Identifier: GPL-3.0-or-later
//! ctrlaltdel — set the function of the Ctrl-Alt-Del combination.
//! Port of util-linux `sys-utils/ctrlaltdel.c` (v2.41.3).

#![forbid(unsafe_code)]

use sigmaos_ctrlaltdel as cad;
use std::env;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("ctrlaltdel")
}
fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("ctrlaltdel")
}

const USAGE: &str = "\nUsage:\n ctrlaltdel hard|soft\n\nSet the function of the Ctrl-Alt-Del combination.\n\nOptions:\n -h, --help     display this help\n -V, --version  display version\n\nFor more details see ctrlaltdel(8).\n";

const VERSION: &str = "ctrlaltdel from util-linux 2.41.3\n";

fn usage() -> ! {
    cad::fputs_stdout(USAGE);
    cad::close_stdout_or_exit();
}

fn version() -> ! {
    cad::fputs_stdout(VERSION);
    cad::close_stdout_or_exit();
}

/// `errtryhelp`: diagnostic (raw argv[0] for getopt errors) + Try-line.
fn gopt_err(msg: &str) -> ! {
    eprintln!("{}: {}", argv0_raw(), msg);
    eprintln!("Try '{} --help' for more information.", prog());
    exit(1);
}

/// Long option table in declaration order: name → short char.
const LONGOPTS: &[(&str, u8)] = &[("version", b'V'), ("help", b'h')];

/// Resolve one long-option element (`--name` or `--name=value`).
/// Every outcome exits (matching the C switch).
fn long_opt(b: &[u8]) {
    let body = &b[2..];
    let eq = body.iter().position(|&c| c == b'=');
    let (name, attached) = match eq {
        Some(p) => (&body[..p], true),
        None => (body, false),
    };
    let mut cands: Vec<&'static str> = Vec::new();
    for (lname, _) in LONGOPTS {
        if lname.as_bytes().starts_with(name) {
            cands.push(*lname);
        }
    }
    let elem_str = String::from_utf8_lossy(b);
    let chosen = if cands.len() == 1 {
        cands[0]
    } else if cands.iter().any(|l| l.as_bytes() == name) {
        *cands.iter().find(|l| l.as_bytes() == name).unwrap()
    } else if cands.is_empty() {
        gopt_err(&format!("unrecognized option '{elem_str}'"));
    } else {
        let list: String = cands.iter().map(|c| format!(" '--{c}'")).collect();
        gopt_err(&format!(
            "option '{elem_str}' is ambiguous; possibilities:{list}"
        ));
    };
    let (_, ch) = *LONGOPTS.iter().find(|(l, _)| *l == chosen).unwrap();
    if attached {
        gopt_err(&format!("option '--{chosen}' doesn't allow an argument"));
    }
    match ch {
        b'V' => version(),
        _ => usage(),
    }
}

/// Scan arguments like `getopt_long(argc, argv, "Vh", ...)`.
///
/// Every option outcome exits inside the C switch, so only the first
/// option-like element matters.  Returns the bytes that will sit at
/// `argv[1]` after getopt's permutation when the loop finishes
/// without exiting — i.e. what `set_cad(argv[1])` sees.
fn permuted_argv1(args: &[Vec<u8>], posix: bool) -> Option<Vec<u8>> {
    let mut boundary = false;
    let mut first_operand: Option<Vec<u8>> = None;
    let mut saw_boundary = false;
    for a in args {
        let b = a.as_slice();
        let is_opt = b.len() > 1 && b[0] == b'-';
        if boundary || !is_opt {
            if !boundary {
                // first non-option element
                if posix {
                    // getopt stops here; argv is untouched, so argv[1]
                    // is simply this element (or "--" handled below).
                    return Some(a.clone());
                }
                if first_operand.is_none() {
                    first_operand = Some(a.clone());
                }
            } else if first_operand.is_none() {
                first_operand = Some(a.clone());
            }
            continue;
        }
        if b == b"--" {
            boundary = true;
            saw_boundary = true;
            continue;
        }
        // an option element — it always exits, never returns here
        if b[1] == b'-' {
            long_opt(b);
        } else {
            // short cluster: only 'V' and 'h' exist; first char decides
            match b[1] {
                b'V' => version(),
                b'h' => usage(),
                c => {
                    let mut bytes = format!("{}: invalid option -- '", argv0_raw()).into_bytes();
                    bytes.push(c);
                    bytes.extend_from_slice(b"'\n");
                    use std::io::Write;
                    let _ = std::io::stderr().write_all(&bytes);
                    eprintln!("Try '{} --help' for more information.", prog());
                    exit(1);
                }
            }
        }
    }
    if posix {
        // getopt stopped at the first non-option; "--" stays put.
        // If we get here with posix, the loop either hit a non-option
        // (returned above) or consumed everything — argv[1] is "--"
        // when the first arg was "--", else unreachable for operands.
        return args.first().cloned().or_else(|| {
            if saw_boundary {
                Some(b"--".to_vec())
            } else {
                None
            }
        });
    }
    // Permuted order: option-zone (only "--" elements survive, since
    // every real option exits) precedes operands.
    if saw_boundary {
        Some(b"--".to_vec())
    } else {
        first_operand
    }
}

fn main() {
    let raw0 = env::args_os()
        .next()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "ctrlaltdel".to_string());
    let _ = ARGV0.set(raw0);
    let base = std::path::Path::new(argv0_raw())
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "ctrlaltdel".to_string());
    let _ = PROG.set(base);
    cad::set_prog(prog());

    let args: Vec<Vec<u8>> = env::args_os()
        .skip(1)
        .map(|a| a.as_bytes().to_vec())
        .collect();

    // argc == 1 + args.len(); argc < 2 means no arguments at all.
    let ret = if args.is_empty() {
        cad::get_cad()
    } else {
        let posix = env::var_os("POSIXLY_CORRECT").is_some();
        match permuted_argv1(&args, posix) {
            Some(a1) => cad::set_cad(&a1),
            None => cad::get_cad(),
        }
    };

    if let Err(e) = cad::flush_stdout() {
        cad::err_errno(1, "write error", e);
    }
    exit(ret);
}
