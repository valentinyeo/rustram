# Tray & Power Management

## Sub-features
- Color-coded RAM percentage badge icon (green <70%, yellow 70-84%, red >=85%)
- EcoQoS (`ProcessPowerThrottling`) enabled on startup
- `SetCoalescableTimer` with 3s (popup open), 15s (AC hidden), 60s (battery hidden), and timer kill on display off

## How to get to it (user POV)
Launch `zigram.exe` — icon sits in the Windows tray with live percentage and RAM GB tooltip.

## Driving it with verify.py
`zigram --self-test` verifies `PollSchedule::resolve` and `MemoryStatus::percent`; on Windows `zigram --snapshot` queries real `GlobalMemoryStatusEx` and live processes.

## Gotchas
- Display-off notifications come via `WM_POWERBROADCAST` + `GUID_CONSOLE_DISPLAY_STATE`.
