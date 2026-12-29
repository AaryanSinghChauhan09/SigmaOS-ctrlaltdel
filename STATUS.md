# STATUS — SigmaOS-SigmaOS-ctrlaltdel

- **State**: implemented, oracle-verified (util-linux 2.41.3).
- **Differential**: 43/43 invocations byte-identical (stdout+stderr+rc)
  plus `/dev/full` write-error cases for both output paths.
- **Notable fidelity details**:
  - `set_cad` uses `argv[1]` *after* getopt permutation — any `--`
    element lands at `argv[1]` (`ctrlaltdel hard -- soft` →
    `unknown argument: --`), and extra operands are ignored.
  - `POSIXLY_CORRECT` stops getopt at the first operand, so
    `ctrlaltdel hard -V` reboots instead of printing the version.
  - `ul_path_read_u64` = `fopen` + `fscanf("%"SCNu64)` — sign accepted,
    overflow saturates to ULLONG_MAX, mismatch reports errno 0
    (`: Success`).
  - Output routed through libc stdio so `close_stdout` write-error
    parity holds (`/dev/full` → `write error: No space left...` rc1).
