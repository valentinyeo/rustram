#![cfg_attr(windows, windows_subsystem = "windows")]

use std::env;
use std::process::ExitCode;

use zigram_rs::core::grouping::{group_processes, is_critical, ProcessCategory, RawProcess};
use zigram_rs::core::memory::{build_lookup_url, MemoryStatus, PollSchedule};
use zigram_rs::core::popup_model::{FilterTab, PopupModel};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn run_self_test() -> Result<String, String> {
    let raw = vec![
        RawProcess {
            pid: 10,
            parent_pid: 0,
            exe_name: "msedge.exe".into(),
            working_set_bytes: 300 * 1024 * 1024,
        },
        RawProcess {
            pid: 11,
            parent_pid: 10,
            exe_name: "msedge.exe".into(),
            working_set_bytes: 200 * 1024 * 1024,
        },
        RawProcess {
            pid: 20,
            parent_pid: 0,
            exe_name: "svchost.exe".into(),
            working_set_bytes: 150 * 1024 * 1024,
        },
        RawProcess {
            pid: 30,
            parent_pid: 0,
            exe_name: "lightboard.exe".into(),
            working_set_bytes: 5 * 1024 * 1024,
        },
    ];
    let groups = group_processes(&raw);
    if groups.len() != 3 || groups[0].name != "Microsoft Edge" || groups[0].working_set_mb() != 500
    {
        return Err("process grouping failed".to_string());
    }
    if !is_critical("svchost.exe") || !groups[1].is_critical {
        return Err("critical process protection failed".to_string());
    }
    let mut popup = PopupModel::default();
    popup.update_groups(groups);
    popup.set_tab(FilterTab::System);
    let sys_vis = popup.visible_indices();
    if sys_vis.len() != 1 || popup.groups[sys_vis[0]].category != ProcessCategory::System {
        return Err("tab filtering failed".to_string());
    }
    if PollSchedule::resolve(true, true, false)
        .interval_ms()
        .is_some()
    {
        return Err("display-off timer kill failed".to_string());
    }
    let url = build_lookup_url("Microsoft Edge");
    if !url.ends_with("Microsoft+Edge") {
        return Err("lookup url encoding failed".to_string());
    }
    let ms = MemoryStatus {
        total_bytes: 1000,
        avail_bytes: 250,
    };
    if ms.percent() != 75 {
        return Err("memory percent math failed".to_string());
    }
    Ok(format!(
        "self-test ok version={VERSION} groups={}",
        popup.groups.len()
    ))
}

fn handle_cli_flags(args: &[String]) -> Option<ExitCode> {
    let first = args.first().map(String::as_str)?;
    match first {
        "--version" | "-V" => {
            println!("rustram {VERSION}");
            Some(ExitCode::SUCCESS)
        }
        "--help" | "-h" => {
            println!(
                "rustram {VERSION}\n\n\
                 Lightweight power-aware Windows RAM and grouped process monitor.\n\n\
                 Flags:\n  --version\n  --help\n  --doctor\n  --self-test\n  --snapshot (Windows live RAM + top groups)"
            );
            Some(ExitCode::SUCCESS)
        }
        "--doctor" => {
            let platform = if cfg!(windows) {
                "windows"
            } else {
                "non-windows"
            };
            println!(
                "ok version={VERSION} platform={platform} arch={}",
                env::consts::ARCH
            );
            Some(ExitCode::SUCCESS)
        }
        "--self-test" => match run_self_test() {
            Ok(msg) => {
                println!("{msg}");
                Some(ExitCode::SUCCESS)
            }
            Err(err) => {
                eprintln!("rustram self-test failed: {err}");
                Some(ExitCode::from(1))
            }
        },
        #[cfg(windows)]
        "--snapshot" => {
            let mem = win_app::sample_memory();
            let groups = win_app::sample_groups();
            println!(
                "RAM: {:.1}/{:.1} GB ({}%) | groups={}",
                mem.used_gb(),
                mem.total_gb(),
                mem.percent(),
                groups.len()
            );
            for g in groups.iter().take(10) {
                println!(
                    "  {:<28} {:>5} MB ({} procs)",
                    g.name,
                    g.working_set_mb(),
                    g.process_count
                );
            }
            Some(ExitCode::SUCCESS)
        }
        _ => None,
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(code) = handle_cli_flags(&args) {
        return code;
    }
    eprintln!("rustram tray GUI runs on Windows. Pass --self-test or --doctor on Linux.");
    ExitCode::from(1)
}

#[cfg(windows)]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(code) = handle_cli_flags(&args) {
        return code;
    }
    win_app::run();
    ExitCode::SUCCESS
}

