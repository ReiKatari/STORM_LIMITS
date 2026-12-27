#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod embedded_fonts;
mod models;
mod oauth;
mod quota;
mod storage;
mod taskbar;
mod totp;
mod tray;
mod updater;
mod whenreset;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Window, WindowBuilder};
use tokio::sync::watch;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, GlobalFree, HWND, LPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowTextW, IsIconic, SetForegroundWindow,
    ShowWindow, GWL_EXSTYLE, SW_RESTORE, SW_SHOW, WS_EX_TOOLWINDOW,
};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{WebContext, WebViewBuilder};

use crate::models::{
    AccountRecord, AppSettings, AppStatePayload, UpdateInfo, UserEvent, WhenResetData, WindowKind,
};

const APP_TITLE: &str = "STORM LIMITS";
const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon_128.png");
const GUIDE_MAIN_PNG: &[u8] = include_bytes!("../assets/guide/main.png");
const GUIDE_VAULT_PNG: &[u8] = include_bytes!("../assets/guide/vault.png");
const GUIDE_WHENRESET_PNG: &[u8] = include_bytes!("../assets/guide/whenreset.png");
const GUIDE_SETTINGS_PNG: &[u8] = include_bytes!("../assets/guide/settings.png");
const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_I18N_JS: &str = include_str!("../ui/i18n.js");
const UI_GUIDE_JS: &str = include_str!("../ui/guide.js");
const UI_UNIFORM_ICON_GRID_JS: &str = include_str!("../ui/storm_uniform_icon_grid.js");
const UI_APP_JS: &str = include_str!("../ui/app.js");

