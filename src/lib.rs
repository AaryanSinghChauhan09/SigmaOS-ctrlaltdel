// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-ctrlaltdel engine — a faithful port of util-linux 2.41.3
//! `sys-utils/ctrlaltdel.c`.
//!
//! Reads `/proc/sys/kernel/ctrl-alt-del` via the same
//! `ul_path_read_u64` semantics (`fopen` + `fscanf("%"SCNu64)`), and
//! sets the CAD function through the `reboot(2)` CAD magic values.

#![warn(missing_docs)]

use std::sync::OnceLock;

static PROG: OnceLock<String> = OnceLock::new();

/// Set the program name used in diagnostics (basename of argv[0],
/// matching `program_invocation_short_name`).
pub fn set_prog(name: &str) {
    let _ = PROG.set(name.to_string());
}

fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("ctrlaltdel")
}

/// Path read by `get_cad` (`_PATH_PROC_CTRL_ALT_DEL`).
pub const PROC_CTRL_ALT_DEL: &str = "/proc/sys/kernel/ctrl-alt-del";

/// `LINUX_REBOOT_CMD_CAD_ON`.
pub const CAD_ON: u32 = 0x89ABCDEF;
/// `LINUX_REBOOT_CMD_CAD_OFF`.
pub const CAD_OFF: u32 = 0x00000000;

/// `warnx`: `<prog>: <msg>` (no errno suffix).
pub fn warnx(msg: &str) {
    eprintln!("{}: {}", prog(), msg);
}

/// `warn`: `<prog>: <msg>: <strerror(errno)>`.
pub fn warn_errno(msg: &str, errno: i32) {
    eprintln!("{}: {}: {}", prog(), msg, errno_str(errno));
}

/// `err`: `<prog>: <msg>: <strerror(errno)>` then exit `code`.
pub fn err_errno(code: i32, msg: &str, errno: i32) -> ! {
    warn_errno(msg, errno);
    std::process::exit(code);
}

