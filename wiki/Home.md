# SigmaOS-ctrlaltdel

ctrlaltdel(8)-compatible Ctrl-Alt-Del function control: /proc/sys/kernel/ctrl-alt-del read via ul_path_read_u64 fscanf semantics, reboot(2) CAD magic, argv[1] post-permutation + POSIXLY_CORRECT getopt handling, libc-stdio write-error parity (util-linux ctrlaltdel port)

## Overview

`SigmaOS-ctrlaltdel` — ctrlaltdel(8)-compatible Ctrl-Alt-Del function control: /proc/sys/kernel/ctrl-alt-del read via ul_path_read_u64 fscanf semantics, reboot(2) CAD magic, argv[1] post-permutation + POSIXLY_CORRECT getopt handling, libc-stdio write-error parity (util-linux ctrlaltdel port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