#[cfg(windows)]
mod win_app {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    use zigram_rs::core::grouping::{group_processes, ProcessCategory, ProcessGroup, RawProcess};
    use zigram_rs::core::memory::{build_lookup_url, MemoryStatus, PollSchedule};
    use zigram_rs::core::popup_model::{FilterTab, PopupModel, MAX_SUB_ROWS};

    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, INVALID_HANDLE_VALUE,
        LPARAM, LRESULT, MAX_PATH, POINT, RECT, WPARAM,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW,
        CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
        SelectObject, SetBkMode, SetTextColor, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, DT_CENTER, DT_LEFT, DT_NOCLIP, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
        DT_VCENTER, FW_BOLD, FW_NORMAL, HDC, PAINTSTRUCT, TRANSPARENT,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
    use windows_sys::Win32::System::Power::{
        GetSystemPowerStatus, RegisterPowerSettingNotification, UnregisterPowerSettingNotification,
        HPOWERNOTIFY, POWERBROADCAST_SETTING, SYSTEM_POWER_STATUS,
    };
    use windows_sys::Win32::System::ProcessStatus::{
        EnumProcesses, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Services::{
        CloseServiceHandle, EnumServicesStatusExW, OpenSCManagerW, SC_ENUM_PROCESS_INFO,
        SC_MANAGER_ENUMERATE_SERVICE, SERVICE_ACTIVE,
    };
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::{
        CreateMutexW, CreateProcessW, GetCurrentProcess, OpenProcess, ProcessPowerThrottling,
        QueryFullProcessImageNameW, SetProcessInformation, TerminateProcess, PROCESS_INFORMATION,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        PROCESS_VM_READ, STARTUPINFOW,
    };
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
        NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
        DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, EnumWindows, GetClientRect,
        GetCursorPos, GetMessageW, GetSystemMetrics, GetWindow, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, KillTimer, LoadCursorW, MessageBoxW, PostMessageW, PostQuitMessage,
        RegisterClassExW, RegisterWindowMessageW, SetCoalescableTimer, SetForegroundWindow,
        SetTimer, SetWindowPos, ShowWindow, TrackPopupMenu, TranslateMessage, GW_OWNER, HICON,
        HWND_TOPMOST, ICONINFO, IDC_ARROW, IDYES, MB_ICONWARNING, MB_YESNO, MF_GRAYED,
        MF_SEPARATOR, MF_STRING, MSG, PBT_POWERSETTINGCHANGE, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE,
        SW_RESTORE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WA_INACTIVE, WM_ACTIVATE, WM_APP,
        WM_COMMAND, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
        WM_PAINT, WM_POWERBROADCAST, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW, WS_BORDER,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const SERVICE_TYPE_ALL: u32 = 0x0000_0030;
    const WM_TRAYICON: u32 = WM_APP + 1;
    const TIMER_REFRESH: usize = 1;
    const IDM_REFRESH: usize = 1001;
    const IDM_TASKMGR: usize = 1002;
    const IDM_EXIT: usize = 1003;
    const IDM_RESTART: usize = 1004;

    const WINDOW_WIDTH: i32 = 440;
    const ROW_HEIGHT: i32 = 24;
    const SUB_ROW_HEIGHT: i32 = 20;
    const HEADER_HEIGHT: i32 = 56;
    const PADDING: i32 = 10;
    const KILL_BTN_WIDTH: i32 = 44;
    const SEARCH_BTN_WIDTH: i32 = 18;
    const REFRESH_BTN_SIZE: i32 = 22;
    const PIN_BTN_SIZE: i32 = 22;

    const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
        data1: 0x6FE6_9556,
        data2: 0x704A,
        data3: 0x47A0,
        data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
    };
    const GUID_ACDC_POWER_SOURCE: GUID = GUID {
        data1: 0x5D3E_9A59,
        data2: 0xE9D5,
        data3: 0x4B00,
        data4: [0xA6, 0xBD, 0xFF, 0x34, 0xFF, 0x51, 0x65, 0x48],
    };

    fn rgb(r: u8, g: u8, b: u8) -> u32 {
        (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
    }

    fn to_wide(s: &str) -> Vec<u16> {
        let mut out: Vec<u16> = s.encode_utf16().collect();
        out.push(0);
        out
    }

    pub fn sample_memory() -> MemoryStatus {
        unsafe {
            let mut ms: MEMORYSTATUSEX = std::mem::zeroed();
            ms.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            GlobalMemoryStatusEx(&mut ms);
            MemoryStatus {
                total_bytes: ms.ullTotalPhys,
                avail_bytes: ms.ullAvailPhys,
            }
        }
    }

    fn parent_pid_map() -> HashMap<u32, u32> {
        let mut map = HashMap::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == INVALID_HANDLE_VALUE {
                return map;
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    map.insert(entry.th32ProcessID, entry.th32ParentProcessID);
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        map
    }

    pub fn sample_groups() -> Vec<ProcessGroup> {
        let parents = parent_pid_map();
        let mut pids = [0u32; 4096];
        let mut bytes_returned = 0u32;
        unsafe {
            if EnumProcesses(
                pids.as_mut_ptr(),
                std::mem::size_of_val(&pids) as u32,
                &mut bytes_returned,
            ) == 0
            {
                return Vec::new();
            }
        }
        let count = (bytes_returned as usize) / std::mem::size_of::<u32>();
        let mut raw = Vec::new();
        for &pid in &pids[..count] {
            if pid == 0 || pid == 4 {
                continue;
            }
            unsafe {
                let mut h =
                    OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
                if h.is_null() {
                    h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                }
                if h.is_null() {
                    continue;
                }
                let mut name_buf = [0u16; 260];
                let mut name_len = name_buf.len() as u32;
                let got_name =
                    QueryFullProcessImageNameW(h, 0, name_buf.as_mut_ptr(), &mut name_len) != 0;
                let mut counters: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
                counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
                GetProcessMemoryInfo(h, &mut counters, counters.cb);
                CloseHandle(h);
                if !got_name || name_len == 0 {
                    continue;
                }
                let full = String::from_utf16_lossy(&name_buf[..name_len as usize]);
                let short = full.rsplit('\\').next().unwrap_or(&full).to_string();
                raw.push(RawProcess {
                    pid,
                    parent_pid: parents.get(&pid).copied().unwrap_or(0),
                    exe_name: short,
                    working_set_bytes: counters.WorkingSetSize as u64,
                });
            }
        }
        group_processes(&raw)
    }

    fn running_service_count() -> u32 {
        unsafe {
            let scm = OpenSCManagerW(null(), null(), SC_MANAGER_ENUMERATE_SERVICE);
            if scm.is_null() {
                return 0;
            }
            let mut needed = 0u32;
            let mut count = 0u32;
            let mut resume = 0u32;
            EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_TYPE_ALL,
                SERVICE_ACTIVE,
                null_mut(),
                0,
                &mut needed,
                &mut count,
                &mut resume,
                null(),
            );
            if needed > 0 && needed <= 512 * 1024 {
                let mut buf = vec![0u8; needed as usize];
                resume = 0;
                count = 0;
                EnumServicesStatusExW(
                    scm,
                    SC_ENUM_PROCESS_INFO,
                    SERVICE_TYPE_ALL,
                    SERVICE_ACTIVE,
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    &mut needed,
                    &mut count,
                    &mut resume,
                    null(),
                );
            }
            CloseServiceHandle(scm);
            count
        }
    }

    fn kill_pid(pid: u32) -> bool {
        unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if h.is_null() {
                return false;
            }
            let ok = TerminateProcess(h, 1) != 0;
            CloseHandle(h);
            ok
        }
    }

