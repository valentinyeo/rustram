---
name: verify-zigram
description: End-to-end verification of the compiled zigram binary, process grouping invariants, critical process safety, power-aware timer schedule, and Windows live snapshot output.
---

# Verify zigram-rs

Run on GitHub Actions free runners (never on shared VPS hosts):

```sh
python3 .claude/skills/verify-zigram/scripts/verify.py --bin target/release/zigram
```

## Features

- [Tray & Power Management](features/tray-and-power.md)
- [Process Grouping & Folding](features/process-grouping.md)
- [Popup Tabs & Safe Actions](features/popup-actions.md)
