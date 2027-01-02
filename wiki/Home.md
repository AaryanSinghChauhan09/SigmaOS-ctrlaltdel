# SigmaOS-ctrlaltdel

Set the function of the Ctrl-Alt-Del combination (util-linux ctrlaltdel port)

**Status:** implemented · GPL-3.0-or-later

## Component Contract

- **Provides:** `ctrlaltdel`
- **Depends on:** none declared

## Overview

`ctrlaltdel` — set the function of the Ctrl-Alt-Del combination.
Faithful port of util-linux `sys-utils/ctrlaltdel.c` (v2.41.3).

## Usage

```
ctrlaltdel hard|soft
```

With no argument, prints the current setting read from
`/proc/sys/kernel/ctrl-alt-del` (`soft` for 0, `hard` for 1,
`implicit hard` plus a warning for anything else).

With `hard` or `soft`, issues the `reboot(2)` CAD magic
(`LINUX_REBOOT_CMD_CAD_ON` / `CAD_OFF`); requires `CAP_SYS_BOOT`.

## Fidelity

Byte-identical vs the reference implementation, verified by a
differential harness covering the proc read, reboot EPERM path,
unknown-argument handling, `argv[1]` post-getopt-permutation
semantics (including the `--` quirk and `POSIXLY_CORRECT`), all
getopt diagnostics, and `/dev/full` write-error handling.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-ctrlaltdel)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