#[repr(C)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[repr(C)]
struct ThreadEntry32 {
    dw_size: u32,
    cnt_usage: u32,
    th32_thread_id: u32,
    th32_owner_process_id: u32,
    tp_base_pri: i32,
    tp_delta_pri: i32,
    dw_flags: u32,
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: *mut std::ffi::c_void,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *const std::ffi::c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut std::ffi::c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> *mut std::ffi::c_void;
    fn GetCurrentProcessId() -> u32;
    fn K32GetProcessMemoryInfo(
        process: *mut std::ffi::c_void,
        ppsmem_counters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut std::ffi::c_void;
    fn Thread32First(h_snapshot: *mut std::ffi::c_void, lpte: *mut ThreadEntry32) -> i32;
    fn Thread32Next(h_snapshot: *mut std::ffi::c_void, lpte: *mut ThreadEntry32) -> i32;
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetSaveFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

fn process_telemetry() -> (u64, u32) {
    let ram_mb = unsafe {
        let mut pmc: ProcessMemoryCounters = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            ((pmc.working_set_size as u64) + 524_288) / 1_048_576
        } else {
            0
        }
    };
    let thread_count = unsafe {
        const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;
        let pid = GetCurrentProcessId();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap.is_null() || snap as isize == -1 {
            0
        } else {
            let mut count = 0u32;
            let mut te: ThreadEntry32 = std::mem::zeroed();
            te.dw_size = std::mem::size_of::<ThreadEntry32>() as u32;
            if Thread32First(snap, &mut te) != 0 {
                loop {
                    if te.th32_owner_process_id == pid {
                        count += 1;
                    }
                    if Thread32Next(snap, &mut te) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
            count
        }
    };
    (ram_mb, thread_count)
}

fn pick_backup_file(save: bool, default_name: &str) -> Option<std::path::PathBuf> {
    let mut filter: Vec<u16> = "JSON Backup (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let def_ext: Vec<u16> = "json\0".encode_utf16().collect();
    let mut file_buf = vec![0u16; 1024];
    if save {
        for (i, ch) in default_name.encode_utf16().take(file_buf.len() - 1).enumerate() {
            file_buf[i] = ch;
        }
    }
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

    let mut ofn: OpenFileNameW = unsafe { std::mem::zeroed() };
    ofn.l_struct_size = std::mem::size_of::<OpenFileNameW>() as u32;
    ofn.lpstr_filter = filter.as_mut_ptr();
    ofn.n_filter_index = 1;
    ofn.lpstr_file = file_buf.as_mut_ptr();
    ofn.n_max_file = file_buf.len() as u32;
    ofn.lpstr_def_ext = def_ext.as_ptr();
    ofn.flags = if save {
        OFN_NOCHANGEDIR | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST
    } else {
        OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST
    };

    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if ok == 0 {
        return None;
    }
    let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let s = String::from_utf16_lossy(&file_buf[..len]);
    if s.trim().is_empty() {
        None
    } else {
        Some(std::path::PathBuf::from(s))
    }
}

struct BackendState {
    settings: AppSettings,
    accounts: Vec<AccountRecord>,
    active_account_id: Option<String>,
    whenreset: Option<WhenResetData>,
    is_refreshing: bool,
    oauth_in_progress: bool,
    oauth_cancel_tx: Option<watch::Sender<bool>>,
    app_icon_data_uri: String,
    last_accounts_refresh: Option<Instant>,
    last_whenreset_refresh: Option<Instant>,
    last_update_info: Option<UpdateInfo>,
    startup_notice: Option<(String, String)>,
}

#[derive(Clone)]
struct AppController {
    state: Arc<Mutex<BackendState>>,
    http: reqwest::Client,
    rt: Arc<tokio::runtime::Runtime>,
    proxy: EventLoopProxy<UserEvent>,
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    payload: Value,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn activate_existing_instance() -> bool {
    unsafe {
        let name = to_wide("Local\\STORM_LIMITS_SINGLE_INSTANCE_V1");
        let _mutex = CreateMutexW(ptr::null(), 1, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            unsafe extern "system" fn enum_proc(hwnd: HWND, _lp: LPARAM) -> BOOL {
                let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
                if (ex_style & WS_EX_TOOLWINDOW) != 0 {
                    return 1;
                }
                let mut cls_buf = [0u16; 128];
                let cls_len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
                if cls_len > 0 {
                    let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
                    if cls == "STORM_LIMITS_TRAY_WND" || cls == "STORM_LIMITS_TRAY_MENU_WND" {
                        return 1;
                    }
                }
                let mut buf = [0u16; 128];
                let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
                if len > 0 {
                    let title = String::from_utf16_lossy(&buf[..len as usize]);
                    if title.starts_with("STORM LIMITS") {
                        if IsIconic(hwnd) != 0 {
                            ShowWindow(hwnd, SW_RESTORE);
                        } else {
                            ShowWindow(hwnd, SW_SHOW);
                        }
                        SetForegroundWindow(hwnd);
                        return 0;
                    }
                }
                1
            }
            EnumWindows(Some(enum_proc), 0);
            return true;
        }
    }
    false
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn compute_normal_geometry(window: &Window) -> (LogicalSize<f64>, Option<LogicalPosition<f64>>) {
    let monitor = window
        .current_monitor()
        .or_else(|| window.primary_monitor());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let phys = m.size();
        let lw = phys.width as f64 / scale;
        let lh = phys.height as f64 / scale;
        let max_w = (lw - 40.0).max(1140.0);
        let max_h = (lh - 60.0).max(680.0);
        let w = (lw * 0.86).clamp(1280.0, 1360.0).min(max_w);
        let h = (lh * 0.86).clamp(800.0, 880.0).min(max_h);
        let pos = m.position();
        let x = (pos.x as f64 / scale) + (lw - w) / 2.0;
        let y = (pos.y as f64 / scale) + (lh - h) / 2.0;
        return (
            LogicalSize::new(w, h),
            Some(LogicalPosition::new(x.max(0.0), y.max(0.0))),
        );
    }
    (LogicalSize::new(1280.0, 800.0), None)
}

fn apply_dwm_window_attributes(hwnd: isize, theme: &str) {
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
        let dark: i32 = if theme == "day" { 0 } else { 1 };
        let _ = DwmSetWindowAttribute(
            hwnd as HWND,
            20,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2
        let corner_round: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd as HWND,
            33,
            &corner_round as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn is_saved_rect_visible(window: &Window, x: i32, y: i32, w: u32, h: u32) -> bool {
    if w < 1140 || h < 680 || w > 7680 || h > 4320 {
        return false;
    }
    let cx = x + (w as i32) / 2;
    let cy = y + (h as i32) / 2;
    for m in window.available_monitors() {
        let pos = m.position();
        let sz = m.size();
        if cx >= pos.x && cx <= pos.x + sz.width as i32 && cy >= pos.y && cy <= pos.y + sz.height as i32 {
            return true;
        }
    }
    false
}

fn apply_saved_window_geometry(window: &Window, settings: &AppSettings) {
    if settings.compact_mode {
        apply_window_mode(window, true, settings.always_on_top);
        return;
    }
    window.set_always_on_top(settings.always_on_top);
    window.set_min_inner_size(Some(LogicalSize::new(1140.0, 680.0)));
    if let (Some(x), Some(y), Some(w), Some(h)) = (settings.win_x, settings.win_y, settings.win_w, settings.win_h) {
        if is_saved_rect_visible(window, x, y, w, h) {
            window.set_inner_size(tao::dpi::PhysicalSize::new(w, h));
            window.set_outer_position(tao::dpi::PhysicalPosition::new(x, y));
            if settings.win_maximized {
                window.set_maximized(true);
            }
            return;
        }
    }
    let (sz, pos) = compute_normal_geometry(window);
    window.set_inner_size(sz);
    if let Some(p) = pos {
        window.set_outer_position(p);
    }
    if settings.win_maximized {
        window.set_maximized(true);
    }
}

fn persist_window_geometry(window: &Window, state: &Arc<Mutex<BackendState>>) {
    let is_max = window.is_maximized();
    let is_min = window.is_minimized();
    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
    if st.settings.compact_mode || is_min {
        return;
    }
    let mut changed = st.settings.win_maximized != is_max;
    st.settings.win_maximized = is_max;
    if !is_max {
        if let Ok(pos) = window.outer_position() {
            let sz = window.inner_size();
            if sz.width >= 1140 && sz.height >= 680 {
                if st.settings.win_x != Some(pos.x)
                    || st.settings.win_y != Some(pos.y)
                    || st.settings.win_w != Some(sz.width)
                    || st.settings.win_h != Some(sz.height)
                {
                    st.settings.win_x = Some(pos.x);
                    st.settings.win_y = Some(pos.y);
                    st.settings.win_w = Some(sz.width);
                    st.settings.win_h = Some(sz.height);
                    changed = true;
                }
            }
        }
    }
    if changed {
        let snapshot = st.settings.clone();
        drop(st);
        let _ = storage::save_settings(&snapshot);
    }
}

fn apply_window_mode(window: &Window, compact: bool, always_on_top: bool) {
    window.set_always_on_top(always_on_top || compact);
    if compact {
        let _ = window.set_maximized(false);
        window.set_min_inner_size(Some(LogicalSize::new(380.0, 520.0)));
        window.set_inner_size(LogicalSize::new(440.0, 640.0));
    } else {
        window.set_min_inner_size(Some(LogicalSize::new(1140.0, 680.0)));
        let (sz, pos) = compute_normal_geometry(window);
        window.set_inner_size(sz);
        if let Some(p) = pos {
            window.set_outer_position(p);
        }
    }
}

impl AppController {
    fn snapshot_payload(&self) -> AppStatePayload {
        let st = self.state.lock().unwrap();
        let now = Utc::now();
        let today = chrono::Local::now().date_naive();
        let now_unix = now.timestamp().max(0) as u64;
        let nearest_reset = quota::compute_nearest_reset(&st.accounts, now);
        let soonest_expiry = models::compute_soonest_expiry(&st.accounts, today);
        let soonest_password_remind = models::compute_soonest_password_remind(&st.accounts, today);
        let active_id = st
            .active_account_id
            .clone()
            .filter(|id| st.accounts.iter().any(|a| &a.id == id))
            .or_else(|| st.accounts.first().map(|a| a.id.clone()));

        let accounts = st
            .accounts
            .iter()
            .map(|a| {
                let mut view = a.to_public_view(today);
                if let Some(ref enc_totp) = a.encrypted_totp_secret {
                    if !enc_totp.is_empty() {
                        if let Ok(sec) = storage::dpapi_decrypt(enc_totp) {
                            if let Ok(snap) = totp::generate_totp(&sec, now_unix) {
                                view.totp_code = Some(snap.code_formatted);
                                view.totp_next_code = Some(snap.next_code_formatted);
                                view.totp_window_end_unix = Some(snap.window_end_unix);
                            }
                        }
                    }
                }
                view
            })
            .collect();

        let (ram_mb, thread_count) = process_telemetry();
        AppStatePayload {
            version: env!("CARGO_PKG_VERSION").to_string(),
            os_language: storage::detect_os_language(),
            is_portable: storage::is_portable_mode(),
            data_dir: storage::app_data_dir().to_string_lossy().to_string(),
            ram_mb,
            thread_count,
            settings: st.settings.clone(),
            accounts,
            active_account_id: active_id,
            nearest_reset,
            soonest_expiry,
            soonest_password_remind,
            whenreset: st.whenreset.clone(),
            is_refreshing: st.is_refreshing,
            oauth_in_progress: st.oauth_in_progress,
            app_icon_data_uri: st.app_icon_data_uri.clone(),
        }
    }

    fn push_state(&self) {
        let payload = self.snapshot_payload();
        let _ = self.proxy.send_event(UserEvent::PushState(Box::new(payload)));
    }

    fn send_toast(&self, kind: &str, text: &str) {
        let _ = self.proxy.send_event(UserEvent::ToastMessage {
            kind: kind.to_string(),
            text: text.to_string(),
        });
    }

    fn spawn_refresh_all(&self, force_whenreset: bool) {
        {
            let mut st = self.state.lock().unwrap();
            if st.is_refreshing {
                return;
            }
            st.is_refreshing = true;
            st.last_accounts_refresh = Some(Instant::now());
            if force_whenreset {
                st.last_whenreset_refresh = Some(Instant::now());
            }
        }
        self.push_state();

        let ctrl = self.clone();
        self.rt.spawn(async move {
            let (mut accounts, settings, last_seen) = {
                let st = ctrl.state.lock().unwrap();
                (
                    st.accounts.clone(),
                    st.settings.clone(),
                    st.settings.last_seen_global_reset.clone(),
                )
            };

            let sem = Arc::new(tokio::sync::Semaphore::new(4));
            let mut tasks = Vec::new();
            for mut acc in accounts.drain(..) {
                let http = ctrl.http.clone();
                let sets = settings.clone();
                let sem_cl = Arc::clone(&sem);
                tasks.push(tokio::spawn(async move {
                    let _permit = sem_cl.acquire_owned().await;
                    let _ = quota::refresh_account(&http, &mut acc, &sets).await;
                    acc
                }));
            }

            let wr_fut = whenreset::fetch_whenreset(
                &ctrl.http,
                last_seen.as_deref(),
                force_whenreset,
            );

            let mut updated_accounts = Vec::with_capacity(tasks.len());
            for t in tasks {
                if let Ok(acc) = t.await {
                    updated_accounts.push(acc);
                }
            }
            let wr = wr_fut.await;

            {
                let mut st = ctrl.state.lock().unwrap();
                // Preserve any newly added/renamed accounts while merging refreshed snapshots
                let mut any_updated = false;
                for u in updated_accounts {
                    if let Some(existing) = st.accounts.iter_mut().find(|a| a.id == u.id) {
                        existing.tier = u.tier;
                        existing.project_id = u.project_id;
                        existing.last_snapshot = u.last_snapshot;
                        existing.last_error = u.last_error;
                        existing.manual_5h_reset = u.manual_5h_reset;
                        existing.manual_weekly_reset = u.manual_weekly_reset;
                        existing.manual_5h_remaining = u.manual_5h_remaining;
                        existing.manual_weekly_remaining = u.manual_weekly_remaining;
                        existing.override_5h_reset = u.override_5h_reset;
                        existing.override_5h_remaining = u.override_5h_remaining;
                        existing.override_weekly_reset = u.override_weekly_reset;
                        existing.override_weekly_remaining = u.override_weekly_remaining;
                        any_updated = true;
                    }
                }
                if any_updated && !st.accounts.is_empty() {
                    let _ = storage::save_accounts(&st.accounts);
                }
                st.whenreset = Some(wr);
                st.is_refreshing = false;
                st.last_whenreset_refresh = Some(Instant::now());
            }
            ctrl.push_state();
        });
    }

    fn spawn_refresh_single(&self, account_id: String) {
        {
            let mut st = self.state.lock().unwrap();
            st.is_refreshing = true;
        }
        self.push_state();

        let ctrl = self.clone();
        self.rt.spawn(async move {
            let (acc_opt, settings) = {
                let st = ctrl.state.lock().unwrap();
                (
                    st.accounts.iter().find(|a| a.id == account_id).cloned(),
                    st.settings.clone(),
                )
            };

            if let Some(mut acc) = acc_opt {
                let res = quota::refresh_account(&ctrl.http, &mut acc, &settings).await;
                if let Err(ref e) = res {
                    ctrl.send_toast("error", e);
                }
                let mut st = ctrl.state.lock().unwrap();
                let mut found = false;
                if let Some(existing) = st.accounts.iter_mut().find(|a| a.id == acc.id) {
                    *existing = acc;
                    found = true;
                }
                if found && !st.accounts.is_empty() {
                    let _ = storage::save_accounts(&st.accounts);
                }
            }

            {
                let mut st = ctrl.state.lock().unwrap();
                st.is_refreshing = false;
            }
            ctrl.push_state();
        });
    }

    fn spawn_refresh_whenreset(&self, force: bool) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let last_seen = {
                let mut st = ctrl.state.lock().unwrap();
                if force {
                    st.is_refreshing = true;
                }
                st.settings.last_seen_global_reset.clone()
            };
            if force {
                ctrl.push_state();
            }
            let wr = whenreset::fetch_whenreset(&ctrl.http, last_seen.as_deref(), force).await;
            {
                let mut st = ctrl.state.lock().unwrap();
                st.whenreset = Some(wr);
                st.last_whenreset_refresh = Some(Instant::now());
                if force {
                    st.is_refreshing = false;
                }
            }
            ctrl.push_state();
        });
    }

    fn spawn_oauth_login(&self) {
        let (settings, rx) = {
            let mut st = self.state.lock().unwrap();
            if st.oauth_in_progress {
                return;
            }
            let (tx, rx) = watch::channel(false);
            st.oauth_in_progress = true;
            st.oauth_cancel_tx = Some(tx);
            (st.settings.clone(), rx)
        };
        self.push_state();

        let ctrl = self.clone();
        self.rt.spawn(async move {
            match oauth::start_google_login(&ctrl.http, &settings, rx).await {
                Ok((mut account, access_token)) => {
                    let _ = quota::refresh_account_with_token(
                        &ctrl.http,
                        &mut account,
                        &access_token,
                    )
                    .await;
                    let email = account.email.clone();
                    let acc_id = account.id.clone();
                    let save_err = {
                        let mut st = ctrl.state.lock().unwrap();
                        if let Some(pos) = st
                            .accounts
                            .iter()
                            .position(|a| a.id == acc_id || a.email.eq_ignore_ascii_case(&email))
                        {
                            // Keep custom alias, vault credentials, and overrides if re-authenticating same account
                            let prev = &st.accounts[pos];
                            account.alias = prev.alias.clone();
                            account.vault_login = prev.vault_login.clone();
                            account.recovery_email = prev.recovery_email.clone();
                            account.encrypted_password = prev.encrypted_password.clone();
                            account.password_remind_at = prev.password_remind_at.clone();
                            account.encrypted_totp_secret = prev.encrypted_totp_secret.clone();
                            account.expires_at = prev.expires_at.clone();
                            account.comment = prev.comment.clone();
                            account.custom_tier = prev.custom_tier.clone();
                            account.override_5h_reset = prev.override_5h_reset;
                            account.override_5h_remaining = prev.override_5h_remaining;
                            account.override_weekly_reset = prev.override_weekly_reset;
                            account.override_weekly_remaining = prev.override_weekly_remaining;
                            quota::apply_overrides(&mut account, Utc::now());
                            st.accounts[pos] = account;
                        } else {
                            st.accounts.push(account);
                        }
                        st.active_account_id = Some(acc_id);
                        st.oauth_in_progress = false;
                        st.oauth_cancel_tx = None;
                        storage::save_accounts(&st.accounts).err()
                    };
                    if let Some(err) = save_err {
                        ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                    }
                    let eff_lang = storage::resolve_effective_language(&settings.language);
                    let added_msg = match eff_lang.as_str() {
                        "ru" => format!("Аккаунт добавлен: {email}"),
                        "de" => format!("Konto hinzugefuegt: {email}"),
                        "fr" => format!("Compte ajoute: {email}"),
                        "es" => format!("Cuenta agregada: {email}"),
                        "it" => format!("Account aggiunto: {email}"),
                        "pt-BR" => format!("Conta adicionada: {email}"),
                        "zh" => format!("已添加账号: {email}"),
                        "ja" => format!("アカウントを追加しました: {email}"),
                        "hi" => format!("खाता जोड़ा गया: {email}"),
                        _ => format!("Account added: {email}"),
                    };
                    ctrl.send_toast("success", &added_msg);
                    ctrl.push_state();
                }
                Err(e) => {
                    {
                        let mut st = ctrl.state.lock().unwrap();
                        st.oauth_in_progress = false;
                        st.oauth_cancel_tx = None;
                    }
                    ctrl.send_toast("error", &e);
                    ctrl.push_state();
                }
            }
        });
    }
    fn spawn_check_updates(&self, manual: bool) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let info = updater::check_for_updates(&ctrl.http).await;
            let skipped = {
                let mut st = ctrl.state.lock().unwrap();
                st.last_update_info = Some(info.clone());
                st.settings.skipped_update_version.clone()
            };
            if !manual {
                if !info.has_update {
                    return;
                }
                if skipped.as_deref() == Some(info.latest_version.as_str()) {
                    return;
                }
            }
            let _ = ctrl.proxy.send_event(UserEvent::UpdateCheckDone {
                info: Box::new(info),
                manual,
            });
        });
    }

