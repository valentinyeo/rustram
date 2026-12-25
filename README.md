# rustram

A lightweight, power-aware Windows system tray RAM and grouped process monitor rewritten in Rust from [zigram](https://github.com/valentinyeo/zigram).

## Highlights

- **Color-coded tray badge**: live RAM percentage icon (green `<70%`, yellow `70-84%`, red `>=85%`) and GB usage tooltip.
- **Smart process grouping & tree folding**: groups browsers, developer tools, Valentin Apps, Lenovo System, Service Host, and parent-child hierarchies (Multiprompt, Antigravity, Multibot, Codex) while folding duplicate child processes.
- **Power-aware by design**: EcoQoS (`ProcessPowerThrottling`), `SetCoalescableTimer` (3s popup open, 15s AC hidden, 60s battery hidden), and full timer suspension when the display turns off.
- **Safer UX over Zig original**:
  - Fixes tab-filtering click mismatch by resolving clicks through `PopupModel::visible_indices()`.
  - Percent-encodes `[?]` lookup queries safely.
  - Protects critical Windows system processes from termination.
  - Adds `--snapshot`, `--doctor`, and `--self-test` CLI modes.

## Usage

Download `rustram-windows-x64.exe` from [Releases](https://github.com/valentinyeo/rustram/releases).

```powershell
rustram.exe              # Run system tray monitor
rustram.exe --snapshot   # Print live RAM summary + top 10 groups
rustram.exe --self-test  # Run built-in invariant self-test
rustram.exe --doctor     # Print version and platform diagnostics
```

## Verification

- End-to-end verification skill: `.claude/skills/verify-zigram/`
- Formal property-based + exhaustive verification skill: `.claude/skills/formal-verify-zigram/`
- All builds, clippy checks, formal invariants, mutation proofs, and Windows native verification run on GitHub Actions free runners.
