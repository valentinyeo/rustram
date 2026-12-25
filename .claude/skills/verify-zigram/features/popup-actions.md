# Popup Tabs & Safe Actions

## Sub-features
- Tabs for All, User Apps, and System processes; click hit-testing resolves through `visible_indices()`
- Critical Windows processes (`csrss.exe`, `lsass.exe`, `svchost.exe`, `explorer.exe`, `dwm.exe`, etc.) cannot be killed
- `[?]` lookup opens percent-encoded Google search URL; `[X]` prompts confirmation before terminating

## How to get to it (user POV)
Click All / Apps / System tabs, click a row to expand or focus its window, click `[?]` to search, or `[X]` to terminate non-critical processes.

## Driving it with verify.py
`zigram --self-test` verifies tab filtering, critical-process protection, and lookup URL percent-encoding.

## Gotchas
- Fixes the Zig original's tab-filtering click mismatch by mapping every visible row index through `PopupModel::visible_indices()`.