    fn spawn_download_update(&self, url_override: Option<String>, asset_override: Option<String>) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let mut info = match ctrl.state.lock().unwrap().last_update_info.clone() {
                Some(i) => i,
                None => {
                    ctrl.send_toast("error", "No update metadata available");
                    let _ = ctrl.proxy.send_event(UserEvent::EvalJs(
                        "window.__stormUpdateDownloadError && window.__stormUpdateDownloadError('No metadata');".to_string(),
                    ));
                    return;
                }
            };
            if let Some(u) = url_override.filter(|s| !s.trim().is_empty()) {
                info.download_url = u;
            }
            if let Some(a) = asset_override.filter(|s| !s.trim().is_empty()) {
                info.asset_name = a;
            }
            let proxy_prog = ctrl.proxy.clone();
            match updater::download_installer(&ctrl.http, &info, move |downloaded, total, pct| {
                let _ = proxy_prog.send_event(UserEvent::UpdateProgress {
                    downloaded,
                    total,
                    pct,
                });
            })
            .await
            {
                Ok(installer_path) => {
                    if let Err(e) = open::that(&installer_path) {
                        ctrl.send_toast("error", &format!("Failed to launch installer: {e}"));
                        let _ = ctrl.proxy.send_event(UserEvent::EvalJs(
                            "window.__stormUpdateDownloadError && window.__stormUpdateDownloadError('Launch failed');".to_string(),
                        ));
                    } else {
                        tokio::time::sleep(Duration::from_millis(600)).await;
                        let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
                    }
                }
                Err(e) => {
                    ctrl.send_toast("error", &e);
                    let e_json = serde_json::to_string(&e).unwrap_or_else(|_| "\"Error\"".into());
                    let _ = ctrl.proxy.send_event(UserEvent::EvalJs(format!(
                        "window.__stormUpdateDownloadError && window.__stormUpdateDownloadError({e_json});"
                    )));
                }
            }
        });
    }
}

