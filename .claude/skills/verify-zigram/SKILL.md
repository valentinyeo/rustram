---
name: verify-zigram
description: Drive the compiled zigram binary through doctor, self-test, and Windows live RAM snapshot checks, verifying EcoQoS, SetCoalescableTimer, and critical-process protection.
---

# Verify zigram-rs

## Launch

Build the release binary on GitHub Actions (`ubuntu-latest` or `windows-latest`):

```sh
cargo build --release
```

Do not build locally on shared VPS hosts.

## Doctor

```sh
target/release/zigram --doctor
```

Expected: exit code `0`, stdout containing `ok version=` and `platform=`.

## Drive

Run the bundled end-to-end verification harness:

```sh
python3 .claude/skills/verify-zigram/scripts/verify.py --bin target/release/zigram --evidence-dir verify-evidence
```

The harness executes `--version`, `--help`, `--doctor`, `--self-test` (proving process grouping, critical-process guard, tab filtering, display-off timer kill, and lookup URL percent-encoding), runs `--snapshot` on Windows against real OS memory and processes, and statically verifies EcoQoS, `SetCoalescableTimer`, and power notification wiring.

## Evidence

Proof transcript is saved to `verify-evidence/verify-report.txt` and uploaded as CI artifacts (`verify-evidence-linux`, `verify-evidence-windows`).

## Cleanup

Verification runs read-only against OS memory APIs without mutating system state; remove `verify-evidence/` after archiving.

## Helpers

- `.claude/skills/verify-zigram/scripts/verify.py`
- `.claude/skills/verify-zigram/features/README.md`
