use proptest::prelude::*;

use zigram_rs::core::grouping::{group_processes, is_critical, ProcessCategory, RawProcess};
use zigram_rs::core::memory::{build_lookup_url, MemoryStatus, PollSchedule};
use zigram_rs::core::popup_model::{FilterTab, PopupModel, MAX_ROWS};

fn arb_exe() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("msedge.exe".to_string()),
        Just("chrome.exe".to_string()),
        Just("svchost.exe".to_string()),
        Just("csrss.exe".to_string()),
        Just("explorer.exe".to_string()),
        Just("lightboard.exe".to_string()),
        Just("zigram.exe".to_string()),
        Just("multibot.exe".to_string()),
        Just("multiprompt.exe".to_string()),
        Just("Antigravity.exe".to_string()),
        Just("codex.exe".to_string()),
        Just("node.exe".to_string()),
        Just("ssh.exe".to_string()),
        Just("conhost.exe".to_string()),
        Just("custom_app.exe".to_string()),
    ]
}

fn arb_raw_list() -> impl Strategy<Value = Vec<RawProcess>> {
    prop::collection::vec((arb_exe(), 0u64..500_000_000u64, 0usize..8usize), 0..30).prop_map(|v| {
        v.into_iter()
            .enumerate()
            .map(|(idx, (exe, mem, p_off))| {
                let pid = (idx as u32) + 1;
                let parent_pid = if idx == 0 || p_off == 0 {
                    0
                } else {
                    ((idx - 1) % idx) as u32 + 1
                };
                RawProcess {
                    pid,
                    parent_pid,
                    exe_name: exe,
                    working_set_bytes: mem,
                }
            })
            .collect()
    })
}

#[test]
fn critical_processes_are_always_protected() {
    for exe in [
        "csrss.exe",
        "CSRSS.EXE",
        "wininit.exe",
        "services.exe",
        "lsass.exe",
        "svchost.exe",
        "explorer.exe",
        "dwm.exe",
        "smss.exe",
        "winlogon.exe",
        "System",
        "Registry",
        "fontdrvhost.exe",
        "RuntimeBroker.exe",
    ] {
        assert!(
            is_critical(exe),
            "critical process {exe} MUST remain protected"
        );
    }
    assert!(!is_critical("notepad.exe"));
    assert!(!is_critical("msedge.exe"));
}

#[test]
fn poll_schedule_exhaustive_display_off_halts_timers() {
    for display_off in [false, true] {
        for popup_visible in [false, true] {
            for on_battery in [false, true] {
                let s = PollSchedule::resolve(display_off, popup_visible, on_battery);
                if display_off {
                    assert_eq!(s, PollSchedule::DisplayOff);
                    assert_eq!(s.interval_ms(), None);
                } else if popup_visible {
                    assert_eq!(s, PollSchedule::PopupVisible);
                    assert_eq!(s.interval_ms(), Some((3_000, None)));
                } else if on_battery {
                    assert_eq!(s, PollSchedule::HiddenBattery);
                    assert_eq!(s.interval_ms(), Some((60_000, Some(2_000))));
                } else {
                    assert_eq!(s, PollSchedule::HiddenAc);
                    assert_eq!(s.interval_ms(), Some((15_000, Some(2_000))));
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn grouping_conserves_memory_and_pids_and_sorts_descending(raw in arb_raw_list()) {
        let total_in: u64 = raw.iter().map(|p| p.working_set_bytes).sum();
        let groups = group_processes(&raw);

        let total_out: u64 = groups.iter().map(|g| g.working_set_bytes).sum();
        let count_out: u32 = groups.iter().map(|g| g.process_count).sum();
        prop_assert_eq!(total_in, total_out);
        prop_assert_eq!(raw.len() as u32, count_out);

        for pair in groups.windows(2) {
            prop_assert!(pair[0].working_set_bytes >= pair[1].working_set_bytes);
        }

        for g in &groups {
            let sub_sum: u64 = g.sub_procs.iter().map(|s| s.working_set_bytes).sum();
            let sub_pids: usize = g.sub_procs.iter().map(|s| s.pid_list().len()).sum();
            prop_assert_eq!(sub_sum, g.working_set_bytes);
            prop_assert_eq!(sub_pids as u32, g.process_count);
        }
    }

    #[test]
    fn popup_model_tab_filtering_and_expand_bounds(
        raw in arb_raw_list(),
        ops in prop::collection::vec(0u8..6u8, 1..25),
    ) {
        let groups = group_processes(&raw);
        let mut model = PopupModel::default();
        model.update_groups(groups);

        for op in ops {
            match op {
                0 => model.set_tab(FilterTab::All),
                1 => model.set_tab(FilterTab::UserApp),
                2 => model.set_tab(FilterTab::System),
                3 => model.toggle_expand(0),
                4 => model.toggle_expand(1),
                _ => model.toggle_expand(MAX_ROWS + 3),
            }
            let vis = model.visible_indices();
            prop_assert!(vis.len() <= MAX_ROWS);
            for &idx in &vis {
                prop_assert!(idx < model.groups.len());
                match model.active_tab {
                    FilterTab::All => {}
                    FilterTab::UserApp => {
                        prop_assert_eq!(model.groups[idx].category, ProcessCategory::UserApp);
                    }
                    FilterTab::System => {
                        prop_assert_eq!(model.groups[idx].category, ProcessCategory::System);
                    }
                }
            }
            if let Some(exp) = model.expanded_row {
                prop_assert!(exp < vis.len());
            }
        }
    }

    #[test]
    fn memory_percent_bounded_and_url_safe(
        total in any::<u64>(),
        avail in any::<u64>(),
        name in ".{0,64}",
    ) {
        let ms = MemoryStatus { total_bytes: total, avail_bytes: avail };
        prop_assert!(ms.percent() <= 100);
        let url = build_lookup_url(&name);
        prop_assert!(url.starts_with("https://www.google.com/search?q=what+is+"));
        let query_part = &url["https://www.google.com/search?q=what+is+".len()..];
        prop_assert!(query_part.bytes().all(|b| b.is_ascii_graphic() && b != b'&' && b != b'#'));
    }
}
