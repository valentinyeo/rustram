#!/usr/bin/env python3
"""End-to-end verification for zigram-rs compiled binaries."""
import argparse
import os
import pathlib
import platform
import subprocess
import sys


def run_cmd(cmd: list[str]) -> subprocess.CompletedProcess:
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"Command failed ({proc.returncode}): {' '.join(cmd)}\n"
            f"STDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    return proc


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", required=True, help="Path to compiled zigram binary")
    parser.add_argument("--evidence-dir", default="verify-evidence")
    args = parser.parse_args()

    bin_path = pathlib.Path(args.bin)
    if not bin_path.exists():
        raise SystemExit(f"Missing binary: {bin_path}")

    evidence = pathlib.Path(args.evidence_dir)
    evidence.mkdir(parents=True, exist_ok=True)
    log_lines: list[str] = []

    for flag in ["--version", "--help", "--doctor", "--self-test"]:
        res = run_cmd([str(bin_path), flag])
        out = res.stdout.strip()
        log_lines.append(f"$ rustram {flag}\n{out}\n")
        if flag == "--self-test" and "self-test ok" not in out:
            raise RuntimeError(f"Unexpected --self-test output: {out}")

    if platform.system() == "Windows":
        res = run_cmd([str(bin_path), "--snapshot"])
        out = res.stdout.strip()
        log_lines.append(f"$ rustram --snapshot\n{out}\n")
        if "RAM:" not in out or "groups=" not in out:
            raise RuntimeError(f"Unexpected --snapshot output: {out}")

    # Static check: EcoQoS + SetCoalescableTimer + DisplayOff must remain wired
    main_src = pathlib.Path("src/main.rs").read_text(encoding="utf-8")
    for required in [
        "SetProcessInformation",
        "SetCoalescableTimer",
        "GUID_CONSOLE_DISPLAY_STATE",
        "GUID_ACDC_POWER_SOURCE",
        "is_critical",
    ]:
        if required not in main_src:
            raise RuntimeError(f"Missing required power/safety wiring in src/main.rs: {required}")
    log_lines.append("Static check: EcoQoS, SetCoalescableTimer, power notifications, and critical-process guard present.\n")

    report = evidence / "verify-report.txt"
    report.write_text("\n".join(log_lines), encoding="utf-8")
    print(f"PASS verify-zigram ({platform.system()}): wrote {report}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