fn format_short_duration(secs: i64, lang: &str) -> String {
    let s = secs.max(0);
    let d = s / 86400;
    let h = (s % 86400) / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    let (d_lbl, h_lbl, m_lbl) = match lang {
        "ru" | "uk" | "be" => ("д", "ч", "м"),
        "de" => ("T", "Std", "Min"),
        "fr" => ("j", "h", "m"),
        "zh" => ("天", "时", "分"),
        "ja" => ("日", "時", "分"),
        _ => ("d", "h", "m"),
    };
    if d > 0 {
        format!("{d}{d_lbl} {h:02}{h_lbl} {m:02}{m_lbl}")
    } else if h > 0 {
        format!("{h:02}:{m:02}:{sec:02}")
    } else {
        format!("00:{m:02}:{sec:02}")
    }
}

fn format_window_tag(kind: WindowKind, lang: &str) -> &'static str {
    match (kind, lang) {
        (WindowKind::FiveHour, "ru" | "uk" | "be") => "5ч",
        (WindowKind::Weekly, "ru" | "uk" | "be") => "7д",
        (WindowKind::FiveHour, "de") => "5Std",
        (WindowKind::Weekly, "de") => "7T",
        (WindowKind::FiveHour, _) => "5h",
        (WindowKind::Weekly, _) => "7d",
        (WindowKind::Other, _) => "Q",
    }
}

fn format_tray_tooltip(accounts: &[AccountRecord], lang: &str) -> String {
    let now = Utc::now();
    if let Some(nr) = quota::compute_nearest_reset(accounts, now) {
        let secs = (nr.reset_time - now).num_seconds().max(0);
        let timer = format_short_duration(secs, lang);
        let kind = format_window_tag(nr.window_kind, lang);
        let pct = (nr.remaining_fraction * 100.0).round() as i32;
        let prefix = match lang {
            "ru" => "Ближайший",
            "uk" => "Найближчий",
            "be" => "Бліжэйшы",
            _ => "Next",
        };
        format!(
            "{APP_TITLE}\n{prefix}: {timer} ({kind}, {pct}%) - {}",
            nr.account_label
        )
    } else {
        APP_TITLE.to_string()
    }
}