    fn open_lookup(name: &str) {
        let url = to_wide(&build_lookup_url(name));
        let verb = to_wide("open");
        unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                url.as_ptr(),
                null(),
                null(),
                SW_SHOW,
            );
        }
    }

    struct FindWin {
        pid: u32,
        found: HWND,
    }

    unsafe extern "system" fn find_win_cb(hwnd: HWND, lp: LPARAM) -> i32 {
        let data = &mut *(lp as *mut FindWin);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == data.pid && IsWindowVisible(hwnd) != 0 && GetWindow(hwnd, GW_OWNER).is_null() {
            data.found = hwnd;
            return 0;
        }
        1
    }

    fn activate_pid(pid: u32) {
        unsafe {
            let mut data = FindWin {
                pid,
                found: null_mut(),
            };
            EnumWindows(Some(find_win_cb), (&mut data as *mut FindWin) as isize);
            if !data.found.is_null() {
                if IsIconic(data.found) != 0 {
                    ShowWindow(data.found, SW_RESTORE);
                }
                SetForegroundWindow(data.found);
            }
        }
    }

    unsafe fn create_percent_icon(pct: u32) -> HICON {
        let size = 16i32;
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        let mut bits: *mut c_void = null_mut();
        let color_bmp =
            CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color_bmp.is_null() {
            return null_mut();
        }
        let mask_bmp = CreateBitmap(size, size, 1, 1, null());
        if mask_bmp.is_null() {
            DeleteObject(color_bmp);
            return null_mut();
        }
        let mem_dc = CreateCompatibleDC(null_mut());
        SelectObject(mem_dc, color_bmp);
        let bg = if pct > 85 {
            rgb(200, 40, 40)
        } else if pct > 65 {
            rgb(200, 160, 20)
        } else {
            rgb(40, 160, 60)
        };
        let br = CreateSolidBrush(bg);
        let rc = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        FillRect(mem_dc, &rc, br);
        DeleteObject(br);
        let face = to_wide("Arial");
        let font = CreateFontW(
            -11,
            0,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            face.as_ptr(),
        );
        let old = SelectObject(mem_dc, font);
        SetBkMode(mem_dc, TRANSPARENT as i32);
        SetTextColor(mem_dc, rgb(255, 255, 255));
        let txt = to_wide(&pct.to_string());
        let mut trc = rc;
        DrawTextW(
            mem_dc,
            txt.as_ptr(),
            (txt.len() - 1) as i32,
            &mut trc,
            DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOCLIP | DT_NOPREFIX,
        );
        SelectObject(mem_dc, old);
        DeleteObject(font);
        DeleteDC(mem_dc);
        let ii = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&ii);
        DeleteObject(color_bmp);
        DeleteObject(mask_bmp);
        icon
    }

    struct AppState {
        hinst: HINSTANCE,
        msg_hwnd: HWND,
        popup_hwnd: HWND,
        tray_icon: HICON,
        nid: NOTIFYICONDATAW,
        taskbar_msg: u32,
        on_battery: bool,
        display_off: bool,
        last_pct: Option<u32>,
        last_tip: String,
        mem: MemoryStatus,
        popup: PopupModel,
        hover_row: Option<usize>,
        hover_refresh: bool,
        hover_sticky: bool,
        svc_tick: u32,
    }

    thread_local! {
        static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    }

    fn with_app<F, R>(f: F) -> Option<R>
    where
        F: FnOnce(&mut AppState) -> R,
    {
        APP.with(|c| {
            let mut b = c.try_borrow_mut().ok()?;
            Some(f(b.as_mut()?))
        })
    }

    enum Hit {
        None,
        Refresh,
        Sticky,
        Tab(FilterTab),
        RowName(usize),
        RowKill(usize),
        RowSearch(usize),
        SubKill(usize, usize),
        SubSearch(usize, usize),
    }

    impl AppState {
        fn popup_visible(&self) -> bool {
            !self.popup_hwnd.is_null() && unsafe { IsWindowVisible(self.popup_hwnd) != 0 }
        }

        fn apply_timer(&self) {
            unsafe {
                KillTimer(self.msg_hwnd, TIMER_REFRESH);
                let sched =
                    PollSchedule::resolve(self.display_off, self.popup_visible(), self.on_battery);
                if let Some((interval, tol)) = sched.interval_ms() {
                    if let Some(t) = tol {
                        SetCoalescableTimer(self.msg_hwnd, TIMER_REFRESH, interval, None, t);
                    } else {
                        SetTimer(self.msg_hwnd, TIMER_REFRESH, interval, None);
                    }
                }
            }
        }

        fn calc_popup_height(&self) -> i32 {
            let vis = self.popup.visible_indices();
            let mut h = HEADER_HEIGHT + PADDING * 2 + (vis.len() as i32) * ROW_HEIGHT;
            if let Some(exp) = self.popup.expanded_row {
                if let Some(&real_idx) = vis.get(exp) {
                    let g = &self.popup.groups[real_idx];
                    if g.is_grouped && g.sub_procs.len() > 1 {
                        h += (g.sub_procs.len().min(MAX_SUB_ROWS) as i32) * SUB_ROW_HEIGHT;
                    }
                }
            }
            h
        }

        fn resize_and_repaint(&self) {
            unsafe {
                let sw = GetSystemMetrics(SM_CXSCREEN);
                let sh = GetSystemMetrics(SM_CYSCREEN);
                let h = self.calc_popup_height();
                SetWindowPos(
                    self.popup_hwnd,
                    HWND_TOPMOST,
                    sw - WINDOW_WIDTH - 12,
                    sh - h - 50,
                    WINDOW_WIDTH,
                    h,
                    0,
                );
                InvalidateRect(self.popup_hwnd, null(), 1);
            }
        }

        fn refresh(&mut self, full: bool) {
            let mem = sample_memory();
            self.mem = mem;
            let pct = mem.percent();
            let tip = format!(
                "RustRAM - {:.1}/{:.1} GB ({pct}%)",
                mem.used_gb(),
                mem.total_gb()
            );
            let pct_changed = self.last_pct != Some(pct);
            let tip_changed = self.last_tip != tip;
            if pct_changed || tip_changed {
                let wt = to_wide(&tip);
                self.nid.szTip.fill(0);
                let n = wt.len().min(self.nid.szTip.len() - 1);
                self.nid.szTip[..n].copy_from_slice(&wt[..n]);
                self.last_tip = tip;
            }
            if pct_changed {
                unsafe {
                    if !self.tray_icon.is_null() {
                        DestroyIcon(self.tray_icon);
                    }
                    self.tray_icon = create_percent_icon(pct);
                    self.nid.hIcon = self.tray_icon;
                    self.nid.uFlags = NIF_ICON | NIF_TIP;
                    Shell_NotifyIconW(NIM_MODIFY, &self.nid);
                }
                self.last_pct = Some(pct);
            } else if tip_changed {
                unsafe {
                    self.nid.uFlags = NIF_TIP;
                    Shell_NotifyIconW(NIM_MODIFY, &self.nid);
                }
            }
            if !full {
                return;
            }
            let groups = sample_groups();
            self.popup.update_groups(groups);
            self.svc_tick += 1;
            if self.svc_tick >= 20 {
                self.popup.service_count = running_service_count();
                self.svc_tick = 0;
            }
            if self.popup_visible() {
                self.resize_and_repaint();
            }
        }

        fn hit_test(&self, mx: i32, my: i32) -> Hit {
            if (PADDING..PADDING + REFRESH_BTN_SIZE).contains(&my) {
                let r_left = WINDOW_WIDTH - PADDING - REFRESH_BTN_SIZE;
                if (r_left..r_left + REFRESH_BTN_SIZE).contains(&mx) {
                    return Hit::Refresh;
                }
                let p_left = r_left - 4 - PIN_BTN_SIZE;
                if (p_left..p_left + PIN_BTN_SIZE).contains(&mx) {
                    return Hit::Sticky;
                }
            }
            let tab_y = PADDING + 34;
            if (tab_y..tab_y + 16).contains(&my) {
                let tab_w = (WINDOW_WIDTH - PADDING * 2) / 3;
                if mx >= PADDING && mx < PADDING + tab_w {
                    return Hit::Tab(FilterTab::All);
                } else if mx >= PADDING + tab_w && mx < PADDING + tab_w * 2 {
                    return Hit::Tab(FilterTab::UserApp);
                } else if mx >= PADDING + tab_w * 2 && mx < WINDOW_WIDTH - PADDING {
                    return Hit::Tab(FilterTab::System);
                }
            }
            if my < PADDING + HEADER_HEIGHT {
                return Hit::None;
            }
            let vis = self.popup.visible_indices();
            let mut y = PADDING + HEADER_HEIGHT;
            for (vi, &real_idx) in vis.iter().enumerate() {
                let g = &self.popup.groups[real_idx];
                let row_end = y + ROW_HEIGHT;
                if (y..row_end).contains(&my) {
                    if mx >= WINDOW_WIDTH - KILL_BTN_WIDTH - PADDING && !g.is_critical {
                        return Hit::RowKill(vi);
                    }
                    let search_left = WINDOW_WIDTH - 130 - SEARCH_BTN_WIDTH - 2;
                    if (search_left..search_left + SEARCH_BTN_WIDTH).contains(&mx) {
                        return Hit::RowSearch(vi);
                    }
                    return Hit::RowName(vi);
                }
                y = row_end;
                if self.popup.expanded_row == Some(vi) && g.is_grouped && g.sub_procs.len() > 1 {
                    let sub_cnt = g.sub_procs.len().min(MAX_SUB_ROWS);
                    let sub_end = y + (sub_cnt as i32) * SUB_ROW_HEIGHT;
                    if (y..sub_end).contains(&my) {
                        let si = ((my - y) / SUB_ROW_HEIGHT) as usize;
                        if mx >= WINDOW_WIDTH - KILL_BTN_WIDTH - PADDING {
                            return Hit::SubKill(vi, si);
                        }
                        let search_left = WINDOW_WIDTH - 130 - SEARCH_BTN_WIDTH - 2;
                        if (search_left..search_left + SEARCH_BTN_WIDTH).contains(&mx) {
                            return Hit::SubSearch(vi, si);
                        }
                        return Hit::RowName(vi);
                    }
                    y = sub_end;
                }
            }
            Hit::None
        }
    }

    unsafe fn paint_popup(app: &AppState, hdc: HDC) {
        let mut client = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        GetClientRect(app.popup_hwnd, &mut client);
        let bg = CreateSolidBrush(rgb(30, 30, 30));
        FillRect(hdc, &client, bg);
        DeleteObject(bg);
        SetBkMode(hdc, TRANSPARENT as i32);

        let segoe = to_wide("Segoe UI");
        let consolas = to_wide("Consolas");
        let h_font = CreateFontW(
            -16,
            0,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            segoe.as_ptr(),
        );
        let b_font = CreateFontW(
            -13,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            consolas.as_ptr(),
        );
        let s_font = CreateFontW(
            -11,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            consolas.as_ptr(),
        );

        SelectObject(hdc, h_font);
        SetTextColor(hdc, rgb(255, 255, 255));
        let pct = app.mem.percent();
        let hdr = to_wide(&format!(
            "RAM: {:.1} / {:.1} GB ({pct}%)",
            app.mem.used_gb(),
            app.mem.total_gb()
        ));
        let mut hrc = RECT {
            left: PADDING,
            top: PADDING,
            right: WINDOW_WIDTH - PADDING,
            bottom: PADDING + 20,
        };
        DrawTextW(
            hdc,
            hdr.as_ptr(),
            (hdr.len() - 1) as i32,
            &mut hrc,
            DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
        );

        let bar_y = PADDING + 22;
        let bar_w = WINDOW_WIDTH - PADDING * 2;
        let bar_h = 8;
        let filled = (bar_w as u64 * pct as u64 / 100) as i32;
        let b_bg = CreateSolidBrush(rgb(60, 60, 60));
        FillRect(
            hdc,
            &RECT {
                left: PADDING,
                top: bar_y,
                right: PADDING + bar_w,
                bottom: bar_y + bar_h,
            },
            b_bg,
        );
        DeleteObject(b_bg);
        let b_col = if pct > 85 {
            rgb(220, 50, 50)
        } else if pct > 65 {
            rgb(220, 180, 30)
        } else {
            rgb(50, 200, 80)
        };
        let b_fg = CreateSolidBrush(b_col);
        FillRect(
            hdc,
            &RECT {
                left: PADDING,
                top: bar_y,
                right: PADDING + filled,
                bottom: bar_y + bar_h,
            },
            b_fg,
        );
        DeleteObject(b_fg);

        let (total_procs, user_mb, sys_mb) = app.popup.aggregate_counters();
        SelectObject(hdc, s_font);
        let tab_y = bar_y + bar_h + 4;
        let tab_w = (WINDOW_WIDTH - PADDING * 2) / 3;
        let tabs = [
            (
                format!("All ({total_procs}) svc:{}", app.popup.service_count),
                FilterTab::All,
                PADDING,
                PADDING + tab_w,
            ),
            (
                format!("User {user_mb}MB"),
                FilterTab::UserApp,
                PADDING + tab_w,
                PADDING + tab_w * 2,
            ),
            (
                format!("Sys {sys_mb}MB"),
                FilterTab::System,
                PADDING + tab_w * 2,
                WINDOW_WIDTH - PADDING,
            ),
        ];
        for (label, tab, left, right) in tabs {
            let active = app.popup.active_tab == tab;
            if active {
                let ul = CreateSolidBrush(rgb(100, 180, 255));
                FillRect(
                    hdc,
                    &RECT {
                        left,
                        top: tab_y + 13,
                        right: right - 4,
                        bottom: tab_y + 15,
                    },
                    ul,
                );
                DeleteObject(ul);
            }
            SetTextColor(
                hdc,
                if active {
                    rgb(100, 180, 255)
                } else {
                    rgb(120, 120, 120)
                },
            );
            let w = to_wide(&label);
            let mut trc = RECT {
                left,
                top: tab_y,
                right,
                bottom: tab_y + 14,
            };
            DrawTextW(
                hdc,
                w.as_ptr(),
                (w.len() - 1) as i32,
                &mut trc,
                DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
            );
        }

        SelectObject(hdc, b_font);
        let vis = app.popup.visible_indices();
        let mut y = PADDING + HEADER_HEIGHT;
        for (vi, &real_idx) in vis.iter().enumerate() {
            let g = &app.popup.groups[real_idx];
            let hover = app.hover_row == Some(vi);
            let expanded =
                app.popup.expanded_row == Some(vi) && g.is_grouped && g.sub_procs.len() > 1;
            if hover {
                let rbg = CreateSolidBrush(rgb(50, 50, 55));
                FillRect(
                    hdc,
                    &RECT {
                        left: 0,
                        top: y,
                        right: WINDOW_WIDTH,
                        bottom: y + ROW_HEIGHT,
                    },
                    rbg,
                );
                DeleteObject(rbg);
            }
            let label = if g.is_grouped {
                format!(
                    "{} {} ({})",
                    if expanded { "v" } else { ">" },
                    g.name,
                    g.process_count
                )
            } else {
                g.name.clone()
            };
            SetTextColor(
                hdc,
                match g.category {
                    ProcessCategory::System => rgb(120, 120, 130),
                    ProcessCategory::UserApp => rgb(220, 220, 220),
                },
            );
            let lw = to_wide(&label);
            let mut nrc = RECT {
                left: PADDING,
                top: y + 4,
                right: WINDOW_WIDTH - 130,
                bottom: y + ROW_HEIGHT,
            };
            DrawTextW(
                hdc,
                lw.as_ptr(),
                (lw.len() - 1) as i32,
                &mut nrc,
                DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
            );

            SetTextColor(hdc, rgb(160, 160, 160));
            let mbw = to_wide(&format!("{} MB", g.working_set_mb()));
            let mut mrc = RECT {
                left: WINDOW_WIDTH - 130,
                top: y + 4,
                right: WINDOW_WIDTH - KILL_BTN_WIDTH - PADDING - 4,
                bottom: y + ROW_HEIGHT,
            };
            DrawTextW(
                hdc,
                mbw.as_ptr(),
                (mbw.len() - 1) as i32,
                &mut mrc,
                DT_RIGHT | DT_SINGLELINE | DT_NOPREFIX,
            );

            if !g.is_critical {
                let bl = WINDOW_WIDTH - KILL_BTN_WIDTH - PADDING;
                let kbr = CreateSolidBrush(if hover {
                    rgb(180, 40, 40)
                } else {
                    rgb(80, 30, 30)
                });
                FillRect(
                    hdc,
                    &RECT {
                        left: bl,
                        top: y + 3,
                        right: WINDOW_WIDTH - PADDING,
                        bottom: y + ROW_HEIGHT - 1,
                    },
                    kbr,
                );
                DeleteObject(kbr);
                SetTextColor(
                    hdc,
                    if hover {
                        rgb(255, 255, 255)
                    } else {
                        rgb(180, 100, 100)
                    },
                );
                let kw = to_wide("Kill");
                let mut krc = RECT {
                    left: bl,
                    top: y + 4,
                    right: WINDOW_WIDTH - PADDING,
                    bottom: y + ROW_HEIGHT,
                };
                DrawTextW(
                    hdc,
                    kw.as_ptr(),
                    4,
                    &mut krc,
                    DT_CENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
            }
            y += ROW_HEIGHT;

            if expanded {
                SelectObject(hdc, s_font);
                for sp in g.sub_procs.iter().take(MAX_SUB_ROWS) {
                    let sbg = CreateSolidBrush(rgb(38, 38, 42));
                    FillRect(
                        hdc,
                        &RECT {
                            left: 0,
                            top: y,
                            right: WINDOW_WIDTH,
                            bottom: y + SUB_ROW_HEIGHT,
                        },
                        sbg,
                    );
                    DeleteObject(sbg);
                    let sl = if sp.pids.len() > 1 {
                        format!("  {} ({})", sp.name, sp.pids.len())
                    } else {
                        format!("  {}", sp.name)
                    };
                    SetTextColor(hdc, rgb(150, 150, 160));
                    let sw = to_wide(&sl);
                    let mut src = RECT {
                        left: PADDING + 16,
                        top: y + 2,
                        right: WINDOW_WIDTH - 130,
                        bottom: y + SUB_ROW_HEIGHT,
                    };
                    DrawTextW(
                        hdc,
                        sw.as_ptr(),
                        (sw.len() - 1) as i32,
                        &mut src,
                        DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    let smw = to_wide(&format!("{} MB", sp.mem_mb()));
                    let mut smrc = RECT {
                        left: WINDOW_WIDTH - 130,
                        top: y + 2,
                        right: WINDOW_WIDTH - KILL_BTN_WIDTH - PADDING - 4,
                        bottom: y + SUB_ROW_HEIGHT,
                    };
                    DrawTextW(
                        hdc,
                        smw.as_ptr(),
                        (smw.len() - 1) as i32,
                        &mut smrc,
                        DT_RIGHT | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    y += SUB_ROW_HEIGHT;
                }
                SelectObject(hdc, b_font);
            }
        }

        DeleteObject(h_font);
        DeleteObject(b_font);
        DeleteObject(s_font);
    }

    unsafe extern "system" fn popup_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.is_null() {
                    with_app(|app| paint_popup(app, hdc));
                }
                EndPaint(hwnd, &ps);
                0
            }
            WM_ERASEBKGND => 1,
            WM_MOUSEMOVE => {
                let mx = (lp as usize & 0xFFFF) as u16 as i16 as i32;
                let my = ((lp as usize >> 16) & 0xFFFF) as u16 as i16 as i32;
                with_app(|app| {
                    let hit = app.hit_test(mx, my);
                    let hr = match hit {
                        Hit::RowName(r) | Hit::RowKill(r) | Hit::RowSearch(r) => Some(r),
                        _ => None,
                    };
                    let href = matches!(hit, Hit::Refresh);
                    let hst = matches!(hit, Hit::Sticky);
                    if hr != app.hover_row || href != app.hover_refresh || hst != app.hover_sticky {
                        app.hover_row = hr;
                        app.hover_refresh = href;
                        app.hover_sticky = hst;
                        InvalidateRect(hwnd, null(), 0);
                    }
                });
                0
            }
            WM_LBUTTONDOWN => {
                let mx = (lp as usize & 0xFFFF) as u16 as i16 as i32;
                let my = ((lp as usize >> 16) & 0xFFFF) as u16 as i16 as i32;
                let action = with_app(|app| match app.hit_test(mx, my) {
                    Hit::Refresh => {
                        PostMessageW(app.msg_hwnd, WM_COMMAND, IDM_REFRESH, 0);
                        None
                    }
                    Hit::Sticky => {
                        app.popup.sticky = !app.popup.sticky;
                        InvalidateRect(hwnd, null(), 0);
                        None
                    }
                    Hit::Tab(t) => {
                        app.popup.set_tab(t);
                        app.resize_and_repaint();
                        None
                    }
                    Hit::RowName(vi) => {
                        let vis = app.popup.visible_indices();
                        if let Some(&ri) = vis.get(vi) {
                            let g = &app.popup.groups[ri];
                            if g.is_grouped && g.sub_procs.len() > 1 {
                                app.popup.toggle_expand(vi);
                                app.resize_and_repaint();
                            } else {
                                activate_pid(g.pid);
                            }
                        }
                        None
                    }
                    Hit::RowSearch(vi) => {
                        let vis = app.popup.visible_indices();
                        if let Some(&ri) = vis.get(vi) {
                            open_lookup(&app.popup.groups[ri].name);
                        }
                        None
                    }
                    Hit::SubSearch(vi, si) => {
                        let vis = app.popup.visible_indices();
                        if let Some(&ri) = vis.get(vi) {
                            if let Some(sp) = app.popup.groups[ri].sub_procs.get(si) {
                                open_lookup(&sp.name);
                            }
                        }
                        None
                    }
                    Hit::RowKill(vi) => {
                        let vis = app.popup.visible_indices();
                        vis.get(vi).and_then(|&ri| {
                            let g = &app.popup.groups[ri];
                            if g.is_critical {
                                return None;
                            }
                            let pids: Vec<u32> = g
                                .sub_procs
                                .iter()
                                .flat_map(|sp| sp.pid_list().iter().copied())
                                .collect();
                            let msg = format!(
                                "Kill {} ({} processes, {} MB)?",
                                g.name,
                                g.process_count,
                                g.working_set_mb()
                            );
                            Some((msg, pids))
                        })
                    }
                    Hit::SubKill(vi, si) => {
                        let vis = app.popup.visible_indices();
                        vis.get(vi).and_then(|&ri| {
                            let sp = app.popup.groups[ri].sub_procs.get(si)?;
                            let msg = format!("Kill {} ({} MB)?", sp.name, sp.mem_mb());
                            Some((msg, sp.pid_list().to_vec()))
                        })
                    }
                    Hit::None => None,
                })
                .flatten();
                if let Some((msg, pids)) = action {
                    let wm = to_wide(&msg);
                    let wc = to_wide("RustRAM - Confirm Kill");
                    if MessageBoxW(hwnd, wm.as_ptr(), wc.as_ptr(), MB_YESNO | MB_ICONWARNING)
                        == IDYES
                    {
                        for pid in pids {
                            if pid != 0 {
                                kill_pid(pid);
                            }
                        }
                    }
                }
                0
            }
            WM_ACTIVATE => {
                if (wp & 0xFFFF) == WA_INACTIVE as usize {
                    let should_hide = with_app(|app| {
                        if !app.popup.sticky {
                            app.popup.expanded_row = None;
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                    if should_hide {
                        ShowWindow(hwnd, SW_HIDE);
                        with_app(|app| app.apply_timer());
                    }
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe extern "system" fn msg_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TIMER if wp == TIMER_REFRESH => {
                with_app(|app| {
                    let vis = app.popup_visible();
                    app.refresh(vis);
                });
                0
            }
            WM_POWERBROADCAST if wp as u32 == PBT_POWERSETTINGCHANGE && lp != 0 => {
                let setting = &*(lp as *const POWERBROADCAST_SETTING);
                let val = setting.Data[0];
                with_app(|app| {
                    if setting.PowerSetting.data1 == GUID_CONSOLE_DISPLAY_STATE.data1 {
                        let off = val == 0;
                        if off != app.display_off {
                            app.display_off = off;
                            app.apply_timer();
                        }
                    } else if setting.PowerSetting.data1 == GUID_ACDC_POWER_SOURCE.data1 {
                        let batt = val != 0;
                        if batt != app.on_battery {
                            app.on_battery = batt;
                            app.apply_timer();
                        }
                    }
                });
                1
            }
            WM_TRAYICON => {
                let ev = (lp as usize & 0xFFFF) as u32;
                if ev == WM_LBUTTONUP {
                    let popup_action = with_app(|app| {
                        if app.popup_visible() {
                            app.popup.expanded_row = None;
                            (false, app.popup_hwnd, 0)
                        } else {
                            app.popup.expanded_row = None;
                            app.refresh(true);
                            (true, app.popup_hwnd, app.calc_popup_height())
                        }
                    });
                    if let Some((show, popup_hwnd, h)) = popup_action {
                        if show {
                            let sw = GetSystemMetrics(SM_CXSCREEN);
                            let sh = GetSystemMetrics(SM_CYSCREEN);
                            SetWindowPos(
                                popup_hwnd,
                                HWND_TOPMOST,
                                sw - WINDOW_WIDTH - 12,
                                sh - h - 50,
                                WINDOW_WIDTH,
                                h,
                                0,
                            );
                            InvalidateRect(popup_hwnd, null(), 1);
                            ShowWindow(popup_hwnd, SW_SHOW);
                            SetForegroundWindow(popup_hwnd);
                        } else {
                            ShowWindow(popup_hwnd, SW_HIDE);
                        }
                        with_app(|app| app.apply_timer());
                    }
                } else if ev == WM_RBUTTONUP {
                    let menu = CreatePopupMenu();
                    let ver = to_wide(&format!(
                        "v{} - {}",
                        env!("CARGO_PKG_VERSION"),
                        std::env::consts::ARCH
                    ));
                    let r = to_wide("Refresh");
                    let rs = to_wide("Restart");
                    let tm = to_wide("Task Manager");
                    let ex = to_wide("Exit");
                    AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, ver.as_ptr());
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    AppendMenuW(menu, MF_STRING, IDM_REFRESH, r.as_ptr());
                    AppendMenuW(menu, MF_STRING, IDM_RESTART, rs.as_ptr());
                    AppendMenuW(menu, MF_STRING, IDM_TASKMGR, tm.as_ptr());
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    AppendMenuW(menu, MF_STRING, IDM_EXIT, ex.as_ptr());
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt);
                    SetForegroundWindow(hwnd);
                    TrackPopupMenu(
                        menu,
                        TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                        pt.x,
                        pt.y,
                        0,
                        hwnd,
                        null(),
                    );
                    DestroyMenu(menu);
                }
                0
            }
            WM_COMMAND => {
                match wp & 0xFFFF {
                    IDM_REFRESH => {
                        with_app(|app| app.refresh(true));
                    }
                    IDM_TASKMGR => {
                        let tm = to_wide("C:\\Windows\\System32\\Taskmgr.exe");
                        let mut si: STARTUPINFOW = std::mem::zeroed();
                        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
                        let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
                        CreateProcessW(
                            tm.as_ptr(),
                            null_mut(),
                            null(),
                            null(),
                            0,
                            0,
                            null(),
                            null(),
                            &si,
                            &mut pi,
                        );
                        if !pi.hProcess.is_null() {
                            CloseHandle(pi.hProcess);
                        }
                        if !pi.hThread.is_null() {
                            CloseHandle(pi.hThread);
                        }
                    }
                    IDM_RESTART => {
                        let mut buf = [0u16; MAX_PATH as usize];
                        let hinst = with_app(|app| app.hinst).unwrap_or(null_mut());
                        if GetModuleFileNameW(hinst, buf.as_mut_ptr(), buf.len() as u32) > 0 {
                            let mut si: STARTUPINFOW = std::mem::zeroed();
                            si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
                            let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
                            CreateProcessW(
                                buf.as_ptr(),
                                null_mut(),
                                null(),
                                null(),
                                0,
                                0,
                                null(),
                                null(),
                                &si,
                                &mut pi,
                            );
                            if !pi.hProcess.is_null() {
                                CloseHandle(pi.hProcess);
                            }
                            if !pi.hThread.is_null() {
                                CloseHandle(pi.hThread);
                            }
                        }
                        PostQuitMessage(0);
                    }
                    IDM_EXIT => PostQuitMessage(0),
                    _ => {}
                }
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => {
                let readd =
                    with_app(|app| app.taskbar_msg != 0 && msg == app.taskbar_msg).unwrap_or(false);
                if readd {
                    with_app(|app| {
                        Shell_NotifyIconW(NIM_ADD, &app.nid);
                    });
                    return 0;
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
        }
    }

    pub fn run() {
        unsafe {
            let mname = to_wide("Global\\rustram_single_instance");
            let _m = CreateMutexW(null(), 1, mname.as_ptr());
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return;
            }
            let mut eco = PROCESS_POWER_THROTTLING_STATE {
                Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
                StateMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            };
            SetProcessInformation(
                GetCurrentProcess(),
                ProcessPowerThrottling,
                (&mut eco as *mut PROCESS_POWER_THROTTLING_STATE).cast(),
                std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
            );

            let hinst = GetModuleHandleW(null());
            let mcls = to_wide("rustram_msg");
            let pcls = to_wide("rustram_popup");
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(msg_wnd_proc);
            wc.hInstance = hinst;
            wc.lpszClassName = mcls.as_ptr();
            if RegisterClassExW(&wc) == 0 {
                return;
            }
            let mut pwc: WNDCLASSEXW = std::mem::zeroed();
            pwc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            pwc.lpfnWndProc = Some(popup_wnd_proc);
            pwc.hInstance = hinst;
            pwc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            pwc.lpszClassName = pcls.as_ptr();
            if RegisterClassExW(&pwc) == 0 {
                return;
            }

            let title = to_wide("RustRAM");
            let msg_hwnd = CreateWindowExW(
                0,
                mcls.as_ptr(),
                title.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            let popup_hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                pcls.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_BORDER,
                0,
                0,
                WINDOW_WIDTH,
                200,
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            if msg_hwnd.is_null() || popup_hwnd.is_null() {
                return;
            }

            let taskbar_msg = RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr());
            let tray_icon = create_percent_icon(0);
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = msg_hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            nid.uCallbackMessage = WM_TRAYICON;
            nid.hIcon = tray_icon;
            let tip = to_wide("RustRAM - loading...");
            nid.szTip[..tip.len()].copy_from_slice(&tip);
            Shell_NotifyIconW(NIM_ADD, &nid);

            let mut sps: SYSTEM_POWER_STATUS = std::mem::zeroed();
            let on_battery = GetSystemPowerStatus(&mut sps) != 0 && sps.ACLineStatus == 0;
            let p_disp: HPOWERNOTIFY =
                RegisterPowerSettingNotification(msg_hwnd, &GUID_CONSOLE_DISPLAY_STATE, 0);
            let p_acdc: HPOWERNOTIFY =
                RegisterPowerSettingNotification(msg_hwnd, &GUID_ACDC_POWER_SOURCE, 0);

            APP.with(|c| {
                *c.borrow_mut() = Some(AppState {
                    hinst,
                    msg_hwnd,
                    popup_hwnd,
                    tray_icon,
                    nid,
                    taskbar_msg,
                    on_battery,
                    display_off: false,
                    last_pct: None,
                    last_tip: String::new(),
                    mem: MemoryStatus::default(),
                    popup: PopupModel::default(),
                    hover_row: None,
                    hover_refresh: false,
                    hover_sticky: false,
                    svc_tick: 20,
                });
            });

            with_app(|app| {
                app.refresh(false);
                app.apply_timer();
            });

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            if p_disp != 0 {
                UnregisterPowerSettingNotification(p_disp);
            }
            if p_acdc != 0 {
                UnregisterPowerSettingNotification(p_acdc);
            }
            with_app(|app| {
                KillTimer(app.msg_hwnd, TIMER_REFRESH);
                Shell_NotifyIconW(NIM_DELETE, &app.nid);
                if !app.tray_icon.is_null() {
                    DestroyIcon(app.tray_icon);
                }
                DestroyWindow(app.popup_hwnd);
            });
        }
    }
}