/// `strerror(3)` text.
pub fn errno_str(e: i32) -> String {
    // SAFETY: strerror returns a pointer to a static/thread-local
    // buffer; contents are copied out immediately.
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            String::new()
        } else {
            std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

fn errno_now() -> i32 {
    // SAFETY: thread-local errno.
    unsafe { *libc::__errno_location() }
}

/// C-locale `isspace` as used by `fscanf`.
fn is_space_c(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// `strtoull` semantics for the `%llu` conversion inside `fscanf`:
/// skips leading whitespace, accepts an optional sign, wraps/negates
/// modulo 2^64 on overflow input digits is *not* how strtoull works —
/// it saturates to ULLONG_MAX with ERANGE (errno ignored by scanf).
/// Returns `None` when no digits were consumed (scanf returns != 1).
fn scan_u64(buf: &[u8]) -> Option<u64> {
    let mut i = 0;
    while i < buf.len() && is_space_c(buf[i]) {
        i += 1;
    }
    let mut neg = false;
    if i < buf.len() && (buf[i] == b'+' || buf[i] == b'-') {
        neg = buf[i] == b'-';
        i += 1;
    }
    let mut val: u64 = 0;
    let mut digits = false;
    let mut overflow = false;
    while i < buf.len() && buf[i].is_ascii_digit() {
        digits = true;
        let d = (buf[i] - b'0') as u64;
        // strtoull accumulates with overflow check -> ULLONG_MAX.
        let (v1, o1) = val.overflowing_mul(10);
        let (v2, o2) = v1.overflowing_add(d);
        if o1 || o2 {
            overflow = true;
        } else {
            val = v2;
        }
        i += 1;
    }
    if !digits {
        return None;
    }
    if overflow {
        return Some(u64::MAX);
    }
    Some(if neg { val.wrapping_neg() } else { val })
}

/// `ul_path_read_u64(NULL, &val, path)`.
///
/// Returns `Ok(value)` on a successful `%llu` scan, `Err(errno)` on
/// fopen failure or a non-matching scan (the C code collapses both to
/// -1 and `err()` then reports whatever errno is current — for the
/// scan-mismatch case errno is typically 0, matching `Success`).
pub fn ul_path_read_u64(path: &str) -> Result<u64, i32> {
    let cpath = match std::ffi::CString::new(path) {
        Ok(c) => c,
        Err(_) => return Err(libc::EINVAL),
    };
    // fopen(path, "r" UL_CLOEXECSTR) — CLOEXEC does not affect errno.
    // SAFETY: plain libc fopen.
    let f = unsafe { libc::fopen(cpath.as_ptr(), c"r".as_ptr()) };
    if f.is_null() {
        return Err(errno_now());
    }
    // Read the whole stream like vfscanf would see it (fscanf reads
    // incrementally but only the first conversion matters).
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        // SAFETY: fread into a sized buffer on a valid FILE*.
        let n = unsafe { libc::fread(chunk.as_mut_ptr() as *mut _, 1, chunk.len(), f) };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > 1 << 20 {
            break;
        }
    }
    // SAFETY: plain libc fclose.
    unsafe {
        libc::fclose(f);
    }
    match scan_u64(&buf) {
        Some(v) => Ok(v),
        None => Err(0), // fscanf != 1 → -1; errno left as-is (0 here)
    }
}

extern "C" {
    /// The real glibc `stdout` global (libc crate lacks it here).
    static stdout: *mut libc::FILE;
}

/// Write a string to libc stdout (`fputs`).
pub fn fputs_stdout(s: &str) {
    if let Ok(c) = std::ffi::CString::new(s) {
        // SAFETY: stdout is a valid FILE* for the process lifetime.
        unsafe {
            libc::fputs(c.as_ptr(), stdout);
        }
    }
}

/// Flush stdout; `Err(errno)` on pending write error (`close_stdout`).
pub fn flush_stdout() -> Result<(), i32> {
    // SAFETY: stdout is a valid FILE* for the process lifetime.
    unsafe {
        libc::fflush(stdout);
        if libc::ferror(stdout) != 0 {
            return Err(errno_now());
        }
    }
    Ok(())
}

/// `close_stdout_atexit` behaviour: on write error print
/// `<prog>: write error: <strerror>` and exit 1.
pub fn close_stdout_or_exit() -> ! {
    if let Err(e) = flush_stdout() {
        err_errno(1, "write error", e);
    }
    std::process::exit(0);
}

/// `get_cad()` — print the current CAD function.
/// Returns the process exit code.
pub fn get_cad() -> i32 {
    match ul_path_read_u64(PROC_CTRL_ALT_DEL) {
        Err(e) => {
            // err(EXIT_FAILURE, "cannot read %s") — errno may be 0
            // (scanf mismatch), which prints ": Success" like C.
            warn_errno(&format!("cannot read {}", PROC_CTRL_ALT_DEL), e);
            1
        }
        Ok(0) => {
            fputs_stdout("soft\n");
            0
        }
        Ok(1) => {
            fputs_stdout("hard\n");
            0
        }
        Ok(val) => {
            // printf("%s hard\n", _("implicit"))
            fputs_stdout("implicit hard\n");
            warnx(&format!("unexpected value in {}: {val}", PROC_CTRL_ALT_DEL));
            1
        }
    }
}

/// `reboot(2)` wrapper — `cmd` is the raw u32 magic (CAD_ON/CAD_OFF).
/// Returns `Err(errno)` on failure.
pub fn reboot_cmd(cmd: u32) -> Result<(), i32> {
    // SAFETY: reboot(2) with a CAD magic value; the kernel validates
    // privileges and returns EPERM for unprivileged callers.
    let rc = unsafe { libc::reboot(cmd as libc::c_int) };
    if rc < 0 {
        Err(errno_now())
    } else {
        Ok(())
    }
}

/// `set_cad(arg)` — set the CAD function. Returns the exit code.
pub fn set_cad(arg: &[u8]) -> i32 {
    let cmd = if arg == b"hard" {
        CAD_ON
    } else if arg == b"soft" {
        CAD_OFF
    } else {
        warnx(&format!(
            "unknown argument: {}",
            String::from_utf8_lossy(arg)
        ));
        return 1;
    };
    match reboot_cmd(cmd) {
        Ok(()) => 0,
        Err(e) => {
            warn_errno("reboot", e);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_u64_basic() {
        assert_eq!(scan_u64(b"0\n"), Some(0));
        assert_eq!(scan_u64(b"1\n"), Some(1));
        assert_eq!(scan_u64(b"  42  "), Some(42));
        assert_eq!(scan_u64(b"+7"), Some(7));
        assert_eq!(scan_u64(b"-1"), Some(u64::MAX));
        assert_eq!(scan_u64(b"18446744073709551616"), Some(u64::MAX));
        assert_eq!(scan_u64(b"abc"), None);
        assert_eq!(scan_u64(b""), None);
        assert_eq!(scan_u64(b"12x"), Some(12));
    }

    #[test]
    fn cad_constants() {
        assert_eq!(CAD_ON, 0x89ABCDEF);
        assert_eq!(CAD_OFF, 0);
    }

    #[test]
    fn set_cad_unknown_arg() {
        // warnx path returns 1 without calling reboot
        assert_eq!(set_cad(b"bogus"), 1);
    }
}