fn format_taskbar_tooltip() -> &'static str {
    APP_TITLE
}

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let app_id = to_wide("STORM.LIMITS");
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }

    if activate_existing_instance() {
        return;
    }

    let settings = storage::load_settings();
    let eff_boot_lang = storage::resolve_effective_language(&settings.language);
    let load_report = storage::load_accounts_with_recovery();
    let mut accounts = load_report.accounts;
    let startup_notice = if let Some(ref src) = load_report.recovered_from {
        let count = accounts.len();
        let msg = if eff_boot_lang == "ru" {
            format!("Аккаунты автоматически восстановлены из {src} ({count})")
        } else {
            format!("Accounts automatically recovered from {src} ({count})")
        };
        Some(("success".to_string(), msg))
    } else if load_report.load_error.is_some() {
        let qname = load_report
            .quarantined_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("accounts.corrupt.json");
        let msg = if eff_boot_lang == "ru" {
            format!("Поврежденный файл аккаунтов сохранен в {qname} (резервная копия не найдена)")
        } else {
            format!("Corrupted accounts file saved to {qname} (no backup found)")
        };
        Some(("error".to_string(), msg))
    } else {
        None
    };
    let now = Utc::now();
    for acc in &mut accounts {
        if acc.is_manual {
            quota::refresh_manual_account(acc, now);
        } else {
            if let Some(ref mut snap) = acc.last_snapshot {
                quota::reconcile_snapshot(snap);
            }
            quota::apply_overrides(acc, now);
        }
    }
    let mut cached_whenreset = storage::load_whenreset_cache();
    if let Some(ref mut wr) = cached_whenreset {
        whenreset::apply_alert_flags(wr, settings.last_seen_global_reset.as_deref(), now);
    }
    let active_account_id = accounts.first().map(|a| a.id.clone());
    let app_icon_data_uri = format!("data:image/png;base64,{}", B64.encode(ICON_PNG_BYTES));
    let bundled_html = Arc::new(
        UI_INDEX_HTML
            .replace(
                "<!--STORM_CSS-->",
                &format!("<style>\n{}\n{UI_STYLES_CSS}\n</style>", embedded_fonts::UI_FONTS_CSS),
            )
            .replace(
                "<!--STORM_JS-->",
                &format!(
                    "<script>\n{UI_I18N_JS}\n</script>\n<script>\n{UI_UNIFORM_ICON_GRID_JS}\n</script>\n<script>\n{UI_GUIDE_JS}\n</script>\n<script>\n{UI_APP_JS}\n</script>"
                ),
            )
            .replace("src=\"/icon.png\"", &format!("src=\"{app_icon_data_uri}\"")),
    );

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .expect("Failed to start Tokio runtime"),
    );

    let http = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .build()
        .expect("Failed to build HTTP client");

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let init_eff_lang = storage::resolve_effective_language(&settings.language);
    let tray_handle = tray::spawn_tray(
        proxy.clone(),
        &settings.theme,
        &settings.accent,
        &init_eff_lang,
    );

    let state = Arc::new(Mutex::new(BackendState {
        settings: settings.clone(),
        accounts,
        active_account_id,
        whenreset: cached_whenreset,
        is_refreshing: false,
        oauth_in_progress: false,
        oauth_cancel_tx: None,
        app_icon_data_uri,
        last_accounts_refresh: None,
        last_whenreset_refresh: None,
        last_update_info: None,
        startup_notice,
    }));

    let ctrl = AppController {
        state: Arc::clone(&state),
        http,
        rt: Arc::clone(&rt),
        proxy: proxy.clone(),
    };

    let mut wb = WindowBuilder::new()
        .with_title(APP_TITLE)
        .with_decorations(false)
        .with_transparent(false)
        .with_visible(false);
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("Failed to create main window");
    let win_hwnd = window.hwnd();
    apply_dwm_window_attributes(win_hwnd, &settings.theme);
    apply_saved_window_geometry(&window, &settings);

    let taskbar_ctrl = taskbar::TaskbarController::new();
    {
        let st = state.lock().unwrap();
        let eff_lang = storage::resolve_effective_language(&st.settings.language);
        let tray_tip = format_tray_tooltip(&st.accounts, &eff_lang);
        tray_handle.update_tooltip(&tray_tip);
        taskbar_ctrl.set_thumbnail_tooltip(win_hwnd, format_taskbar_tooltip());
    }

    let ipc_ctrl = ctrl.clone();
    let html_for_proto = Arc::clone(&bundled_html);
    let mut web_context = WebContext::new(Some(storage::webview_data_dir()));
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color(models::theme_bg_rgba(&settings.theme))
        .with_custom_protocol("storm".to_string(), move |_id, request| {
            let path = request.uri().path();
            let (mime, body): (&str, Vec<u8>) = match path {
                "/styles.css" => ("text/css; charset=utf-8", UI_STYLES_CSS.as_bytes().to_vec()),
                "/storm_uniform_icon_grid.js" => (
                    "application/javascript; charset=utf-8",
                    UI_UNIFORM_ICON_GRID_JS.as_bytes().to_vec(),
                ),
                "/app.js" => (
                    "application/javascript; charset=utf-8",
                    UI_APP_JS.as_bytes().to_vec(),
                ),
                "/icon.png" => ("image/png", ICON_PNG_BYTES.to_vec()),
                "/guide/main.png" => ("image/png", GUIDE_MAIN_PNG.to_vec()),
                "/guide/vault.png" => ("image/png", GUIDE_VAULT_PNG.to_vec()),
                "/guide/whenreset.png" => ("image/png", GUIDE_WHENRESET_PNG.to_vec()),
                "/guide/settings.png" => ("image/png", GUIDE_SETTINGS_PNG.to_vec()),
                p if p.starts_with("/fonts/") => {
                    if let Some(bytes) = embedded_fonts::get_font(p) {
                        ("font/woff2", bytes.to_vec())
                    } else {
                        ("text/plain; charset=utf-8", Vec::new())
                    }
                }
                _ => ("text/html; charset=utf-8", html_for_proto.as_bytes().to_vec()),
            };
            Response::builder()
                .status(200)
                .header(CONTENT_TYPE, mime)
                .body(body.into())
                .unwrap()
        })
        .with_url("http://storm.localhost/index.html")
        .with_ipc_handler(move |req| {
            let body = req.body();
            let Ok(msg) = serde_json::from_str::<IpcMessage>(body) else {
                return;
            };
            handle_ipc(&ipc_ctrl, msg);
        })
        .build(&window)
        .expect("Failed to build WebView2");

    // Safety fallback to reveal window even if WebView2 init takes longer than usual
    let show_proxy = proxy.clone();
    rt.spawn(async move {
        tokio::time::sleep(Duration::from_millis(2400)).await;
        let _ = show_proxy.send_event(UserEvent::UiReady);
    });

    // Silent background update check 2s after startup (if enabled)
    if settings.auto_check_updates {
        let upd_ctrl = ctrl.clone();
        rt.spawn(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            upd_ctrl.spawn_check_updates(false);
        });
    }

    // Periodic background refresh & tooltip loop
    let bg_ctrl = ctrl.clone();
    rt.spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        bg_ctrl.spawn_refresh_all(false);

        let mut ticker = tokio::time::interval(Duration::from_secs(10));
        loop {
            ticker.tick().await;
            let (should_acc, should_wr) = {
                let st = bg_ctrl.state.lock().unwrap();
                let iv = st.settings.refresh_interval_secs.max(60);
                let acc_due = st
                    .last_accounts_refresh
                    .map(|t| t.elapsed() >= Duration::from_secs(iv))
                    .unwrap_or(true);
                let wr_due = st
                    .last_whenreset_refresh
                    .map(|t| t.elapsed() >= Duration::from_secs(900))
                    .unwrap_or(true);
                (acc_due, wr_due)
            };
            if should_acc {
                bg_ctrl.spawn_refresh_all(false);
            } else if should_wr {
                bg_ctrl.spawn_refresh_whenreset(false);
            } else {
                let _ = bg_ctrl.proxy.send_event(UserEvent::UpdateTooltips);
            }
        }
    });

    let mut shown_once = false;
    event_loop.run(move |event, _, control_flow| {
        let _ = &web_context;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let is_max = window.is_maximized();
                let _ = webview.evaluate_script(&format!(
                    "window.__stormWindowState && window.__stormWindowState({{maximized:{is_max}}});"
                ));
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                persist_window_geometry(&window, &ctrl.state);
                let close_to_tray = ctrl.state.lock().unwrap_or_else(|e| e.into_inner()).settings.close_to_tray;
                if close_to_tray {
                    window.set_visible(false);
                } else {
                    let _ = webview.evaluate_script(
                        "window.__stormRequestExit && window.__stormRequestExit();",
                    );
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::UiReady => {
                    if !shown_once {
                        shown_once = true;
                        window.set_visible(true);
                        window.set_focus();
                    }
                }
                UserEvent::ShowWindow => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_title(APP_TITLE);
                    window.set_focus();
                }
                UserEvent::HideToTray => {
                    persist_window_geometry(&window, &ctrl.state);
                    let close_to_tray = ctrl.state.lock().unwrap_or_else(|e| e.into_inner()).settings.close_to_tray;
                    if close_to_tray {
                        window.set_visible(false);
                    } else {
                        let _ = webview.evaluate_script(
                            "window.__stormRequestExit && window.__stormRequestExit();",
                        );
                    }
                }
                UserEvent::MinimizeWindow => {
                    window.set_title(APP_TITLE);
                    window.set_minimized(true);
                }
                UserEvent::ToggleMaximizeWindow => {
                    let next_max = !window.is_maximized();
                    window.set_maximized(next_max);
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormWindowState && window.__stormWindowState({{maximized:{next_max}}});"
                    ));
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::ApplyWindowMode {
                    compact,
                    always_on_top,
                } => {
                    apply_window_mode(&window, compact, always_on_top);
                }
                UserEvent::ToggleCompact => {
                    let (compact, top) = {
                        let mut st = ctrl.state.lock().unwrap();
                        st.settings.compact_mode = !st.settings.compact_mode;
                        let _ = storage::save_settings(&st.settings);
                        (st.settings.compact_mode, st.settings.always_on_top)
                    };
                    apply_window_mode(&window, compact, top);
                    shown_once = true;
                    window.set_visible(true);
                    window.set_focus();
                    ctrl.push_state();
                }
                UserEvent::RefreshAll => {
                    ctrl.spawn_refresh_all(true);
                }
                UserEvent::OpenAbout => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_title(APP_TITLE);
                    window.set_focus();
                    let _ = webview.evaluate_script(
                        "window.__stormOpenAbout && window.__stormOpenAbout();",
                    );
                }
                UserEvent::CheckUpdates => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_title(APP_TITLE);
                    window.set_focus();
                    ctrl.spawn_check_updates(true);
                }
                UserEvent::UpdateCheckDone { info, manual } => {
                    if let Ok(json) = serde_json::to_string(&*info) {
                        let m = if manual { "true" } else { "false" };
                        let script = format!(
                            "window.__stormOnUpdateChecked && window.__stormOnUpdateChecked({json}, {m});"
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::UpdateProgress {
                    downloaded,
                    total,
                    pct,
                } => {
                    let script = format!(
                        "window.__stormOnUpdateProgress && window.__stormOnUpdateProgress({downloaded}, {total}, {pct});"
                    );
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::ExitApp => {
                    persist_window_geometry(&window, &ctrl.state);
                    tray_handle.shutdown();
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::UpdateTooltips => {
                    let tray_tip = {
                        let st = ctrl.state.lock().unwrap();
                        let eff_lang = storage::resolve_effective_language(&st.settings.language);
                        format_tray_tooltip(&st.accounts, &eff_lang)
                    };
                    tray_handle.update_tooltip(&tray_tip);
                    taskbar_ctrl.set_thumbnail_tooltip(win_hwnd, format_taskbar_tooltip());
                    window.set_title(APP_TITLE);
                }
                UserEvent::PushState(payload) => {
                    apply_dwm_window_attributes(win_hwnd, &payload.settings.theme);
                    let eff_lang = storage::resolve_effective_language(&payload.settings.language);
                    tray_handle.update_theme(
                        &payload.settings.theme,
                        &payload.settings.accent,
                        &eff_lang,
                    );
                    let tray_tip = {
                        let st = ctrl.state.lock().unwrap();
                        format_tray_tooltip(&st.accounts, &eff_lang)
                    };
                    tray_handle.update_tooltip(&tray_tip);
                    taskbar_ctrl.set_thumbnail_tooltip(win_hwnd, format_taskbar_tooltip());
                    window.set_title(APP_TITLE);

                    let compact = payload.settings.compact_mode;
                    let top = payload.settings.always_on_top;
                    window.set_always_on_top(top || compact);

                    if let Ok(json) = serde_json::to_string(&*payload) {
                        let script = format!("window.__stormReceiveState && window.__stormReceiveState({json});");
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::EvalJs(script) => {
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::ToastMessage { kind, text } => {
                    let k_json = serde_json::to_string(&kind).unwrap_or_else(|_| "\"info\"".into());
                    let t_json = serde_json::to_string(&text).unwrap_or_else(|_| "\"\"".into());
                    let script = format!(
                        "window.__stormToast && window.__stormToast({k_json}, {t_json});"
                    );
                    let _ = webview.evaluate_script(&script);
                }
            },
            _ => {}
        }
    });
}

fn handle_ipc(ctrl: &AppController, msg: IpcMessage) {
    match msg.cmd.as_str() {
        "init" => {
            ctrl.push_state();
        }
        "ui_ready" => {
            let _ = ctrl.proxy.send_event(UserEvent::UiReady);
            let notice = {
                let mut st = ctrl.state.lock().unwrap();
                st.startup_notice.take()
            };
            if let Some((kind, text)) = notice {
                ctrl.send_toast(&kind, &text);
            }
        }
        "window_minimize" => {
            let _ = ctrl.proxy.send_event(UserEvent::MinimizeWindow);
        }
        "window_toggle_maximize" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleMaximizeWindow);
        }
        "window_hide_to_tray" => {
            let _ = ctrl.proxy.send_event(UserEvent::HideToTray);
        }
        "window_drag" => {
            let _ = ctrl.proxy.send_event(UserEvent::DragWindow);
        }
        "window_toggle_compact" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleCompact);
        }
        "oauth_start" => {
            ctrl.spawn_oauth_login();
        }
        "oauth_cancel" => {
            let mut st = ctrl.state.lock().unwrap();
            if let Some(tx) = st.oauth_cancel_tx.take() {
                let _ = tx.send(true);
            }
            st.oauth_in_progress = false;
            drop(st);
            ctrl.push_state();
        }
        "select_account" => {
            if let Some(id) = msg.payload.get("id").and_then(|x| x.as_str()) {
                let mut st = ctrl.state.lock().unwrap();
                st.active_account_id = Some(id.to_string());
                drop(st);
                ctrl.push_state();
            }
        }
        "rename_account" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let alias = msg.payload.get("alias").and_then(|x| x.as_str()).map(|s| s.trim().to_string());
            if !id.is_empty() {
                let save_err = {
                    let mut st = ctrl.state.lock().unwrap();
                    if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                        acc.alias = alias.filter(|s| !s.is_empty());
                    }
                    storage::save_accounts(&st.accounts).err()
                };
                if let Some(err) = save_err {
                    ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                }
                ctrl.push_state();
            }
        }
        "delete_account" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let save_err = {
                    let mut st = ctrl.state.lock().unwrap();
                    st.accounts.retain(|a| a.id != id);
                    if st.active_account_id.as_deref() == Some(id) {
                        st.active_account_id = st.accounts.first().map(|a| a.id.clone());
                    }
                    storage::save_accounts_allow_empty(&st.accounts).err()
                };
                if let Some(err) = save_err {
                    ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                }
                ctrl.push_state();
            }
        }
        "add_manual_account" => {
            let label = msg
                .payload
                .get("label")
                .and_then(|x| x.as_str())
                .unwrap_or("Manual Account")
                .trim()
                .to_string();
            let email = msg
                .payload
                .get("email")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let tier = msg
                .payload
                .get("tier")
                .and_then(|x| x.as_str())
                .unwrap_or("Gemini Pro")
                .trim()
                .to_string();
            let tier = if tier.is_empty() {
                "Gemini Pro".to_string()
            } else {
                tier
            };
            let rem_5h = msg
                .payload
                .get("five_hour_percent")
                .and_then(|x| x.as_f64())
                .map(|p| (p / 100.0).clamp(0.0, 1.0));
            let rem_w = msg
                .payload
                .get("weekly_percent")
                .and_then(|x| x.as_f64())
                .map(|p| (p / 100.0).clamp(0.0, 1.0));
            let mins_5h = msg.payload.get("five_hour_minutes").and_then(|x| x.as_i64());
            let hours_w = msg.payload.get("weekly_hours").and_then(|x| x.as_i64());

            let now = Utc::now();
            let r5: Option<DateTime<Utc>> =
                mins_5h.filter(|m| *m > 0).map(|m| now + chrono::Duration::minutes(m));
            let rw: Option<DateTime<Utc>> =
                hours_w.filter(|h| *h > 0).map(|h| now + chrono::Duration::hours(h));

            let id = format!("manual-{}", now.timestamp_millis());
            let mut acc = AccountRecord {
                id: id.clone(),
                email: if email.is_empty() {
                    format!("{label} (manual)")
                } else {
                    email
                },
                display_name: label.clone(),
                alias: Some(label),
                avatar_url: None,
                tier: tier.clone(),
                custom_tier: Some(tier),
                project_id: None,
                encrypted_refresh_token: None,
                is_manual: true,
                manual_5h_reset: r5,
                manual_weekly_reset: rw,
                manual_5h_remaining: rem_5h,
                manual_weekly_remaining: rem_w,
                override_5h_reset: None,
                override_5h_remaining: None,
                override_weekly_reset: None,
                override_weekly_remaining: None,
                vault_login: None,
                recovery_email: None,
                encrypted_password: None,
                password_remind_at: None,
                encrypted_totp_secret: None,
                expires_at: None,
                comment: None,
                last_snapshot: None,
                last_error: None,
            };
            quota::refresh_manual_account(&mut acc, now);

            let save_err = {
                let mut st = ctrl.state.lock().unwrap();
                st.accounts.push(acc);
                st.active_account_id = Some(id);
                storage::save_accounts(&st.accounts).err()
            };
            if let Some(err) = save_err {
                ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
            }
            ctrl.push_state();
        }
        "set_account_timers" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let parse_dt = |key: &str| -> Option<DateTime<Utc>> {
                    msg.payload
                        .get(key)
                        .and_then(|x| x.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                        .map(|d| d.with_timezone(&Utc))
                };
                let r5 = parse_dt("five_hour_reset_iso");
                let rw = parse_dt("weekly_reset_iso");
                let p5 = msg
                    .payload
                    .get("five_hour_percent")
                    .and_then(|x| x.as_f64())
                    .map(|p| (p / 100.0).clamp(0.0, 1.0));
                let pw = msg
                    .payload
                    .get("weekly_percent")
                    .and_then(|x| x.as_f64())
                    .map(|p| (p / 100.0).clamp(0.0, 1.0));

                let now = Utc::now();
                let (lang, save_err) = {
                    let mut st = ctrl.state.lock().unwrap();
                    if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                        if acc.is_manual {
                            acc.manual_5h_reset = r5;
                            acc.manual_5h_remaining = p5;
                            acc.manual_weekly_reset = rw;
                            acc.manual_weekly_remaining = pw;
                            quota::refresh_manual_account(acc, now);
                        } else {
                            acc.override_5h_reset = r5;
                            acc.override_5h_remaining = p5;
                            acc.override_weekly_reset = rw;
                            acc.override_weekly_remaining = pw;
                            quota::apply_overrides(acc, now);
                        }
                    }
                    let err = storage::save_accounts(&st.accounts).err();
                    (storage::resolve_effective_language(&st.settings.language), err)
                };
                if let Some(err) = save_err {
                    ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                } else {
                    let msg_txt = match lang.as_str() {
                        "ru" => "Таймеры аккаунта сохранены",
                        "de" => "Konto-Timer gespeichert",
                        "fr" => "Minuteurs enregistres",
                        "es" => "Temporizadores guardados",
                        "it" => "Timer salvati",
                        "pt-BR" => "Timers salvos",
                        "zh" => "账号计时器已保存",
                        "ja" => "タイマーを保存しました",
                        "hi" => "खाता टाइमर सहेजे गए",
                        _ => "Account timers saved",
                    };
                    ctrl.send_toast("success", msg_txt);
                }
                ctrl.push_state();
            }
        }
        "clear_account_timers" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let (is_manual, save_err) = {
                    let mut st = ctrl.state.lock().unwrap();
                    let mut manual = false;
                    if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                        manual = acc.is_manual;
                        acc.override_5h_reset = None;
                        acc.override_5h_remaining = None;
                        acc.override_weekly_reset = None;
                        acc.override_weekly_remaining = None;
                        if acc.is_manual {
                            acc.manual_5h_reset = None;
                            acc.manual_weekly_reset = None;
                            quota::refresh_manual_account(acc, Utc::now());
                        } else if let Some(ref mut snap) = acc.last_snapshot {
                            if let Some(ref mut w) = snap.five_hour {
                                w.is_override = false;
                            }
                            if let Some(ref mut w) = snap.weekly {
                                w.is_override = false;
                            }
                        }
                    }
                    let err = storage::save_accounts(&st.accounts).err();
                    (manual, err)
                };
                if let Some(err) = save_err {
                    ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                }
                if is_manual {
                    ctrl.push_state();
                } else {
                    ctrl.spawn_refresh_single(id.to_string());
                }
            }
        }
        "refresh_account" => {
            if let Some(id) = msg.payload.get("id").and_then(|x| x.as_str()) {
                ctrl.spawn_refresh_single(id.to_string());
            }
        }
        "refresh_all" => {
            ctrl.spawn_refresh_all(true);
        }
        "refresh_whenreset" => {
            ctrl.spawn_refresh_whenreset(true);
        }
        "ack_global_reset" => {
            let mut st = ctrl.state.lock().unwrap();
            let seen_iso = if let Some(ref mut wr) = st.whenreset {
                wr.is_new_unseen = false;
                wr.is_recent_alert = false;
                let iso = wr
                    .last_reset_at
                    .or_else(|| wr.events.first().map(|e| e.published_at))
                    .unwrap_or_else(Utc::now)
                    .to_rfc3339();
                let _ = storage::save_whenreset_cache(wr);
                iso
            } else {
                Utc::now().to_rfc3339()
            };
            st.settings.last_seen_global_reset = Some(seen_iso);
            let _ = storage::save_settings(&st.settings);
            drop(st);
            ctrl.push_state();
        }
        "update_settings" => {
            if let Ok(mut new_settings) = serde_json::from_value::<AppSettings>(msg.payload) {
                new_settings.font_default_v2_migrated = true;
                new_settings.sidebar_width = models::clamp_sidebar_width(new_settings.sidebar_width);
                let mode_changed;
                let (compact, top);
                let to_save;
                {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    new_settings.win_x = st.settings.win_x;
                    new_settings.win_y = st.settings.win_y;
                    new_settings.win_w = st.settings.win_w;
                    new_settings.win_h = st.settings.win_h;
                    new_settings.win_maximized = st.settings.win_maximized;
                    mode_changed = st.settings.compact_mode != new_settings.compact_mode
                        || st.settings.always_on_top != new_settings.always_on_top;
                    compact = new_settings.compact_mode;
                    top = new_settings.always_on_top;
                    st.settings = new_settings;
                    to_save = st.settings.clone();
                }
                let _ = storage::save_settings(&to_save);
                if mode_changed {
                    let _ = ctrl.proxy.send_event(UserEvent::ApplyWindowMode {
                        compact,
                        always_on_top: top,
                    });
                }
                ctrl.push_state();
            }
        }
        "totp_refresh" => {
            ctrl.push_state();
        }
        "copy_text" => {
            if let Some(txt) = msg.payload.get("text").and_then(|x| x.as_str()) {
                let _ = copy_text_to_clipboard(txt);
            }
        }
        "totp_preview" => {
            let secret = msg
                .payload
                .get("secret")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            let now_unix = Utc::now().timestamp().max(0) as u64;
            let payload_json = match totp::generate_totp(secret, now_unix) {
                Ok(snap) => json!({
                    "ok": true,
                    "code": snap.code_formatted,
                    "seconds": snap.seconds_remaining,
                    "window_end_unix": snap.window_end_unix
                }),
                Err(err) => json!({
                    "ok": false,
                    "error": err
                }),
            };
            let script = format!(
                "window.__stormTotpPreview && window.__stormTotpPreview({payload_json});"
            );
            let _ = ctrl.proxy.send_event(UserEvent::EvalJs(script));
        }
        "vault_reveal" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let field = msg
                .payload
                .get("field")
                .and_then(|x| x.as_str())
                .unwrap_or("password");
            let mode = msg
                .payload
                .get("mode")
                .and_then(|x| x.as_str())
                .unwrap_or("peek");

            let (pw, totp_sec, login, recovery_email, exp, pw_remind) = {
                let st = ctrl.state.lock().unwrap();
                if let Some(acc) = st.accounts.iter().find(|a| a.id == id) {
                    let pw = if field == "password" || field == "both" {
                        acc.encrypted_password
                            .as_deref()
                            .filter(|s| !s.is_empty())
                            .and_then(|enc| storage::dpapi_decrypt(enc).ok())
                    } else {
                        None
                    };
                    let ts = if field == "totp_secret" || field == "both" {
                        acc.encrypted_totp_secret
                            .as_deref()
                            .filter(|s| !s.is_empty())
                            .and_then(|enc| storage::dpapi_decrypt(enc).ok())
                    } else {
                        None
                    };
                    (
                        pw,
                        ts,
                        acc.vault_login.clone(),
                        acc.recovery_email.clone(),
                        acc.expires_at.clone(),
                        acc.password_remind_at.clone(),
                    )
                } else {
                    (None, None, None, None, None, None)
                }
            };

            if mode == "copy_password" {
                if let Some(ref p) = pw {
                    let _ = copy_text_to_clipboard(p);
                }
            } else if mode == "copy_totp_secret" {
                if let Some(ref t) = totp_sec {
                    let _ = copy_text_to_clipboard(t);
                }
            }

            let is_copy_mode = mode == "copy_password" || mode == "copy_totp_secret";
            let data = if is_copy_mode {
                json!({
                    "id": id,
                    "field": field,
                    "mode": mode,
                    "copied": if mode == "copy_password" { pw.is_some() } else { totp_sec.is_some() }
                })
            } else {
                json!({
                    "id": id,
                    "field": field,
                    "mode": mode,
                    "login": login,
                    "recovery_email": recovery_email,
                    "password": pw,
                    "password_remind_at": pw_remind,
                    "totp_secret": totp_sec,
                    "expires_at": exp
                })
            };
            let script = format!("window.__stormVaultRevealed && window.__stormVaultRevealed({data});");
            let _ = ctrl.proxy.send_event(UserEvent::EvalJs(script));
        }
        "save_account_vault" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let login = msg
                    .payload
                    .get("login")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let recovery_email = msg
                    .payload
                    .get("recovery_email")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let password_raw = msg
                    .payload
                    .get("password")
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let clear_password = msg
                    .payload
                    .get("clear_password")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false);
                let totp_raw = msg
                    .payload
                    .get("totp_secret")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .trim();
                let clear_totp = msg
                    .payload
                    .get("clear_totp")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false);
                let expires_raw = msg
                    .payload
                    .get("expires_at")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let pw_remind_raw = msg
                    .payload
                    .get("password_remind_at")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let comment = msg
                    .payload
                    .get("comment")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().chars().take(500).collect::<String>())
                    .filter(|s| !s.is_empty());
                let custom_tier = msg
                    .payload
                    .get("custom_tier")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().chars().take(64).collect::<String>())
                    .filter(|s| !s.is_empty());

                if let Some(ref exp) = expires_raw {
                    if NaiveDate::parse_from_str(exp, "%Y-%m-%d").is_err() {
                        ctrl.send_toast("error", "Invalid expiration date (YYYY-MM-DD)");
                        return;
                    }
                }
                if let Some(ref rem) = pw_remind_raw {
                    if NaiveDate::parse_from_str(rem, "%Y-%m-%d").is_err() {
                        ctrl.send_toast("error", "Invalid password reminder date (YYYY-MM-DD)");
                        return;
                    }
                }

                let normalized_totp = if !totp_raw.is_empty() {
                    match totp::extract_totp_secret(totp_raw) {
                        Ok(norm) => Some(norm),
                        Err(err) => {
                            let lang = storage::resolve_effective_language(&ctrl.state.lock().unwrap().settings.language);
                            let msg_err = if lang == "ru" {
                                format!("Некорректный ключ аутентификатора: {err}")
                            } else {
                                format!("Invalid TOTP key: {err}")
                            };
                            ctrl.send_toast("error", &msg_err);
                            return;
                        }
                    }
                } else {
                    None
                };

                let enc_pw = if !password_raw.is_empty() {
                    match storage::dpapi_encrypt(password_raw) {
                        Ok(enc) => Some(enc),
                        Err(e) => {
                            ctrl.send_toast("error", &e);
                            return;
                        }
                    }
                } else {
                    None
                };

                let enc_totp = if let Some(ref norm) = normalized_totp {
                    match storage::dpapi_encrypt(norm) {
                        Ok(enc) => Some(enc),
                        Err(e) => {
                            ctrl.send_toast("error", &e);
                            return;
                        }
                    }
                } else {
                    None
                };

                let (lang, save_err) = {
                    let mut st = ctrl.state.lock().unwrap();
                    if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                        acc.vault_login = login;
                        acc.recovery_email = recovery_email;
                        if clear_password {
                            acc.encrypted_password = None;
                        } else if let Some(ep) = enc_pw {
                            acc.encrypted_password = Some(ep);
                        }
                        if clear_totp {
                            acc.encrypted_totp_secret = None;
                        } else if let Some(et) = enc_totp {
                            acc.encrypted_totp_secret = Some(et);
                        }
                        acc.password_remind_at = pw_remind_raw;
                        acc.expires_at = expires_raw;
                        acc.comment = comment;
                        acc.custom_tier = custom_tier.clone();
                        if acc.is_manual {
                            if let Some(ref t) = custom_tier {
                                acc.tier = t.clone();
                                if let Some(ref mut snap) = acc.last_snapshot {
                                    snap.tier = t.clone();
                                }
                            }
                        }
                    }
                    let err = storage::save_accounts(&st.accounts).err();
                    (storage::resolve_effective_language(&st.settings.language), err)
                };

                if let Some(err) = save_err {
                    ctrl.send_toast("error", &format!("Failed to save accounts: {err}"));
                } else {
                    let ok_msg = match lang.as_str() {
                        "ru" => "Данные аккаунта сохранены (DPAPI)",
                        "de" => "Kontodaten gespeichert (DPAPI)",
                        "fr" => "Donnees du compte enregistrees (DPAPI)",
                        "es" => "Datos de la cuenta guardados (DPAPI)",
                        "it" => "Dati account salvati (DPAPI)",
                        "pt-BR" => "Dados da conta salvos (DPAPI)",
                        "zh" => "账号凭据已加密保存 (DPAPI)",
                        "ja" => "アカウント情報を保存しました (DPAPI)",
                        "hi" => "खाता डेटा सहेजा गया (DPAPI)",
                        _ => "Account credentials saved (DPAPI)",
                    };
                    ctrl.send_toast("success", ok_msg);
                    let _ = ctrl.proxy.send_event(UserEvent::EvalJs(
                        "window.__stormVaultSaved && window.__stormVaultSaved({ok:true});".to_string(),
                    ));
                }
                ctrl.push_state();
            }
        }
        "win_quit" => {
            let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
        }
        "check_updates" => {
            let manual = msg
                .payload
                .get("manual")
                .and_then(|x| x.as_bool())
                .unwrap_or(true);
            ctrl.spawn_check_updates(manual);
        }
        "download_update" => {
            let url = msg
                .payload
                .get("url")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            let asset = msg
                .payload
                .get("asset_name")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            ctrl.spawn_download_update(url, asset);
        }
        "skip_update_version" => {
            if let Some(ver) = msg.payload.get("version").and_then(|x| x.as_str()) {
                let mut st = ctrl.state.lock().unwrap();
                st.settings.skipped_update_version = Some(ver.trim().to_string());
                let _ = storage::save_settings(&st.settings);
            }
        }
        "open_url" => {
            if let Some(u) = msg.payload.get("url").and_then(|x| x.as_str()) {
                let trimmed = u.trim();
                if let Ok(parsed) = url::Url::parse(trimmed) {
                    if parsed.scheme() == "https" && parsed.host_str().is_some() {
                        let _ = open::that(trimmed);
                    }
                }
            }
        }
        "open_data_dir" => {
            let _ = open::that(storage::app_data_dir());
        }
        "export_backup" => {
            let ctrl_bg = ctrl.clone();
            std::thread::spawn(move || {
                let date_str = chrono::Local::now().format("%Y%m%d").to_string();
                let default_name = format!("STORM_LIMITS_backup_{date_str}.json");
                let Some(path) = pick_backup_file(true, &default_name) else {
                    return;
                };
                let (json_res, lang) = {
                    let st = ctrl_bg.state.lock().unwrap();
                    let eff = storage::resolve_effective_language(&st.settings.language);
                    (
                        storage::export_safe_backup_json(&st.accounts, &st.settings),
                        eff,
                    )
                };
                match json_res.and_then(|json| {
                    std::fs::write(&path, json.as_bytes()).map_err(|e| format!("{e}"))
                }) {
                    Ok(()) => {
                        let msg = if lang == "ru" {
                            "Резервная копия сохранена"
                        } else {
                            "Backup exported successfully"
                        };
                        ctrl_bg.send_toast("success", msg);
                    }
                    Err(err) => {
                        ctrl_bg.send_toast("error", &err);
                    }
                }
            });
        }
        "import_backup" => {
            let ctrl_bg = ctrl.clone();
            std::thread::spawn(move || {
                let Some(path) = pick_backup_file(false, "") else {
                    return;
                };
                let raw = match std::fs::read_to_string(&path) {
                    Ok(s) => s,
                    Err(e) => {
                        ctrl_bg.send_toast("error", &format!("{e}"));
                        return;
                    }
                };
                let res = {
                    let mut st = ctrl_bg.state.lock().unwrap();
                    let mut accounts_clone = st.accounts.clone();
                    let mut settings_clone = st.settings.clone();
                    match storage::import_safe_backup_json(
                        &raw,
                        &mut accounts_clone,
                        &mut settings_clone,
                    ) {
                        Ok(count) => {
                            let now = Utc::now();
                            for acc in &mut accounts_clone {
                                if acc.is_manual {
                                    quota::refresh_manual_account(acc, now);
                                } else {
                                    quota::apply_overrides(acc, now);
                                }
                            }
                            let _ = storage::save_accounts(&accounts_clone);
                            let _ = storage::save_settings(&settings_clone);
                            st.accounts = accounts_clone;
                            st.settings = settings_clone;
                            let eff = storage::resolve_effective_language(&st.settings.language);
                            Ok((count, eff))
                        }
                        Err(e) => Err(e),
                    }
                };
                match res {
                    Ok((count, lang)) => {
                        ctrl_bg.push_state();
                        let msg = if lang == "ru" {
                            format!("Резервная копия восстановлена ({count})")
                        } else {
                            format!("Backup imported successfully ({count})")
                        };
                        ctrl_bg.send_toast("success", &msg);
                    }
                    Err(err) => {
                        ctrl_bg.send_toast("error", &err);
                    }
                }
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    #[test]
    fn taskbar_and_tray_titles_never_include_version() {
        let ver = env!("CARGO_PKG_VERSION");
        let tb = format_taskbar_tooltip();
        assert_eq!(tb, "STORM LIMITS");
        assert!(!tb.contains(ver));
        let tray_empty = format_tray_tooltip(&[], "ru");
        assert_eq!(tray_empty, "STORM LIMITS");
        assert!(!tray_empty.contains(ver));
    }
}

fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let bytes_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return Err("OpenClipboard failed".to_string());
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes_len);
        if hmem.is_null() {
            CloseClipboard();
            return Err("GlobalAlloc failed".to_string());
        }
        let locked = GlobalLock(hmem) as *mut u16;
        if locked.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("GlobalLock failed".to_string());
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
        GlobalUnlock(hmem);
        SetClipboardData(CF_UNICODETEXT, hmem);
        CloseClipboard();
    }
    Ok(())
}
