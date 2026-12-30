---
name: formal-verify-zigram
description: Property-based and exhaustive formal verification for zigram-rs process grouping memory/PID conservation, critical process protection, popup tab/expand bounds, and power-aware timer scheduling.
---

# Formal Verification for zigram-rs

## Covered Properties

1. **Critical process protection (`src/core/grouping.rs`):** Every core Windows system process is always marked critical (case-insensitively) and never killable.
2. **Memory & PID conservation (`group_processes`):** Across 512 generated process trees (including parent-child hierarchies), total working-set bytes and process counts are conserved exactly across both group totals and sub-process lists, and groups are strictly sorted descending by memory.
3. **Popup tab & expansion bounds (`src/core/popup_model.rs`):** Across arbitrary sequences of tab switches and row expansions, `visible_indices()` never exceeds `MAX_ROWS`, every visible item matches the active tab category, and `expanded_row` is always in bounds.
4. **Power-aware polling (`src/core/memory.rs`):** Exhaustive check across all 8 states of `(display_off, popup_visible, on_battery)` proves `display_off == true` always halts timers (`None`).
5. **Memory percentage & lookup URL safety (`MemoryStatus::percent`, `build_lookup_url`):** Percentage is always `0..=100` without overflow, and lookup URLs contain strictly safe encoded query bytes.

## Tool & Scope

- **Tool:** Rust `proptest` (512 random cases per property) + exhaustive 8-state table verification on compiled Rust domain code (`tests/formal_invariants.rs`).
- **Bounds & Exclusions:** Bounded to up to 30 processes and 25 UI actions per trace. Does not model Windows kernel `TerminateProcess` permission checks.

## How to Run

On GitHub Actions (never on shared VPS hosts):

```sh
cargo test --test formal_invariants
python3 .claude/skills/formal-verify-zigram/scripts/check-mutation.py
```

## Mutation Proof

`check-mutation.py` runs `cargo test --test formal_invariants --features break-invariant`, which disables `is_critical`, proves the formal verifier FAILS immediately, and confirms the real build PASSES.

## Coverage Record

- Files: `src/core/grouping.rs`, `src/core/memory.rs`, `src/core/popup_model.rs`
- Sync status: audited for v0.3.3 after adding dedicated FarmVille cluster (Farmville Two, farmville2-desktop, Farm2Launch, FarmVille2UpdateService, ZyngaUpdateService + child tree folding, clippy/fmt clean)
