use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessCategory {
    UserApp,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawProcess {
    pub pid: u32,
    pub parent_pid: u32,
    pub exe_name: String,
    pub working_set_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubProcess {
    pub pid: u32,
    pub pids: Vec<u32>,
    pub name: String,
    pub working_set_bytes: u64,
}

impl SubProcess {
    pub fn pid_list(&self) -> &[u32] {
        &self.pids
    }

    pub fn mem_mb(&self) -> u64 {
        self.working_set_bytes / (1024 * 1024)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessGroup {
    pub name: String,
    pub pid: u32,
    pub working_set_bytes: u64,
    pub process_count: u32,
    pub is_grouped: bool,
    pub is_critical: bool,
    pub category: ProcessCategory,
    pub sub_procs: Vec<SubProcess>,
}

impl ProcessGroup {
    pub fn working_set_mb(&self) -> u64 {
        self.working_set_bytes / (1024 * 1024)
    }
}

const FRIENDLY_NAMES: &[(&str, &str)] = &[
    ("msedge.exe", "Microsoft Edge"),
    ("msedgewebview2.exe", "Edge WebView2"),
    ("brave.exe", "Brave"),
    ("chrome.exe", "Google Chrome"),
    ("firefox.exe", "Firefox"),
    ("Teams.exe", "Microsoft Teams"),
    ("Code.exe", "VS Code"),
    ("Discord.exe", "Discord"),
    ("Spotify.exe", "Spotify"),
    ("slack.exe", "Slack"),
    ("Telegram.exe", "Telegram"),
    ("WhatsApp.exe", "WhatsApp"),
    ("claude.exe", "Claude"),
    ("codex.exe", "Codex"),
    ("Antigravity.exe", "Antigravity"),
    ("agy.exe", "Antigravity CLI"),
    ("language_server.exe", "Antigravity Language Server"),
    (
        "language_server_windows_x64.exe",
        "Antigravity Language Server",
    ),
    ("bun.exe", "Bun"),
    ("Beeper.exe", "Beeper"),
    ("Grok Bot.exe", "Grok Bot"),
    ("node.exe", "Node.js"),
    ("zigram.exe", "Zigram"),
    ("rustram.exe", "RustRAM"),
    ("rustboard.exe", "RustBoard"),
    ("rustswitch.exe", "RustSwitch"),
    ("rustwrite.exe", "RustWrite"),
    ("rusttodopanel.exe", "RustTodo Panel"),
    ("rustclock-tray.exe", "RustClock"),
    ("rustdictate.exe", "RustDictate"),
    ("ruststart.exe", "RustStart"),
    ("gg-mini.exe", "GG Mini"),
    ("gg-mini-rust.exe", "GG Mini"),
    ("gg-mini-dev.exe", "GG Mini (dev)"),
    ("T3 Code (Beta).exe", "T3 Code"),
    ("T3 Code.exe", "T3 Code"),
    ("t3code.exe", "T3 Code"),
    ("t3-resource-monitor.exe", "T3 Resource Monitor"),
    ("Farmville Two.exe", "FarmVille Two"),
    ("farmville2-desktop.exe", "FarmVille 2 Desktop"),
    ("Farm2Launch.exe", "FarmVille Launcher"),
    ("FarmVille2UpdateService.exe", "FarmVille Update Service"),
    ("ZyngaUpdateService.exe", "Zynga Update Service"),
    ("ladybird.exe", "Ladybird"),
    ("ladybird-hub.exe", "Ladybird Hub"),
    ("ladybird-gpu.exe", "Ladybird GPU"),
    ("ladybird-render.exe", "Ladybird Render"),
    ("ladybird-net.exe", "Ladybird Network"),
    ("svchost.exe", "Service Host"),
    ("1Password.exe", "1Password"),
    ("1Password-BrowserSupport.exe", "1Password Browser"),
    ("conhost.exe", "Console Host"),
    ("cmd.exe", "CMD"),
    ("bash.exe", "Bash"),
    ("powershell.exe", "PowerShell"),
    ("pwsh.exe", "PowerShell"),
    ("tposd.exe", "Lenovo OSD"),
    ("tphkload.exe", "Lenovo Hotkey"),
    ("TPFanControl.exe", "Lenovo Fan Control"),
    ("ibmpmsvc.exe", "Lenovo Power"),
    ("ITSPowerMode.exe", "Lenovo Power Mode"),
    ("PowerMgr.exe", "Lenovo Power Mgr"),
    ("EPDCtrl.exe", "Lenovo EPD"),
    ("EPDService.exe", "Lenovo EPD Service"),
    ("LITSSvc.exe", "Lenovo Thermal"),
    ("ProcessLasso.exe", "Process Lasso"),
    ("ProcessGovernor.exe", "Process Governor"),
    ("bitsumsessionagent.exe", "Bitsum Agent"),
    ("RtkAudUService64.exe", "Realtek Audio"),
    ("NVDisplay.Container.exe", "NVIDIA Display"),
    ("WindscribeService.exe", "Windscribe"),
    ("TeamViewer_Service.exe", "TeamViewer"),
    ("WUDFHost.exe", "WUDFHost"),
    ("WUDFCompanionHost.exe", "WUDF Companion"),
    ("Start11_64.exe", "Start11"),
    ("Start11Srv.exe", "Start11 Service"),
    ("go-dictate.exe", "GoDictate"),
    ("screencast2-go.exe", "Screencast2Go"),
    ("VPSManager.exe", "VPS Manager"),
    ("ai-rewrite-go.exe", "AI Rewrite Go"),
    ("lightboard.exe", "Lightboard"),
    ("multiclock-tray.exe", "MultiClock"),
    ("zig-notifications.exe", "Zig Notifications"),
    ("zigswitch.exe", "ZigSwitch"),
    ("zigwrite.exe", "ZigWrite"),
    ("todopanel.exe", "Todo Panel"),
    ("Messages.exe", "Messages"),
    ("multiprompt.exe", "Multiprompt"),
    ("multiprompt-telemetry.exe", "Multiprompt Telemetry"),
    ("zigshell.exe", "ZigShell"),
    ("postbox.exe", "Postbox"),
    ("postboxctl.exe", "Postbox CLI"),
    ("multibot.exe", "Multibot"),
    ("zigshell-dev.exe", "ZigShell (dev)"),
    ("zigswitch-dev.exe", "ZigSwitch (dev)"),
    ("zigram-dev.exe", "Zigram (dev)"),
    ("zig-notifications-dev.exe", "Zig Notifications (dev)"),
    ("multiclock-tray-dev.exe", "MultiClock (dev)"),
    ("go-dictate-dev.exe", "GoDictate (dev)"),
    ("lightboard-dev.exe", "Lightboard (dev)"),
    ("postbox-dev.exe", "Postbox (dev)"),
    ("multibot-dev.exe", "Multibot (dev)"),
];

const CRITICAL_PROCESSES: &[&str] = &[
    "csrss.exe",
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
];

const SYSTEM_EXES: &[&str] = &[
    "ShellHost.exe",
    "sihost.exe",
    "ctfmon.exe",
    "ApplicationFrameHost.exe",
    "RuntimeBroker.exe",
    "LockApp.exe",
    "audiodg.exe",
    "dasHost.exe",
    "dllhost.exe",
    "fontdrvhost.exe",
    "explorer.exe",
    "dwm.exe",
    "taskhostw.exe",
    "SearchHost.exe",
    "smartscreen.exe",
    "SecurityHealthService.exe",
    "wlanext.exe",
    "NgcIso.exe",
    "LsaIso.exe",
    "MidiSrv.exe",
    "IntelAudioService.exe",
    "Intel_PIE_Service.exe",
    "SynRpcServer.exe",
    "crashpad_handler.exe",
];

const SYSTEM_GROUPS: &[&str] = &[
    "Service Host",
    "Console Host",
    "WUDFHost",
    "Lenovo System",
    "Realtek Audio",
    "NVIDIA",
    "Start11",
    "Windscribe",
    "TeamViewer",
];

pub fn is_critical(exe_name: &str) -> bool {
    #[cfg(feature = "break-invariant")]
    {
        let _ = exe_name;
        return false;
    }
    #[cfg(not(feature = "break-invariant"))]
    CRITICAL_PROCESSES
        .iter()
        .any(|c| exe_name.eq_ignore_ascii_case(c))
}

pub fn is_system_exe(exe_name: &str) -> bool {
    SYSTEM_EXES.iter().any(|s| exe_name.eq_ignore_ascii_case(s))
}

pub fn friendly_name(exe_name: &str) -> Option<&'static str> {
    for &(exe, friendly) in FRIENDLY_NAMES {
        if exe_name.eq_ignore_ascii_case(exe) {
            return Some(friendly);
        }
    }
    if exe_name.to_ascii_lowercase().starts_with("claude.exe.old") {
        return Some("Claude");
    }
    None
}

fn is_antigravity_exe(exe: &str) -> bool {
    exe.eq_ignore_ascii_case("Antigravity.exe")
        || exe.eq_ignore_ascii_case("agy.exe")
        || exe.eq_ignore_ascii_case("language_server.exe")
        || exe.eq_ignore_ascii_case("language_server_windows_x64.exe")
}

fn is_multibot_exe(exe: &str) -> bool {
    exe.eq_ignore_ascii_case("multibot.exe") || exe.eq_ignore_ascii_case("multibot-dev.exe")
}

fn is_t3code_exe(exe: &str) -> bool {
    exe.eq_ignore_ascii_case("T3 Code (Beta).exe")
        || exe.eq_ignore_ascii_case("T3 Code.exe")
        || exe.eq_ignore_ascii_case("t3code.exe")
        || exe.eq_ignore_ascii_case("t3-resource-monitor.exe")
}

fn is_farmville_exe(exe: &str) -> bool {
    let lower = exe.to_ascii_lowercase();
    lower.contains("farmville") || lower == "farm2launch.exe" || lower == "zyngaupdateservice.exe"
}

fn is_ladybird_exe(exe: &str) -> bool {
    let lower = exe.to_ascii_lowercase();
    lower == "ladybird.exe" || lower.starts_with("ladybird-")
}

pub fn group_key_for_exe(exe: &str) -> Option<&'static str> {
    let lower = exe.to_ascii_lowercase();
    if lower.starts_with("claude.exe.old") {
        return Some("Claude");
    }
    if is_farmville_exe(exe) {
        return Some("FarmVille");
    }
    if is_ladybird_exe(exe) {
        return Some("Ladybird");
    }
    match lower.as_str() {
        "msedge.exe" => Some("Microsoft Edge"),
        "msedgewebview2.exe" => Some("Edge WebView2"),
        "brave.exe" => Some("Brave"),
        "chrome.exe" => Some("Google Chrome"),
        "firefox.exe" => Some("Firefox"),
        "teams.exe" => Some("Microsoft Teams"),
        "claude.exe" => Some("Claude"),
        "codex.exe" => Some("Codex"),
        "antigravity.exe"
        | "agy.exe"
        | "language_server.exe"
        | "language_server_windows_x64.exe" => Some("Antigravity"),
        "bun.exe" => Some("Bun"),
        "beeper.exe" => Some("Beeper"),
        "grok bot.exe" => Some("Grok Bot"),
        "node.exe" => Some("Node.js"),
        "svchost.exe" => Some("Service Host"),
        "1password.exe" | "1password-browsersupport.exe" => Some("1Password"),
        "conhost.exe" => Some("Console Host"),
        "cmd.exe" => Some("CMD"),
        "bash.exe" => Some("Bash"),
        "powershell.exe" | "pwsh.exe" => Some("PowerShell"),
        "tposd.exe" | "tphkload.exe" | "tpfancontrol.exe" | "ibmpmsvc.exe" | "itspowermode.exe"
        | "powermgr.exe" | "epdctrl.exe" | "epdservice.exe" | "litssvc.exe" => {
            Some("Lenovo System")
        }
        "processlasso.exe" | "processgovernor.exe" | "bitsumsessionagent.exe" => {
            Some("Process Lasso")
        }
        "rtkauduservice64.exe" => Some("Realtek Audio"),
        "nvdisplay.container.exe" => Some("NVIDIA"),
        "wudfhost.exe" | "wudfcompanionhost.exe" => Some("WUDFHost"),
        "windscribeservice.exe" => Some("Windscribe"),
        "teamviewer_service.exe" => Some("TeamViewer"),
        "start11_64.exe" | "start11srv.exe" => Some("Start11"),
        "multiprompt.exe" | "multiprompt-telemetry.exe" => Some("Multiprompt"),
        "multibot.exe" | "multibot-dev.exe" => Some("Multibot"),
        "t3 code (beta).exe" | "t3 code.exe" | "t3code.exe" | "t3-resource-monitor.exe" => {
            Some("T3 Code")
        }
        "zigram.exe"
        | "zigram-dev.exe"
        | "rustram.exe"
        | "rustboard.exe"
        | "rustswitch.exe"
        | "rustwrite.exe"
        | "rusttodopanel.exe"
        | "rustclock-tray.exe"
        | "rustdictate.exe"
        | "ruststart.exe"
        | "gg-mini.exe"
        | "gg-mini-rust.exe"
        | "gg-mini-dev.exe"
        | "go-dictate.exe"
        | "go-dictate-dev.exe"
        | "screencast2-go.exe"
        | "vpsmanager.exe"
        | "ai-rewrite-go.exe"
        | "lightboard.exe"
        | "lightboard-dev.exe"
        | "zigwrite.exe"
        | "todopanel.exe"
        | "multiclock-tray.exe"
        | "multiclock-tray-dev.exe"
        | "zig-notifications.exe"
        | "zig-notifications-dev.exe"
        | "zigswitch.exe"
        | "zigswitch-dev.exe"
        | "zigshell.exe"
        | "zigshell-dev.exe"
        | "messages.exe"
        | "postbox.exe"
        | "postbox-dev.exe"
        | "postboxctl.exe" => Some("Valentin Apps"),
        _ => None,
    }
}

pub fn category_for_group(name: &str) -> ProcessCategory {
    if SYSTEM_GROUPS.contains(&name) {
        ProcessCategory::System
    } else {
        ProcessCategory::UserApp
    }
}

pub fn fold_sub_procs_by_name(
    subs: &[SubProcess],
    keep_unfolded_prefix: Option<&str>,
) -> Vec<SubProcess> {
    let is_own = |sp: &SubProcess| -> bool {
        keep_unfolded_prefix
            .map(|p| sp.name.to_ascii_lowercase().starts_with(p))
            .unwrap_or(false)
    };
    let mut out: Vec<SubProcess> = Vec::new();
    for sp in subs {
        if is_own(sp) {
            out.push(sp.clone());
            continue;
        }
        if let Some(existing) = out.iter_mut().find(|o| !is_own(o) && o.name == sp.name) {
            existing.working_set_bytes = existing
                .working_set_bytes
                .saturating_add(sp.working_set_bytes);
            existing.pids.extend_from_slice(&sp.pids);
        } else {
            out.push(sp.clone());
        }
    }
    out.sort_by(|a, b| {
        is_own(b)
            .cmp(&is_own(a))
            .then_with(|| b.working_set_bytes.cmp(&a.working_set_bytes))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

pub fn group_processes(raw: &[RawProcess]) -> Vec<ProcessGroup> {
    let mut pid_to_exe: HashMap<u32, &str> = HashMap::new();
    let mut parent_map: HashMap<u32, u32> = HashMap::new();
    for p in raw {
        pid_to_exe.insert(p.pid, p.exe_name.as_str());
        parent_map.insert(p.pid, p.parent_pid);
    }

    let mut codex_launchers: HashSet<u32> = HashSet::new();
    for p in raw {
        if p.exe_name.eq_ignore_ascii_case("codex.exe") {
            if let Some(&ppid) = parent_map.get(&p.pid) {
                if let Some(&pexe) = pid_to_exe.get(&ppid) {
                    if pexe.eq_ignore_ascii_case("node.exe") {
                        codex_launchers.insert(ppid);
                    }
                }
            }
        }
    }

    let mut mp_desc: HashSet<u32> = HashSet::new();
    let mut agy_desc: HashSet<u32> = HashSet::new();
    let mut mb_desc: HashSet<u32> = HashSet::new();
    let mut t3_desc: HashSet<u32> = HashSet::new();
    let mut fv_desc: HashSet<u32> = HashSet::new();
    let mut lb_desc: HashSet<u32> = HashSet::new();
    for p in raw {
        let mut cur = p.pid;
        for _ in 0..32 {
            let Some(&ppid) = parent_map.get(&cur) else {
                break;
            };
            if ppid == 0 || ppid == cur {
                break;
            }
            let Some(&pexe) = pid_to_exe.get(&ppid) else {
                break;
            };
            if pexe.eq_ignore_ascii_case("multiprompt.exe") {
                mp_desc.insert(p.pid);
                break;
            }
            if is_antigravity_exe(pexe) {
                agy_desc.insert(p.pid);
                break;
            }
            if is_multibot_exe(pexe) {
                mb_desc.insert(p.pid);
                break;
            }
            if is_t3code_exe(pexe) {
                t3_desc.insert(p.pid);
                break;
            }
            if is_farmville_exe(pexe) {
                fv_desc.insert(p.pid);
                break;
            }
            if is_ladybird_exe(pexe) {
                lb_desc.insert(p.pid);
                break;
            }
            cur = ppid;
        }
    }

    let mut group_indices: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<ProcessGroup> = Vec::new();

    for p in raw {
        let group_key: Option<&str> =
            if p.exe_name.eq_ignore_ascii_case("node.exe") && codex_launchers.contains(&p.pid) {
                Some("Codex")
            } else if mp_desc.contains(&p.pid) {
                Some("Multiprompt")
            } else if agy_desc.contains(&p.pid) {
                Some("Antigravity")
            } else if mb_desc.contains(&p.pid) {
                Some("Multibot")
            } else if t3_desc.contains(&p.pid) {
                Some("T3 Code")
            } else if fv_desc.contains(&p.pid) {
                Some("FarmVille")
            } else if lb_desc.contains(&p.pid) {
                Some("Ladybird")
            } else {
                group_key_for_exe(&p.exe_name)
            };

        let sub = SubProcess {
            pid: p.pid,
            pids: vec![p.pid],
            name: p.exe_name.clone(),
            working_set_bytes: p.working_set_bytes,
        };

        if let Some(gk) = group_key {
            if let Some(&idx) = group_indices.get(gk) {
                let g = &mut groups[idx];
                g.working_set_bytes = g.working_set_bytes.saturating_add(p.working_set_bytes);
                g.process_count = g.process_count.saturating_add(1);
                g.is_critical = g.is_critical || is_critical(&p.exe_name);
                g.sub_procs.push(sub);
            } else {
                let idx = groups.len();
                group_indices.insert(gk.to_string(), idx);
                groups.push(ProcessGroup {
                    name: gk.to_string(),
                    pid: p.pid,
                    working_set_bytes: p.working_set_bytes,
                    process_count: 1,
                    is_grouped: true,
                    is_critical: is_critical(&p.exe_name),
                    category: category_for_group(gk),
                    sub_procs: vec![sub],
                });
            }
        } else {
            let crit = is_critical(&p.exe_name);
            let cat = if crit || is_system_exe(&p.exe_name) {
                ProcessCategory::System
            } else {
                ProcessCategory::UserApp
            };
            let display = friendly_name(&p.exe_name)
                .map(ToString::to_string)
                .unwrap_or_else(|| p.exe_name.clone());
            groups.push(ProcessGroup {
                name: display,
                pid: p.pid,
                working_set_bytes: p.working_set_bytes,
                process_count: 1,
                is_grouped: false,
                is_critical: crit,
                category: cat,
                sub_procs: vec![sub],
            });
        }
    }

    for g in &mut groups {
        g.sub_procs.sort_by(|a, b| {
            b.working_set_bytes
                .cmp(&a.working_set_bytes)
                .then_with(|| a.pid.cmp(&b.pid))
        });
        if g.name == "Multiprompt" {
            g.sub_procs = fold_sub_procs_by_name(&g.sub_procs, Some("multiprompt"));
        } else if g.name == "Antigravity" {
            g.sub_procs = fold_sub_procs_by_name(&g.sub_procs, None);
        } else if g.name == "Multibot" {
            g.sub_procs = fold_sub_procs_by_name(&g.sub_procs, Some("multibot"));
        } else if g.name == "T3 Code" || g.name == "FarmVille" || g.name == "Ladybird" {
            g.sub_procs = fold_sub_procs_by_name(&g.sub_procs, None);
        }
    }

    groups.sort_by(|a, b| {
        b.working_set_bytes
            .cmp(&a.working_set_bytes)
            .then_with(|| a.name.cmp(&b.name))
    });
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_multibot_descendants_and_folds_own_on_top() {
        let raw = vec![
            RawProcess {
                pid: 1,
                parent_pid: 0,
                exe_name: "multibot.exe".into(),
                working_set_bytes: 50,
            },
            RawProcess {
                pid: 2,
                parent_pid: 1,
                exe_name: "ssh.exe".into(),
                working_set_bytes: 100,
            },
            RawProcess {
                pid: 3,
                parent_pid: 1,
                exe_name: "ssh.exe".into(),
                working_set_bytes: 80,
            },
            RawProcess {
                pid: 4,
                parent_pid: 2,
                exe_name: "conhost.exe".into(),
                working_set_bytes: 40,
            },
        ];
        let groups = group_processes(&raw);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name, "Multibot");
        assert_eq!(groups[0].working_set_bytes, 270);
        assert_eq!(groups[0].sub_procs[0].name, "multibot.exe");
        assert_eq!(groups[0].sub_procs[1].name, "ssh.exe");
        assert_eq!(groups[0].sub_procs[1].working_set_bytes, 180);
        assert_eq!(groups[0].sub_procs[1].pids, vec![2, 3]);
    }

    #[test]
    fn groups_gg_mini_in_valentin_apps_and_t3code_cluster() {
        let raw = vec![
            RawProcess {
                pid: 10,
                parent_pid: 0,
                exe_name: "gg-mini.exe".into(),
                working_set_bytes: 20,
            },
            RawProcess {
                pid: 11,
                parent_pid: 0,
                exe_name: "rustdictate.exe".into(),
                working_set_bytes: 30,
            },
            RawProcess {
                pid: 12,
                parent_pid: 0,
                exe_name: "ruststart.exe".into(),
                working_set_bytes: 15,
            },
            RawProcess {
                pid: 20,
                parent_pid: 0,
                exe_name: "T3 Code (Beta).exe".into(),
                working_set_bytes: 200,
            },
            RawProcess {
                pid: 21,
                parent_pid: 20,
                exe_name: "T3 Code (Beta).exe".into(),
                working_set_bytes: 150,
            },
            RawProcess {
                pid: 22,
                parent_pid: 21,
                exe_name: "t3-resource-monitor.exe".into(),
                working_set_bytes: 40,
            },
            RawProcess {
                pid: 23,
                parent_pid: 20,
                exe_name: "OpenConsole.exe".into(),
                working_set_bytes: 10,
            },
        ];
        let groups = group_processes(&raw);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].name, "T3 Code");
        assert_eq!(groups[0].working_set_bytes, 400);
        assert_eq!(groups[0].process_count, 4);
        assert_eq!(groups[1].name, "Valentin Apps");
        assert_eq!(groups[1].working_set_bytes, 65);
        assert_eq!(groups[1].process_count, 3);
    }

    #[test]
    fn groups_all_farmville_and_zynga_processes_and_children() {
        let raw = vec![
            RawProcess {
                pid: 100,
                parent_pid: 0,
                exe_name: "Farm2Launch.exe".into(),
                working_set_bytes: 10,
            },
            RawProcess {
                pid: 101,
                parent_pid: 100,
                exe_name: "Farmville Two.exe".into(),
                working_set_bytes: 2400,
            },
            RawProcess {
                pid: 102,
                parent_pid: 0,
                exe_name: "farmville2-desktop.exe".into(),
                working_set_bytes: 300,
            },
            RawProcess {
                pid: 103,
                parent_pid: 102,
                exe_name: "cmd.exe".into(),
                working_set_bytes: 7,
            },
            RawProcess {
                pid: 104,
                parent_pid: 0,
                exe_name: "FarmVille2UpdateService.exe".into(),
                working_set_bytes: 55,
            },
            RawProcess {
                pid: 105,
                parent_pid: 0,
                exe_name: "ZyngaUpdateService.exe".into(),
                working_set_bytes: 8,
            },
        ];
        let groups = group_processes(&raw);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name, "FarmVille");
        assert_eq!(groups[0].working_set_bytes, 2780);
        assert_eq!(groups[0].process_count, 6);
    }

    #[test]
    fn groups_all_ladybird_browser_processes() {
        let raw = vec![
            RawProcess {
                pid: 200,
                parent_pid: 0,
                exe_name: "ladybird.exe".into(),
                working_set_bytes: 130,
            },
            RawProcess {
                pid: 201,
                parent_pid: 200,
                exe_name: "ladybird-hub.exe".into(),
                working_set_bytes: 32,
            },
            RawProcess {
                pid: 202,
                parent_pid: 201,
                exe_name: "ladybird-gpu.exe".into(),
                working_set_bytes: 317,
            },
            RawProcess {
                pid: 203,
                parent_pid: 201,
                exe_name: "ladybird-render.exe".into(),
                working_set_bytes: 291,
            },
            RawProcess {
                pid: 204,
                parent_pid: 201,
                exe_name: "ladybird-net.exe".into(),
                working_set_bytes: 23,
            },
        ];
        let groups = group_processes(&raw);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name, "Ladybird");
        assert_eq!(groups[0].working_set_bytes, 793);
        assert_eq!(groups[0].process_count, 5);
    }
}
