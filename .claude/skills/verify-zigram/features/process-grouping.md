# Process Grouping & Folding

## Sub-features
- Groups browsers (including Ladybird), dev tools, Valentin Apps (including gg-mini, rustdictate, and ruststart), T3 Code, FarmVille (Farmville Two, farmville2-desktop, Farm2Launch, FarmVille2UpdateService, ZyngaUpdateService + children), Lenovo System, Service Host, and parent-child trees for Multiprompt, Antigravity, Multibot, T3 Code, FarmVille, Ladybird, and Codex
- Folds duplicate child exe names inside Multiprompt/Antigravity/Multibot/T3 Code/FarmVille/Ladybird while keeping own processes unfolded on top (audited for v0.3.4)
- Memory conservation: sum of group memory equals sum of raw process working sets

## How to get to it (user POV)
Left-click the tray icon to inspect grouped top memory consumers, and click a grouped row to expand sub-processes.

## Driving it with verify.py
`zigram --self-test` and `tests/formal_invariants.rs` prove memory conservation, PID conservation, and descending sort across 512 random process trees.

## Gotchas
- Parent-child cycles in synthetic snapshots are bounded at 32 hops to prevent infinite loops.
