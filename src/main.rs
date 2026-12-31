#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ecosystem;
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

use std::borrow::Cow;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Fullscreen, Window, WindowBuilder};
use tokio::sync::watch;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, GetLastError, GlobalFree, SetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetStockObject, ScreenToClient, HBRUSH, NULL_BRUSH, PAINTSTRUCT,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData, COPYDATASTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Shell::{SetCurrentProcessExplicitAppUserModelID, ShellExecuteW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow,
    EnumChildWindows, EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowTextW, IsIconic,
    IsWindow, IsWindowVisible, LoadCursorW, LoadImageW, RegisterClassExW, SendMessageW, SetCursor,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW,
    GWL_EXSTYLE, GWLP_WNDPROC, HTMAXBUTTON, HWND_TOP, ICON_BIG, ICON_SMALL, IDC_HAND, IMAGE_ICON,
    LR_SHARED, MSGFLT_ALLOW, SW_HIDE, SW_RESTORE, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_SHOWWINDOW, WM_ACTIVATE, WM_COPYDATA, WM_DROPFILES, WM_ERASEBKGND, WM_KEYDOWN, WM_NCDESTROY, WM_NCHITTEST,
    WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE,
    WM_NCPAINT, WM_PAINT, WM_SETCURSOR, WM_SETICON, WM_SHOWWINDOW, WM_SIZE, WM_WINDOWPOSCHANGED, WNDCLASSEXW,
    WS_CHILD, WS_CLIPSIBLINGS, WS_EX_TOOLWINDOW, WS_VISIBLE,
};
use wry::http::{
    header::{CACHE_CONTROL, CONTENT_TYPE},
    Response,
};
use wry::{DragDropEvent, WebContext, WebViewBuilder};

use crate::ecosystem::StormDeepLink;
use crate::models::{
    AccountRecord, AppSettings, AppStatePayload, EcosystemAppInfo, SnapMaxRect,
    StaticBootstrapPayload, TelemetryPatch, TotpPatch, UpdateInfo, UpdateStatePayload, UserEvent,
    WhenResetData, WindowKind,
};
use crate::totp::zeroize_string;

const APP_TITLE: &str = "STORM LIMITS";
const COPYDATA_MAGIC_STLM: usize = 0x5354_4C4D;
const WM_COPYGLOBALDATA: u32 = 0x0049;
const WM_POWERBROADCAST: u32 = 0x0218;
const PBT_APMRESUMESUSPEND: usize = 0x0007;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;
const VK_F11: usize = 0x7A;

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon_128.png");
const GUIDE_MAIN_PNG: &[u8] = include_bytes!("../assets/guide/main.png");
const GUIDE_VAULT_PNG: &[u8] = include_bytes!("../assets/guide/vault.png");
const GUIDE_WHENRESET_PNG: &[u8] = include_bytes!("../assets/guide/whenreset.png");
const GUIDE_SETTINGS_PNG: &[u8] = include_bytes!("../assets/guide/settings.png");
const UI_INDEX_HTML: &[u8] = include_bytes!("../ui/index.html");
const UI_STYLES_CSS: &[u8] = include_bytes!("../ui/styles.css");
const UI_PRISM_ADDON_CSS: &[u8] = include_bytes!("../ui/storm_prism_addon.css");
const UI_PRISM_JS: &[u8] = include_bytes!("../ui/storm_prism.min.js");
const UI_I18N_JS: &[u8] = include_bytes!("../ui/i18n.js");
const UI_GUIDE_JS: &[u8] = include_bytes!("../ui/guide.js");
const UI_UNIFORM_ICON_GRID_JS: &[u8] = include_bytes!("../ui/storm_uniform_icon_grid.js");
const UI_APP_JS: &[u8] = include_bytes!("../ui/app.js");

static STATE_REV: AtomicU64 = AtomicU64::new(1);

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

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: HWND, f_accept: i32);
    fn DragQueryFileW(hdrop: *mut std::ffi::c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    fn DragFinish(hdrop: *mut std::ffi::c_void);
}

#[link(name = "ole32")]
extern "system" {
    fn RevokeDragDrop(hwnd: HWND) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(
        process_handle: *mut std::ffi::c_void,
        desired_access: u32,
        token_handle: *mut *mut std::ffi::c_void,
    ) -> i32;
    fn GetTokenInformation(
        token_handle: *mut std::ffi::c_void,
        token_information_class: u32,
        token_information: *mut std::ffi::c_void,
        token_information_length: u32,
        return_length: *mut u32,
    ) -> i32;
}

fn is_process_elevated() -> bool {
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ELEVATION_CLASS: u32 = 20;
    unsafe {
        let mut token: *mut std::ffi::c_void = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return false;
        }
        let mut elevated: u32 = 0;
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            &mut elevated as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elevated != 0
    }
}

#[inline]
fn decode_lparam_screen_pt(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32,
    }
}

struct SubclassState {
    main_hwnd: AtomicIsize,
    orig_wndproc: isize,
    proxy: EventLoopProxy<UserEvent>,
    snap_rect: Mutex<SnapMaxRect>,
    snap_overlay_hwnd: AtomicIsize,
    snap_hovered: AtomicBool,
    snap_pressed: AtomicBool,
}

static SUBCLASS_STATE: OnceLock<SubclassState> = OnceLock::new();
static SNAP_OVERLAY_CLASS_INIT: OnceLock<()> = OnceLock::new();
const SNAP_OVERLAY_CLASS_NAME: &str = "STORM_SNAP_MAX_OVERLAY";

fn emit_snap_visual_state(sc: &SubclassState, state: &str) {
    let _ = sc.proxy.send_event(UserEvent::EvalJs(format!(
        "window.__stormSnapMaxState && window.__stormSnapMaxState('{state}');"
    )));
}

fn reset_snap_interaction(sc: &SubclassState) {
    let was_h = sc.snap_hovered.swap(false, Ordering::Relaxed);
    let was_p = sc.snap_pressed.swap(false, Ordering::Relaxed);
    if was_h || was_p {
        emit_snap_visual_state(sc, "idle");
    }
}

unsafe fn is_screen_point_in_max_btn(root_hwnd: HWND, lparam: LPARAM) -> bool {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return false;
    };
    let rect = sc
        .snap_rect
        .lock()
        .map(|g| *g)
        .unwrap_or_default();
    if !rect.visible || rect.w <= 0 || rect.h <= 0 {
        return false;
    }
    let mut pt = decode_lparam_screen_pt(lparam);
    if ScreenToClient(root_hwnd, &mut pt) == 0 {
        return false;
    }
    rect.contains_client_point(pt.x, pt.y)
}

/// Native transparent child overlay HWND positioned strictly at HWND_TOP over `#btnWinMax`.
/// Unlike `app-region: drag` + `HTTRANSPARENT` (which falls through to out-of-process
/// `Chrome_WidgetWin_1` returning `HTCLIENT` and disables hover/click in Blink), a direct
/// `WS_CHILD` (`dwExStyle = 0`, `NULL_BRUSH`) captures mouse hit-testing directly above
/// `WRY_WEBVIEW`, returns `HTMAXBUTTON` to trigger native Windows 11 Snap Layouts on hover,
/// keeps WebView2 pixels 100% visible, and forwards hover/press/click cleanly (Law 70 / DEF-015).
unsafe extern "system" fn snap_overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let _ = BeginPaint(hwnd, &mut ps);
            let _ = EndPaint(hwnd, &ps);
            return 0;
        }
        WM_NCPAINT => return 0,
        WM_NCHITTEST => return HTMAXBUTTON as LRESULT,
        WM_SETCURSOR => {
            let cur = LoadCursorW(ptr::null_mut(), IDC_HAND);
            if !cur.is_null() {
                SetCursor(cur);
                return 1;
            }
        }
        WM_NCMOUSEMOVE => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_NONCLIENT | TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                    emit_snap_visual_state(sc, "hover");
                }
            }
        }
        WM_NCMOUSELEAVE => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                reset_snap_interaction(sc);
            }
            return 0;
        }
        WM_NCLBUTTONDOWN => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                }
                return 0;
            }
        }
        WM_NCLBUTTONUP => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        // Clear hover immediately since toggling maximize moves `#btnWinMax` away.
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                }
                return 0;
            }
        }
        WM_NCLBUTTONDBLCLK => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SUBCLASS_STATE.get() {
                    reset_snap_interaction(sc);
                    let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                }
                return 0;
            }
        }
        WM_NCDESTROY => {
            if let Some(sc) = SUBCLASS_STATE.get() {
                let _ = sc.snap_overlay_hwnd.compare_exchange(
                    hwnd as isize,
                    0,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                );
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ensure_snap_overlay_class() {
    SNAP_OVERLAY_CLASS_INIT.get_or_init(|| unsafe {
        let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
        let hinst = GetModuleHandleW(ptr::null());
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(snap_overlay_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_HAND),
            hbrBackground: GetStockObject(NULL_BRUSH) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_w.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        let _ = RegisterClassExW(&wc);
    });
}

fn sync_snap_overlay_hwnd(root_hwnd: isize, rect: SnapMaxRect) {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let prev_rect = if let Ok(mut guard) = sc.snap_rect.lock() {
        let prev = *guard;
        *guard = rect;
        prev
    } else {
        SnapMaxRect::default()
    };

    let parent = root_hwnd as HWND;
    if parent.is_null() {
        return;
    }

    unsafe {
        let mut overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
        if !overlay.is_null() && IsWindow(overlay) == 0 {
            sc.snap_overlay_hwnd.store(0, Ordering::Relaxed);
            overlay = ptr::null_mut();
        }

        if !rect.visible || rect.w <= 0 || rect.h <= 0 {
            if !overlay.is_null() {
                ShowWindow(overlay, SW_HIDE);
            }
            reset_snap_interaction(sc);
            return;
        }

        if overlay.is_null() {
            ensure_snap_overlay_class();
            let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
            let hinst = GetModuleHandleW(ptr::null());
            overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            if overlay.is_null() {
                return;
            }
            sc.snap_overlay_hwnd
                .store(overlay as isize, Ordering::Relaxed);
        }

        if (prev_rect.x - rect.x).abs() > 4 || (prev_rect.y - rect.y).abs() > 4 {
            reset_snap_interaction(sc);
        }

        SetWindowPos(
            overlay,
            HWND_TOP,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

fn raise_snap_overlay_top() {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let visible = sc.snap_rect.lock().map(|g| g.visible && g.w > 0 && g.h > 0).unwrap_or(false);
    if !visible {
        return;
    }
    let main_hwnd = sc.main_hwnd.load(Ordering::Relaxed) as HWND;
    if !main_hwnd.is_null() {
        unsafe {
            if IsWindowVisible(main_hwnd) == 0 || IsIconic(main_hwnd) != 0 {
                return;
            }
        }
    }
    let overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
    if overlay.is_null() {
        return;
    }
    unsafe {
        if IsWindow(overlay) != 0 {
            SetWindowPos(
                overlay,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

fn destroy_snap_overlay() {
    let Some(sc) = SUBCLASS_STATE.get() else {
        return;
    };
    let overlay = sc.snap_overlay_hwnd.swap(0, Ordering::Relaxed) as HWND;
    if !overlay.is_null() {
        unsafe {
            if IsWindow(overlay) != 0 {
                let _ = DestroyWindow(overlay);
            }
        }
    }
}

unsafe extern "system" fn main_window_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(sc) = SUBCLASS_STATE.get() {
        match msg {
            WM_NCHITTEST => {
                if is_screen_point_in_max_btn(hwnd, lparam) {
                    return HTMAXBUTTON as LRESULT;
                }
            }
            WM_NCMOUSEMOVE => {
                if wparam == HTMAXBUTTON as usize {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_NONCLIENT | TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                        emit_snap_visual_state(sc, "hover");
                    }
                } else if sc.snap_hovered.swap(false, Ordering::Relaxed) {
                    sc.snap_pressed.store(false, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "idle");
                }
            }
            WM_NCMOUSELEAVE => {
                reset_snap_interaction(sc);
            }
            WM_NCLBUTTONDOWN => {
                if wparam == HTMAXBUTTON as usize {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                    // Return 0 so DefWindowProcW does not paint legacy Win32 maximize chrome.
                    return 0;
                }
            }
            WM_NCLBUTTONUP => {
                if wparam == HTMAXBUTTON as usize {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                    return 0;
                }
            }
            WM_SIZE => {
                let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                    std::mem::transmute(sc.orig_wndproc);
                let res = CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
                if IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 {
                    raise_snap_overlay_top();
                }
                let _ = sc.proxy.send_event(UserEvent::SyncVisibility);
                return res;
            }
            WM_WINDOWPOSCHANGED => {
                let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                    std::mem::transmute(sc.orig_wndproc);
                let res = CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
                if IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 {
                    raise_snap_overlay_top();
                }
                return res;
            }
            WM_SHOWWINDOW => {
                let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                    std::mem::transmute(sc.orig_wndproc);
                let res = CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
                let _ = sc.proxy.send_event(UserEvent::SyncVisibility);
                return res;
            }
            WM_ACTIVATE => {
                if (wparam & 0xFFFF) != 0 {
                    let _ = sc.proxy.send_event(UserEvent::SyncVisibility);
                }
            }
            WM_KEYDOWN => {
                // Law 77 (G-FULL-HOTKEYS-AND-F11-FULLSCREEN): native VK_F11 toggle (ignore key auto-repeat)
                if wparam == VK_F11 && ((lparam as usize) & (1usize << 30)) == 0 {
                    let _ = sc.proxy.send_event(UserEvent::ToggleFullscreen);
                    return 0;
                }
            }
            WM_NCDESTROY => {
                destroy_snap_overlay();
            }
            WM_POWERBROADCAST => {
                if wparam == PBT_APMRESUMEAUTOMATIC || wparam == PBT_APMRESUMESUSPEND {
                    let _ = sc.proxy.send_event(UserEvent::PowerResume);
                }
            }
            WM_COPYDATA => {
                let cds_ptr = lparam as *const COPYDATASTRUCT;
                if !cds_ptr.is_null() {
                    let cds = &*cds_ptr;
                    if cds.dwData == COPYDATA_MAGIC_STLM
                        && !cds.lpData.is_null()
                        && cds.cbData > 0
                        && cds.cbData <= 2048
                    {
                        let slice =
                            std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                        if let Ok(arg) = std::str::from_utf8(slice) {
                            let clean = arg.trim().to_string();
                            if !clean.is_empty() {
                                let _ = sc.proxy.send_event(UserEvent::DeepLink(clean));
                            }
                        }
                        return 1;
                    }
                }
            }
            WM_DROPFILES => {
                let hdrop = wparam as *mut std::ffi::c_void;
                if !hdrop.is_null() {
                    let count = DragQueryFileW(hdrop, u32::MAX, ptr::null_mut(), 0).min(16);
                    let mut paths = Vec::with_capacity(count as usize);
                    for i in 0..count {
                        let len = DragQueryFileW(hdrop, i, ptr::null_mut(), 0);
                        if len > 0 && len < 4096 {
                            let mut buf = vec![0u16; (len + 1) as usize];
                            let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                            if copied > 0 {
                                let p = String::from_utf16_lossy(&buf[..copied as usize]);
                                if !p.trim().is_empty() {
                                    paths.push(p);
                                }
                            }
                        }
                    }
                    DragFinish(hdrop);
                    if !paths.is_empty() {
                        let _ = sc.proxy.send_event(UserEvent::DragDropPaths(paths));
                    }
                    return 0;
                }
            }
            _ => {}
        }
        let orig: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
            std::mem::transmute(sc.orig_wndproc);
        return CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
    }
    0
}

fn revoke_elevated_webview_drag_drop(win_hwnd: isize) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() || !is_process_elevated() {
        return;
    }
    unsafe {
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_DROPFILES, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(
            hwnd,
            WM_COPYGLOBALDATA,
            MSGFLT_ALLOW,
            ptr::null_mut(),
        );
        unsafe extern "system" fn revoke_child_cb(child: HWND, _: LPARAM) -> BOOL {
            let _ = RevokeDragDrop(child);
            1
        }
        let _ = RevokeDragDrop(hwnd);
        EnumChildWindows(hwnd, Some(revoke_child_cb), 0);
        DragAcceptFiles(hwnd, 1);
    }
}

/// Installs Win32 subclass for WM_POWERBROADCAST (P1-502), WM_COPYDATA deep links (P1-104),
/// and Law 71 elevated UIPI WM_DROPFILES fallback (P0-502 / P0-744).
fn install_main_window_subclass(win_hwnd: isize, proxy: EventLoopProxy<UserEvent>) {
    let hwnd = win_hwnd as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, ptr::null_mut());
        revoke_elevated_webview_drag_drop(win_hwnd);

        let prev = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if prev != 0 {
            let _ = SUBCLASS_STATE.set(SubclassState {
                main_hwnd: AtomicIsize::new(hwnd as isize),
                orig_wndproc: prev,
                proxy,
                snap_rect: Mutex::new(SnapMaxRect::default()),
                snap_overlay_hwnd: AtomicIsize::new(0),
                snap_hovered: AtomicBool::new(false),
                snap_pressed: AtomicBool::new(false),
            });
            SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                main_window_subclass_proc as *const () as isize,
            );
        }
    }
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
        for (i, ch) in default_name
            .encode_utf16()
            .take(file_buf.len() - 1)
            .enumerate()
        {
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
    let len = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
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
    ecosystem_apps: Vec<EcosystemAppInfo>,
    is_refreshing: bool,
    oauth_in_progress: bool,
    oauth_cancel_tx: Option<watch::Sender<bool>>,
    last_accounts_refresh: Option<Instant>,
    last_whenreset_refresh: Option<Instant>,
    last_update_info: Option<UpdateInfo>,
    update_in_progress: bool,
    update_cancel_flag: Option<Arc<AtomicBool>>,
    startup_notice: Option<(String, String, Value)>,
    cached_telemetry: (u64, u32),
    pending_deep_link: Option<String>,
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
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Launches the verified StormInstaller `.exe` via `ShellExecuteW` so Windows honors its
/// `requireAdministrator` manifest cleanly and reports UAC cancellations (`5` / `1223`) accurately.
fn launch_installer_elevated(installer_path: &Path, args: &str) -> Result<(), u32> {
    let op = to_wide("open");
    let file = to_wide(&installer_path.to_string_lossy());
    let params = to_wide(args);
    let dir_wide = installer_path
        .parent()
        .map(|d| to_wide(&d.to_string_lossy()));
    let dir_ptr = dir_wide
        .as_ref()
        .map(|v| v.as_ptr())
        .unwrap_or(ptr::null());
    unsafe {
        SetLastError(0);
    }
    let res = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            dir_ptr,
            SW_SHOW,
        )
    };
    let code = res as usize;
    if code > 32 {
        Ok(())
    } else {
        let last = unsafe { GetLastError() };
        Err(if last != 0 { last } else { code as u32 })
    }
}

fn collect_launch_arg() -> Option<String> {
    std::env::args()
        .skip(1)
        .map(|s| s.trim().to_string())
        .find(|s| !s.is_empty() && !s.starts_with("--"))
}

/// Single-instance activation with `WM_COPYDATA` CLI/URI argument forwarding (P1-104, P1-501).
fn activate_existing_instance(forward_arg: Option<&str>) -> bool {
    unsafe {
        let name = to_wide("Local\\STORM_LIMITS_SINGLE_INSTANCE_V1");
        let _mutex = CreateMutexW(ptr::null(), 1, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let mut arg_bytes: Vec<u8> = forward_arg
                .map(|s| s.as_bytes().iter().copied().take(2048).collect())
                .unwrap_or_default();
            let mut ctx = (&mut arg_bytes) as *mut Vec<u8>;

            unsafe extern "system" fn enum_proc(hwnd: HWND, lp: LPARAM) -> BOOL {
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
                        let bytes_ptr = lp as *mut Vec<u8>;
                        if !bytes_ptr.is_null() {
                            let bytes = &*bytes_ptr;
                            if !bytes.is_empty() {
                                let cds = COPYDATASTRUCT {
                                    dwData: COPYDATA_MAGIC_STLM,
                                    cbData: bytes.len() as u32,
                                    lpData: bytes.as_ptr() as *mut _,
                                };
                                let mut _res: usize = 0;
                                windows_sys::Win32::UI::WindowsAndMessaging::SendMessageTimeoutW(
                                    hwnd,
                                    WM_COPYDATA,
                                    0,
                                    &cds as *const COPYDATASTRUCT as LPARAM,
                                    windows_sys::Win32::UI::WindowsAndMessaging::SMTO_ABORTIFHUNG,
                                    2000,
                                    &mut _res,
                                );
                            }
                        }
                        return 0;
                    }
                }
                1
            }
            EnumWindows(Some(enum_proc), (&mut ctx as *mut *mut Vec<u8>) as LPARAM);
            let _ = ctx;
            return true;
        }
    }
    false
}

/// Loads embedded Win32 AppIcon.ico resource ID 1 directly (zero `image` crate bloat, P2-201).
fn apply_native_window_icon(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let hinst = GetModuleHandleW(ptr::null());
        let big = LoadImageW(hinst, 1usize as *const u16, IMAGE_ICON, 32, 32, LR_SHARED);
        if !big.is_null() {
            SendMessageW(hwnd as HWND, WM_SETICON, ICON_BIG as WPARAM, big as LPARAM);
        }
        let small = LoadImageW(hinst, 1usize as *const u16, IMAGE_ICON, 16, 16, LR_SHARED);
        if !small.is_null() {
            SendMessageW(
                hwnd as HWND,
                WM_SETICON,
                ICON_SMALL as WPARAM,
                small as LPARAM,
            );
        }
    }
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

fn apply_dwm_window_attributes(hwnd: isize, theme: &str, last_dark: &mut Option<i32>) {
    let dark: i32 = if models::is_light_theme(theme) { 0 } else { 1 };
    if *last_dark == Some(dark) {
        return;
    }
    *last_dark = Some(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd as HWND,
            20,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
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
    if w < 420 || h < 500 || w > 7680 || h > 4320 {
        return false;
    }
    let cx = x + (w as i32) / 2;
    let cy = y + (h as i32) / 2;
    for m in window.available_monitors() {
        let pos = m.position();
        let sz = m.size();
        if cx >= pos.x
            && cx <= pos.x + sz.width as i32
            && cy >= pos.y
            && cy <= pos.y + sz.height as i32
        {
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
    // Min size <= 500px required so Windows 11 Snap Layouts halves/thirds/quarters snap natively (Law 70 / DEF-014)
    window.set_min_inner_size(Some(LogicalSize::new(420.0, 500.0)));
    if let (Some(x), Some(y), Some(w), Some(h)) = (
        settings.win_x,
        settings.win_y,
        settings.win_w,
        settings.win_h,
    ) {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct FullscreenRestoreState {
    is_fullscreen: bool,
    was_maximized: bool,
    normal_rect: Option<(i32, i32, u32, u32)>,
}

impl FullscreenRestoreState {
    fn capture_enter(&mut self, was_maximized: bool, normal_rect: Option<(i32, i32, u32, u32)>) {
        self.is_fullscreen = true;
        self.was_maximized = was_maximized;
        self.normal_rect = if was_maximized { None } else { normal_rect };
    }

    fn take_restore(&mut self) -> Option<(bool, Option<(i32, i32, u32, u32)>)> {
        if !self.is_fullscreen {
            return None;
        }
        self.is_fullscreen = false;
        let out = (self.was_maximized, self.normal_rect.take());
        self.was_maximized = false;
        Some(out)
    }
}

fn persist_window_geometry(window: &Window, ctrl: &AppController) {
    if window.fullscreen().is_some() {
        return;
    }
    let is_max = window.is_maximized();
    let is_min = window.is_minimized();
    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
    if st.settings.compact_mode || is_min {
        return;
    }
    let mut changed = st.settings.win_maximized != is_max;
    st.settings.win_maximized = is_max;
    if !is_max {
        if let Ok(pos) = window.outer_position() {
            let sz = window.inner_size();
            if sz.width >= 420 && sz.height >= 500 {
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
        ctrl.persist_settings_async(snapshot, false);
    }
}

fn apply_window_mode(window: &Window, compact: bool, always_on_top: bool) {
    window.set_always_on_top(always_on_top || compact);
    if compact {
        let _ = window.set_maximized(false);
        window.set_min_inner_size(Some(LogicalSize::new(380.0, 520.0)));
        window.set_inner_size(LogicalSize::new(440.0, 640.0));
    } else {
        window.set_min_inner_size(Some(LogicalSize::new(420.0, 500.0)));
        let (sz, pos) = compute_normal_geometry(window);
        window.set_inner_size(sz);
        if let Some(p) = pos {
            window.set_outer_position(p);
        }
    }
}

fn detect_reset_ready_alerts(
    prev_accounts: &[AccountRecord],
    next_accounts: &[AccountRecord],
    lang: &str,
) -> Vec<(String, String)> {
    let mut alerts = Vec::new();
    for next in next_accounts {
        let Some(prev) = prev_accounts.iter().find(|a| a.id == next.id) else {
            continue;
        };
        let (Some(ps), Some(ns)) = (prev.last_snapshot.as_ref(), next.last_snapshot.as_ref()) else {
            continue;
        };
        let check_window = |p: Option<&models::QuotaWindow>, n: Option<&models::QuotaWindow>| {
            let (Some(pw), Some(nw)) = (p, n) else {
                return false;
            };
            let was_low = pw.is_exhausted || pw.remaining_fraction < 0.99;
            let now_full = !nw.is_exhausted && !nw.blocked_by_weekly && nw.remaining_fraction >= 0.995;
            was_low && now_full
        };
        if check_window(ps.five_hour.as_ref(), ns.five_hour.as_ref()) {
            alerts.push(format_reset_ready_balloon(
                &next.effective_label(),
                WindowKind::FiveHour,
                lang,
            ));
        } else if check_window(ps.weekly.as_ref(), ns.weekly.as_ref()) {
            alerts.push(format_reset_ready_balloon(
                &next.effective_label(),
                WindowKind::Weekly,
                lang,
            ));
        }
    }
    alerts
}

impl AppController {
    fn persist_settings_async(&self, snapshot: AppSettings, explicit_appearance_change: bool) {
        self.rt.spawn_blocking(move || {
            let _ = if explicit_appearance_change {
                storage::save_settings_and_sync_ecosystem(&snapshot)
            } else {
                storage::save_settings_local_only(&snapshot)
            };
        });
    }

    fn persist_accounts_async(&self, snapshot: Vec<AccountRecord>, allow_empty: bool) {
        let ctrl = self.clone();
        self.rt.spawn_blocking(move || {
            let res = if allow_empty {
                storage::save_accounts_allow_empty(&snapshot)
            } else {
                storage::save_accounts(&snapshot)
            };
            if let Err(err) = res {
                ctrl.send_toast_i18n("error", "toast_save_accounts_failed", json!({ "err": err }));
            }
        });
    }

    fn emit_status_feed_async(&self) {
        let feed = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let now = Utc::now();
            let nearest = quota::compute_nearest_reset(&st.accounts, now);
            ecosystem::build_limits_status_feed(
                &st.accounts,
                st.active_account_id.as_deref(),
                nearest.as_ref(),
                st.whenreset.as_ref(),
            )
        };
        self.rt.spawn_blocking(move || {
            ecosystem::emit_limits_status_feed_if_changed(&feed);
        });
    }

    fn static_bootstrap_payload(&self) -> StaticBootstrapPayload {
        StaticBootstrapPayload {
            version: env!("CARGO_PKG_VERSION").to_string(),
            os_language: storage::detect_os_language(),
            is_portable: storage::is_portable_mode(),
            data_dir: storage::app_data_dir().to_string_lossy().to_string(),
            status_feed_path: ecosystem::limits_status_path()
                .to_string_lossy()
                .to_string(),
            app_icon_url: "/icon.png".to_string(),
        }
    }

    fn snapshot_payload(&self) -> AppStatePayload {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let now = Utc::now();
        let today = chrono::Local::now().date_naive();
        let now_unix = now.timestamp().max(0) as u64;
        let nearest_reset = quota::compute_nearest_reset(&st.accounts, now);
        let best_account = ecosystem::compute_best_ready_account_at(&st.accounts, now, today);
        let soonest_expiry = models::compute_soonest_expiry(&st.accounts, today);
        let soonest_password_remind = models::compute_soonest_password_remind(&st.accounts, today);
        let active_id = st
            .active_account_id
            .clone()
            .filter(|id| st.accounts.iter().any(|a| &a.id == id))
            .or_else(|| st.accounts.first().map(|a| a.id.clone()));

        // Active-scoped TOTP: decrypt & compute TOTP only for the active account during full push (P0-202)
        let accounts = st
            .accounts
            .iter()
            .map(|a| {
                let mut view = a.to_public_view(today);
                if active_id.as_deref() == Some(a.id.as_str()) {
                    if let Some(ref enc_totp) = a.encrypted_totp_secret {
                        if !enc_totp.is_empty() {
                            if let Ok(mut sec) = storage::dpapi_decrypt(enc_totp) {
                                if let Ok(snap) = totp::generate_totp(&sec, now_unix) {
                                    view.totp_code = Some(snap.code_formatted);
                                    view.totp_next_code = Some(snap.next_code_formatted);
                                    view.totp_window_end_unix = Some(snap.window_end_unix);
                                }
                                zeroize_string(&mut sec);
                            }
                        }
                    }
                }
                view
            })
            .collect();

        let (ram_mb, thread_count) = st.cached_telemetry;
        AppStatePayload {
            rev: STATE_REV.fetch_add(1, Ordering::Relaxed),
            version: env!("CARGO_PKG_VERSION").to_string(),
            os_language: storage::detect_os_language(),
            is_portable: storage::is_portable_mode(),
            data_dir: storage::app_data_dir().to_string_lossy().to_string(),
            ram_mb,
            thread_count,
            settings: st.settings.to_public_view(),
            accounts,
            active_account_id: active_id,
            best_account,
            nearest_reset,
            soonest_expiry,
            soonest_password_remind,
            whenreset: st.whenreset.clone(),
            ecosystem_apps: st.ecosystem_apps.clone(),
            is_refreshing: st.is_refreshing,
            oauth_in_progress: st.oauth_in_progress,
        }
    }

    fn push_state(&self) {
        let payload = self.snapshot_payload();
        let _ = self.proxy.send_event(UserEvent::PushState(Box::new(payload)));
        self.emit_status_feed_async();
    }

    fn send_toast(&self, kind: &str, text: &str) {
        let _ = self.proxy.send_event(UserEvent::ToastMessage {
            kind: kind.to_string(),
            text: text.to_string(),
        });
    }

    fn send_toast_i18n(&self, kind: &str, key: &str, args: Value) {
        let _ = self.proxy.send_event(UserEvent::ToastI18n {
            kind: kind.to_string(),
            key: key.to_string(),
            args,
        });
    }

    fn spawn_refresh_ecosystem_apps(&self) {
        let ctrl = self.clone();
        self.rt.spawn_blocking(move || {
            let apps = ecosystem::discover_ecosystem_apps();
            let changed = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                if st.ecosystem_apps != apps {
                    st.ecosystem_apps = apps;
                    true
                } else {
                    false
                }
            };
            if changed {
                ctrl.push_state();
            }
        });
    }

    fn spawn_refresh_all(&self, force_whenreset: bool) {
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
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
            let (accounts_before, settings, last_seen) = {
                let st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                (
                    st.accounts.clone(),
                    st.settings.clone(),
                    st.settings.last_seen_global_reset.clone(),
                )
            };

            let sem = Arc::new(tokio::sync::Semaphore::new(4));
            let mut tasks = Vec::with_capacity(accounts_before.len());
            for mut acc in accounts_before.clone() {
                let http = ctrl.http.clone();
                let sets = settings.clone();
                let sem_cl = Arc::clone(&sem);
                tasks.push(tokio::spawn(async move {
                    let _permit = sem_cl.acquire_owned().await;
                    let _ = quota::refresh_account(&http, &mut acc, &sets).await;
                    acc
                }));
            }

            let wr_fut =
                whenreset::fetch_whenreset(&ctrl.http, last_seen.as_deref(), force_whenreset);

            let mut updated_accounts = Vec::with_capacity(tasks.len());
            for t in tasks {
                if let Ok(acc) = t.await {
                    updated_accounts.push(acc);
                }
            }
            let wr = wr_fut.await;

            let (to_save, notify_enabled, eff_lang, merged_after) = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                let mut any_updated = false;
                for u in updated_accounts {
                    if let Some(existing) = st.accounts.iter_mut().find(|a| a.id == u.id) {
                        let before_json = serde_json::to_vec(&*existing).ok();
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
                        let after_json = serde_json::to_vec(&*existing).ok();
                        if before_json != after_json {
                            any_updated = true;
                        }
                    }
                }
                let save_opt = if any_updated && !st.accounts.is_empty() {
                    Some(st.accounts.clone())
                } else {
                    None
                };
                st.whenreset = Some(wr);
                st.is_refreshing = false;
                st.last_whenreset_refresh = Some(Instant::now());
                let notify = st.settings.notify_on_reset;
                let lang = storage::resolve_effective_language(&st.settings.language);
                let after = st.accounts.clone();
                (save_opt, notify, lang, after)
            };

            if let Some(snapshot) = to_save {
                ctrl.persist_accounts_async(snapshot, false);
            }
            if notify_enabled {
                for (title, body) in
                    detect_reset_ready_alerts(&accounts_before, &merged_after, &eff_lang)
                {
                    let _ = ctrl.proxy.send_event(UserEvent::ResetReadyNotify {
                        title: title.clone(),
                        body: body.clone(),
                    });
                    ctrl.send_toast("success", &body);
                }
            }
            ctrl.push_state();
        });
    }

    fn spawn_refresh_single(&self, account_id: String) {
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.is_refreshing = true;
        }
        self.push_state();

        let ctrl = self.clone();
        self.rt.spawn(async move {
            let (acc_opt, settings) = {
                let st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                (
                    st.accounts.iter().find(|a| a.id == account_id).cloned(),
                    st.settings.clone(),
                )
            };

            if let Some(mut acc) = acc_opt {
                let prev_clone = acc.clone();
                let res = quota::refresh_account(&ctrl.http, &mut acc, &settings).await;
                if let Err(ref e) = res {
                    ctrl.send_toast("error", e);
                }
                let (to_save, notify, eff_lang, updated_clone) = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    let mut found = false;
                    if let Some(existing) = st.accounts.iter_mut().find(|a| a.id == acc.id) {
                        // Merge strictly quota/tier/project_id/last_error so concurrent vault/alias edits are never clobbered (P1-746)
                        existing.tier = acc.tier.clone();
                        existing.project_id = acc.project_id.clone();
                        existing.last_snapshot = acc.last_snapshot.clone();
                        existing.last_error = acc.last_error.clone();
                        found = true;
                    }
                    let save_opt = if found && !st.accounts.is_empty() {
                        Some(st.accounts.clone())
                    } else {
                        None
                    };
                    st.is_refreshing = false;
                    (
                        save_opt,
                        st.settings.notify_on_reset,
                        storage::resolve_effective_language(&st.settings.language),
                        acc,
                    )
                };
                if let Some(snapshot) = to_save {
                    ctrl.persist_accounts_async(snapshot, false);
                }
                if notify {
                    for (title, body) in
                        detect_reset_ready_alerts(&[prev_clone], &[updated_clone], &eff_lang)
                    {
                        let _ = ctrl.proxy.send_event(UserEvent::ResetReadyNotify {
                            title,
                            body: body.clone(),
                        });
                        ctrl.send_toast("success", &body);
                    }
                }
            } else {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                st.is_refreshing = false;
            }
            ctrl.push_state();
        });
    }

    fn spawn_refresh_whenreset(&self, force: bool) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let last_seen = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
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
                Ok((mut account, refreshed)) => {
                    quota::cache_access_token(
                        &account.id,
                        &refreshed.access_token,
                        refreshed.expires_in_secs,
                    );
                    let _ = quota::refresh_account_with_token(
                        &ctrl.http,
                        &mut account,
                        &refreshed.access_token,
                    )
                    .await;
                    let email = account.email.clone();
                    let acc_id = account.id.clone();
                    let snapshot = {
                        let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(pos) = st
                            .accounts
                            .iter()
                            .position(|a| a.id == acc_id || a.email.eq_ignore_ascii_case(&email))
                        {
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
                        st.accounts.clone()
                    };
                    ctrl.persist_accounts_async(snapshot, false);
                    ctrl.send_toast_i18n("success", "toast_account_added", json!({ "email": email }));
                    ctrl.push_state();
                }
                Err(e) => {
                    {
                        let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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

    fn emit_update_state(&self, payload: UpdateStatePayload) {
        let _ = self
            .proxy
            .send_event(UserEvent::UpdateState(Box::new(payload)));
    }

    fn cancel_download_update(&self) {
        let flag = {
            let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.update_cancel_flag.clone()
        };
        if let Some(f) = flag {
            f.store(true, Ordering::SeqCst);
        }
    }

    /// Downloads ONLY from verified mirror URLs cached by `check_for_updates` (no untrusted IPC url_override, P0-401).
    fn spawn_download_update(&self, mirror_choice: Option<String>) {
        let ctrl = self.clone();
        self.rt.spawn(async move {
            let (mut info, cancel_flag) = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                if st.update_in_progress {
                    return;
                }
                let Some(cached) = st.last_update_info.clone() else {
                    drop(st);
                    ctrl.send_toast_i18n("error", "toast_no_update_metadata", json!({}));
                    ctrl.emit_update_state(UpdateStatePayload {
                        stage: "error".to_string(),
                        mirror: "storm".to_string(),
                        downloaded: 0,
                        total: 0,
                        pct: 0,
                        speed_bps: 0,
                        eta_secs: None,
                        error_key: Some("toast_no_update_metadata".to_string()),
                        error_args: json!({}),
                        can_switch_mirror: false,
                        alt_mirror: None,
                    });
                    return;
                };
                let flag = Arc::new(AtomicBool::new(false));
                st.update_in_progress = true;
                st.update_cancel_flag = Some(Arc::clone(&flag));
                (cached, flag)
            };

            let normalized_mirror = match mirror_choice.as_deref() {
                Some("github") if !info.github_download_url.is_empty() => {
                    info.download_url = info.github_download_url.clone();
                    if !info.github_asset_name.is_empty() {
                        info.asset_name = info.github_asset_name.clone();
                    }
                    if info.github_asset_size > 0 {
                        info.asset_size = info.github_asset_size;
                    }
                    if !info.github_asset_sha256.is_empty() {
                        info.asset_sha256 = info.github_asset_sha256.clone();
                    }
                    "github".to_string()
                }
                Some("stormgamesworld") | Some("sgw") | Some("storm")
                    if !info.sgw_download_url.is_empty() =>
                {
                    info.download_url = info.sgw_download_url.clone();
                    if !info.sgw_asset_name.is_empty() {
                        info.asset_name = info.sgw_asset_name.clone();
                    }
                    if info.sgw_asset_size > 0 {
                        info.asset_size = info.sgw_asset_size;
                    }
                    if !info.sgw_asset_sha256.is_empty() {
                        info.asset_sha256 = info.sgw_asset_sha256.clone();
                    }
                    "storm".to_string()
                }
                _ => {
                    if !info.sgw_download_url.is_empty() && info.source != "github" {
                        info.download_url = info.sgw_download_url.clone();
                        if !info.sgw_asset_name.is_empty() {
                            info.asset_name = info.sgw_asset_name.clone();
                        }
                        if info.sgw_asset_size > 0 {
                            info.asset_size = info.sgw_asset_size;
                        }
                        "storm".to_string()
                    } else if !info.github_download_url.is_empty() {
                        info.download_url = info.github_download_url.clone();
                        if !info.github_asset_name.is_empty() {
                            info.asset_name = info.github_asset_name.clone();
                        }
                        if info.github_asset_size > 0 {
                            info.asset_size = info.github_asset_size;
                        }
                        "github".to_string()
                    } else {
                        "storm".to_string()
                    }
                }
            };

            let alt_mirror = if normalized_mirror == "storm" && !info.github_download_url.is_empty()
            {
                Some("github".to_string())
            } else if normalized_mirror == "github" && !info.sgw_download_url.is_empty() {
                Some("storm".to_string())
            } else {
                None
            };

            ctrl.emit_update_state(UpdateStatePayload {
                stage: "connecting".to_string(),
                mirror: normalized_mirror.clone(),
                downloaded: 0,
                total: info.asset_size,
                pct: 0,
                speed_bps: 0,
                eta_secs: None,
                error_key: None,
                error_args: json!({}),
                can_switch_mirror: alt_mirror.is_some(),
                alt_mirror: alt_mirror.clone(),
            });

            let ctrl_prog = ctrl.clone();
            let mir_prog = normalized_mirror.clone();
            let alt_prog = alt_mirror.clone();
            let dl_res = updater::download_installer(
                &ctrl.http,
                &info,
                Some(normalized_mirror.as_str()),
                &cancel_flag,
                move |ev| {
                    ctrl_prog.emit_update_state(UpdateStatePayload {
                        stage: ev.stage.to_string(),
                        mirror: mir_prog.clone(),
                        downloaded: ev.downloaded,
                        total: ev.total,
                        pct: ev.pct,
                        speed_bps: ev.speed_bps,
                        eta_secs: ev.eta_secs,
                        error_key: None,
                        error_args: json!({}),
                        can_switch_mirror: alt_prog.is_some(),
                        alt_mirror: alt_prog.clone(),
                    });
                },
            )
            .await;

            match dl_res {
                Ok(installer_path) => {
                    ctrl.emit_update_state(UpdateStatePayload {
                        stage: "launching".to_string(),
                        mirror: normalized_mirror.clone(),
                        downloaded: info.asset_size,
                        total: info.asset_size,
                        pct: 100,
                        speed_bps: 0,
                        eta_secs: Some(0),
                        error_key: None,
                        error_args: json!({}),
                        can_switch_mirror: false,
                        alt_mirror: None,
                    });

                    let current_dir = std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
                    let args = updater::build_installer_launch_args(
                        storage::is_portable_mode(),
                        current_dir.as_deref(),
                    );
                    let launch_path = installer_path.clone();
                    let launch_args = args.clone();
                    let launch_res = tokio::task::spawn_blocking(move || {
                        launch_installer_elevated(&launch_path, &launch_args)
                    })
                    .await
                    .unwrap_or(Err(1));

                    match launch_res {
                        Ok(()) => {
                            ctrl.emit_update_state(UpdateStatePayload {
                                stage: "restarting".to_string(),
                                mirror: normalized_mirror.clone(),
                                downloaded: info.asset_size,
                                total: info.asset_size,
                                pct: 100,
                                speed_bps: 0,
                                eta_secs: Some(0),
                                error_key: None,
                                error_args: json!({}),
                                can_switch_mirror: false,
                                alt_mirror: None,
                            });
                            tokio::time::sleep(Duration::from_millis(650)).await;
                            {
                                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                                st.update_in_progress = false;
                                st.update_cancel_flag = None;
                            }
                            let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
                        }
                        Err(code) => {
                            {
                                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                                st.update_in_progress = false;
                                st.update_cancel_flag = None;
                            }
                            let (err_key, err_args) = if code == 5 || code == 1223 {
                                ("update_err_uac_cancelled", json!({}))
                            } else {
                                ("update_err_launch", json!({ "code": code }))
                            };
                            ctrl.send_toast_i18n("error", err_key, err_args.clone());
                            ctrl.emit_update_state(UpdateStatePayload {
                                stage: "error".to_string(),
                                mirror: normalized_mirror.clone(),
                                downloaded: info.asset_size,
                                total: info.asset_size,
                                pct: 100,
                                speed_bps: 0,
                                eta_secs: None,
                                error_key: Some(err_key.to_string()),
                                error_args: err_args,
                                can_switch_mirror: false,
                                alt_mirror: None,
                            });
                        }
                    }
                }
                Err(updater::UpdateDownloadError::Cancelled) => {
                    {
                        let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        st.update_in_progress = false;
                        st.update_cancel_flag = None;
                    }
                    ctrl.emit_update_state(UpdateStatePayload {
                        stage: "cancelled".to_string(),
                        mirror: normalized_mirror,
                        downloaded: 0,
                        total: info.asset_size,
                        pct: 0,
                        speed_bps: 0,
                        eta_secs: None,
                        error_key: Some("update_stage_cancelled".to_string()),
                        error_args: json!({}),
                        can_switch_mirror: false,
                        alt_mirror: None,
                    });
                }
                Err(updater::UpdateDownloadError::Failed { key, args }) => {
                    {
                        let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        st.update_in_progress = false;
                        st.update_cancel_flag = None;
                    }
                    ctrl.send_toast_i18n("error", key, args.clone());
                    ctrl.emit_update_state(UpdateStatePayload {
                        stage: "error".to_string(),
                        mirror: normalized_mirror,
                        downloaded: 0,
                        total: info.asset_size,
                        pct: 0,
                        speed_bps: 0,
                        eta_secs: None,
                        error_key: Some(key.to_string()),
                        error_args: args,
                        can_switch_mirror: alt_mirror.is_some(),
                        alt_mirror,
                    });
                }
            }
        });
    }

    fn import_backup_raw(&self, raw: String) {
        let ctrl_bg = self.clone();
        self.rt.spawn_blocking(move || {
            let (mut accounts_clone, mut settings_clone) = {
                let st = ctrl_bg.state.lock().unwrap_or_else(|e| e.into_inner());
                (st.accounts.clone(), st.settings.clone())
            };
            let res = match storage::import_safe_backup_json(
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
                    let mut st = ctrl_bg.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.accounts = accounts_clone.clone();
                    st.settings = settings_clone.clone();
                    Ok((count, accounts_clone, settings_clone))
                }
                Err(e) => Err(e),
            };
            match res {
                Ok((count, accounts_snap, settings_snap)) => {
                    let _ = storage::save_accounts(&accounts_snap);
                    // Local-only save during backup restore so ecosystem_profile.json is never clobbered (P0-743)
                    let _ = storage::save_settings_local_only(&settings_snap);
                    ctrl_bg.push_state();
                    ctrl_bg.send_toast_i18n("success", "toast_backup_imported", json!({ "count": count }));
                }
                Err(err) => {
                    ctrl_bg.send_toast("error", &err);
                }
            }
        });
    }

    fn import_backup_from_path(&self, path: &Path) {
        let is_json = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("json"))
            .unwrap_or(false);
        if !is_json {
            self.send_toast_i18n("error", "toast_drop_json_only", json!({}));
            return;
        }
        let path_owned = path.to_path_buf();
        let ctrl_bg = self.clone();
        self.rt.spawn_blocking(move || match storage::read_backup_file_guarded(&path_owned) {
            Ok(raw) => ctrl_bg.import_backup_raw(raw),
            Err(err) => ctrl_bg.send_toast("error", &err),
        });
    }

    fn handle_deep_link(&self, raw: &str) {
        // Also support dropping or passing a local `.json` backup path via CLI
        let p = Path::new(raw.trim().trim_matches('"'));
        if p.is_absolute()
            && p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("json"))
                .unwrap_or(false)
            && p.is_file()
        {
            self.import_backup_from_path(p);
            return;
        }

        let Some(link) = ecosystem::parse_storm_uri(raw) else {
            return;
        };
        match link {
            StormDeepLink::Open => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
            }
            StormDeepLink::Refresh => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                self.spawn_refresh_all(true);
            }
            StormDeepLink::Settings => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                let _ = self.proxy.send_event(UserEvent::EvalJs(
                    "window.__stormNavigate && window.__stormNavigate('settings');".to_string(),
                ));
            }
            StormDeepLink::Accounts => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                let _ = self.proxy.send_event(UserEvent::EvalJs(
                    "window.__stormNavigate && window.__stormNavigate('accounts');".to_string(),
                ));
            }
            StormDeepLink::WhenReset => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                let _ = self.proxy.send_event(UserEvent::EvalJs(
                    "window.__stormNavigate && window.__stormNavigate('whenreset');".to_string(),
                ));
            }
            StormDeepLink::BestAccount => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                let now = Utc::now();
                let today = chrono::Local::now().date_naive();
                let best_opt = {
                    let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(best) = ecosystem::compute_best_ready_account_at(&st.accounts, now, today) {
                        st.active_account_id = Some(best.account_id.clone());
                        Some(best.account_label)
                    } else {
                        None
                    }
                };
                if let Some(label) = best_opt {
                    self.push_state();
                    self.send_toast_i18n("success", "toast_best_selected", json!({ "label": label }));
                }
            }
            StormDeepLink::SelectAccount(id) => {
                let _ = self.proxy.send_event(UserEvent::ShowWindow);
                let found = {
                    let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    if st.accounts.iter().any(|a| a.id == id) {
                        st.active_account_id = Some(id);
                        true
                    } else {
                        false
                    }
                };
                if found {
                    self.push_state();
                }
            }
        }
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
        "es" | "pt-BR" => ("d", "h", "m"),
        "it" => ("g", "h", "m"),
        "vi" => ("n", "g", "p"),
        "ar" => ("ي", "س", "د"),
        "ur" => ("دن", "گھ", "من"),
        "hi" => ("दि", "घं", "मि"),
        "bn" => ("দি", "ঘ", "মি"),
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
        (WindowKind::FiveHour, "fr") => "5h",
        (WindowKind::Weekly, "fr") => "7j",
        (WindowKind::FiveHour, "it") => "5h",
        (WindowKind::Weekly, "it") => "7g",
        (WindowKind::FiveHour, "zh") => "5时",
        (WindowKind::Weekly, "zh") => "7天",
        (WindowKind::FiveHour, "ja") => "5時",
        (WindowKind::Weekly, "ja") => "7日",
        (WindowKind::FiveHour, "ar") => "5س",
        (WindowKind::Weekly, "ar") => "7ي",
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
            "de" => "Naechster",
            "es" => "Proximo",
            "fr" => "Prochain",
            "it" => "Prossimo",
            "pt-BR" => "Proximo",
            "vi" => "Tiep theo",
            "ar" => "التالي",
            "ur" => "اگلا",
            "hi" => "अगला",
            "bn" => "পরবর্তী",
            "ja" => "次回",
            "zh" => "下次",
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

fn format_reset_ready_balloon(label: &str, kind: WindowKind, lang: &str) -> (String, String) {
    let tag = format_window_tag(kind, lang);
    let body = match lang {
        "ru" => format!("Лимит {tag} восстановлен до 100% - {label}"),
        "uk" => format!("Ліміт {tag} відновлено до 100% - {label}"),
        "be" => format!("Ліміт {tag} адноўлены да 100% - {label}"),
        "de" => format!("Limit {tag} auf 100% zurueckgesetzt - {label}"),
        "es" => format!("Limite {tag} restaurado al 100% - {label}"),
        "fr" => format!("Limite {tag} reinitialisee a 100% - {label}"),
        "it" => format!("Limite {tag} ripristinato al 100% - {label}"),
        "pt-BR" => format!("Limite {tag} restaurado para 100% - {label}"),
        "vi" => format!("Gioi han {tag} da khoi phuc 100% - {label}"),
        "ar" => format!("تمت إعادة تعيين حد {tag} إلى 100% - {label}"),
        "ur" => format!("{tag} حد 100% بحال ہو گئی - {label}"),
        "hi" => format!("{tag} सीमा 100% पर रीसेट हो गई - {label}"),
        "bn" => format!("{tag} সীমা 100% পুনরুদ্ধার হয়েছে - {label}"),
        "ja" => format!("{tag}の上限が100%に回復しました - {label}"),
        "zh" => format!("{tag} 额度已恢复至 100% - {label}"),
        _ => format!("{tag} quota reset to 100% - {label}"),
    };
    (APP_TITLE.to_string(), body)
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

    let launch_arg = collect_launch_arg();
    if activate_existing_instance(launch_arg.as_deref()) {
        return;
    }

    let settings = storage::load_settings();
    let load_report = storage::load_accounts_with_recovery();
    let mut accounts = load_report.accounts;
    let startup_notice = if let Some(ref src) = load_report.recovered_from {
        Some((
            "success".to_string(),
            "toast_accounts_recovered".to_string(),
            json!({ "src": src, "count": accounts.len() }),
        ))
    } else if load_report.load_error.is_some() {
        let qname = load_report
            .quarantined_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("accounts.corrupt.json");
        Some((
            "error".to_string(),
            "toast_accounts_corrupt".to_string(),
            json!({ "file": qname }),
        ))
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

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .expect("Failed to start Tokio runtime"),
    );

    // Tuned HTTP/2 + gzip/deflate pooled client (P0-203)
    let http = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .tcp_nodelay(true)
        .pool_idle_timeout(Duration::from_secs(90))
        .pool_max_idle_per_host(6)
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

    let initial_telemetry = process_telemetry();
    let state = Arc::new(Mutex::new(BackendState {
        settings: settings.clone(),
        accounts,
        active_account_id,
        whenreset: cached_whenreset,
        ecosystem_apps: Vec::new(),
        is_refreshing: false,
        oauth_in_progress: false,
        oauth_cancel_tx: None,
        last_accounts_refresh: None,
        last_whenreset_refresh: None,
        last_update_info: None,
        update_in_progress: false,
        update_cancel_flag: None,
        startup_notice,
        cached_telemetry: initial_telemetry,
        pending_deep_link: launch_arg,
    }));

    let ctrl = AppController {
        state: Arc::clone(&state),
        http,
        rt: Arc::clone(&rt),
        proxy: proxy.clone(),
    };

    let window = WindowBuilder::new()
        .with_title(APP_TITLE)
        .with_decorations(false)
        .with_transparent(false)
        .with_visible(false)
        .build(&event_loop)
        .expect("Failed to create main window");
    let win_hwnd = window.hwnd();
    apply_native_window_icon(win_hwnd);
    let mut last_dwm_dark: Option<i32> = None;
    let mut last_topmost: Option<bool> = None;
    apply_dwm_window_attributes(win_hwnd, &settings.theme, &mut last_dwm_dark);
    apply_saved_window_geometry(&window, &settings);
    install_main_window_subclass(win_hwnd, proxy.clone());

    let taskbar_ctrl = taskbar::TaskbarController::new();
    {
        let st = state.lock().unwrap_or_else(|e| e.into_inner());
        let eff_lang = storage::resolve_effective_language(&st.settings.language);
        let tray_tip = format_tray_tooltip(&st.accounts, &eff_lang);
        tray_handle.update_tooltip(&tray_tip);
        taskbar_ctrl.set_thumbnail_tooltip(win_hwnd, format_taskbar_tooltip());
    }

    let ipc_ctrl = ctrl.clone();
    let dnd_proxy = proxy.clone();
    let mut web_context = WebContext::new(Some(storage::webview_data_dir()));
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color(models::theme_bg_rgba(&settings.theme))
        .with_custom_protocol("storm".to_string(), move |_id, request| {
            let path = request.uri().path();
            let (status, mime, body, cache_immutable): (u16, &str, Cow<'static, [u8]>, bool) =
                match path {
                    "/" | "/index.html" => (
                        200,
                        "text/html; charset=utf-8",
                        Cow::Borrowed(UI_INDEX_HTML),
                        false,
                    ),
                    "/fonts.css" => (
                        200,
                        "text/css; charset=utf-8",
                        Cow::Borrowed(embedded_fonts::UI_FONTS_CSS.as_bytes()),
                        true,
                    ),
                    "/styles.css" => (
                        200,
                        "text/css; charset=utf-8",
                        Cow::Borrowed(UI_STYLES_CSS),
                        true,
                    ),
                    "/storm_prism_addon.css" => (
                        200,
                        "text/css; charset=utf-8",
                        Cow::Borrowed(UI_PRISM_ADDON_CSS),
                        true,
                    ),
                    "/storm_prism.js" => (
                        200,
                        "application/javascript; charset=utf-8",
                        Cow::Borrowed(UI_PRISM_JS),
                        true,
                    ),
                    "/i18n.js" => (
                        200,
                        "application/javascript; charset=utf-8",
                        Cow::Borrowed(UI_I18N_JS),
                        true,
                    ),
                    "/storm_uniform_icon_grid.js" => (
                        200,
                        "application/javascript; charset=utf-8",
                        Cow::Borrowed(UI_UNIFORM_ICON_GRID_JS),
                        true,
                    ),
                    "/guide.js" => (
                        200,
                        "application/javascript; charset=utf-8",
                        Cow::Borrowed(UI_GUIDE_JS),
                        true,
                    ),
                    "/app.js" => (
                        200,
                        "application/javascript; charset=utf-8",
                        Cow::Borrowed(UI_APP_JS),
                        true,
                    ),
                    "/icon.png" => (200, "image/png", Cow::Borrowed(ICON_PNG_BYTES), true),
                    "/guide/main.png" => (200, "image/png", Cow::Borrowed(GUIDE_MAIN_PNG), true),
                    "/guide/vault.png" => (200, "image/png", Cow::Borrowed(GUIDE_VAULT_PNG), true),
                    "/guide/whenreset.png" => {
                        (200, "image/png", Cow::Borrowed(GUIDE_WHENRESET_PNG), true)
                    }
                    "/guide/settings.png" => {
                        (200, "image/png", Cow::Borrowed(GUIDE_SETTINGS_PNG), true)
                    }
                    p if p.starts_with("/fonts/") => {
                        if let Some(bytes) = embedded_fonts::get_font(p) {
                            (200, "font/woff2", Cow::Borrowed(bytes), true)
                        } else {
                            (404, "text/plain; charset=utf-8", Cow::Borrowed(b""), false)
                        }
                    }
                    _ => (
                        404,
                        "text/plain; charset=utf-8",
                        Cow::Borrowed(b"Not Found"),
                        false,
                    ),
                };
            let mut builder = Response::builder()
                .status(status)
                .header(CONTENT_TYPE, mime);
            if path == "/" || path == "/index.html" {
                builder = builder.header(
                    "Content-Security-Policy",
                    "default-src 'self' http://storm.localhost storm:; style-src 'self' 'unsafe-inline' http://storm.localhost storm:; script-src 'self' http://storm.localhost storm:; img-src 'self' http://storm.localhost storm: data: https:; font-src 'self' http://storm.localhost storm: data:; connect-src 'none'; object-src 'none'; form-action 'none'; frame-ancestors 'none'; base-uri 'none';",
                );
            }
            if cache_immutable {
                builder = builder.header(CACHE_CONTROL, "public, max-age=31536000, immutable");
            }
            builder.body(body).unwrap_or_else(|_| {
                Response::builder()
                    .status(500)
                    .body(Cow::Borrowed(b"Internal error".as_slice()))
                    .unwrap_or_else(|_| Response::new(Cow::Borrowed(b"".as_slice())))
            })
        })
        .with_navigation_handler(|uri| {
            uri.starts_with("http://storm.localhost/")
                || uri == "http://storm.localhost"
                || uri.starts_with("storm://")
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                let _ = dnd_proxy.send_event(UserEvent::DragHoverState(true));
                true
            }
            DragDropEvent::Leave => {
                let _ = dnd_proxy.send_event(UserEvent::DragHoverState(false));
                true
            }
            DragDropEvent::Drop { paths, .. } => {
                let _ = dnd_proxy.send_event(UserEvent::DragHoverState(false));
                let list: Vec<String> = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();
                if !list.is_empty() {
                    let _ = dnd_proxy.send_event(UserEvent::DragDropPaths(list));
                }
                true
            }
            _ => false,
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

    // Re-apply elevated Law 71 RevokeDragDrop AFTER WebView2 builds WRY_WEBVIEW child HWNDs (P0-744)
    revoke_elevated_webview_drag_drop(win_hwnd);

    // Background ecosystem self-registration + sibling app discovery (P1-103)
    {
        let eco_ctrl = ctrl.clone();
        rt.spawn_blocking(move || {
            ecosystem::register_self_in_ecosystem();
            let apps = ecosystem::discover_ecosystem_apps();
            {
                let mut st = eco_ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                st.ecosystem_apps = apps;
            }
            eco_ctrl.emit_status_feed_async();
            eco_ctrl.push_state();
        });
    }

    // Live background watcher for %AppData%\STORM\ecosystem_profile.json (P1-101)
    {
        let watch_ctrl = ctrl.clone();
        rt.spawn(async move {
            let eco_path = storage::ecosystem_profile_path();
            let watcher = Arc::new(Mutex::new(ecosystem::ProfileWatcherState::default()));
            // Seed initial hash + appearance_rev cleanly (handles missing file at startup, P0-731)
            {
                let w = Arc::clone(&watcher);
                let p = eco_path.clone();
                let _ = tokio::task::spawn_blocking(move || {
                    let mut guard = w.lock().unwrap_or_else(|e| e.into_inner());
                    guard.seed(&p);
                })
                .await;
            }
            let mut interval = tokio::time::interval(Duration::from_secs(2));
            loop {
                interval.tick().await;
                let sync_enabled = watch_ctrl
                    .state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .settings
                    .sync_ecosystem_profile;
                if !sync_enabled {
                    continue;
                }
                let w = Arc::clone(&watcher);
                let p = eco_path.clone();
                let ext_profile = tokio::task::spawn_blocking(move || {
                    let mut guard = w.lock().unwrap_or_else(|e| e.into_inner());
                    guard.check_external_change(&p)
                })
                .await
                .ok()
                .flatten();

                if let Some(prof) = ext_profile {
                    let changed_snapshot = {
                        let mut st = watch_ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        if storage::apply_ecosystem_profile(&mut st.settings, &prof) {
                            Some(st.settings.clone())
                        } else {
                            None
                        }
                    };
                    if let Some(snap) = changed_snapshot {
                        watch_ctrl.persist_settings_async(snap, false);
                        let _ = watch_ctrl.proxy.send_event(UserEvent::EcosystemProfileChanged);
                    }
                }
            }
        });
    }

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

    let window_visible = Arc::new(AtomicBool::new(false));
    let bg_visible = Arc::clone(&window_visible);
    // Periodic background refresh, 10s telemetry cache & tooltip loop (P0-202, P1-202, P2-748)
    let bg_ctrl = ctrl.clone();
    rt.spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        bg_ctrl.spawn_refresh_all(false);

        let mut ticker = tokio::time::interval(Duration::from_secs(10));
        let mut tick_count: u64 = 0;
        loop {
            ticker.tick().await;
            tick_count += 1;

            // Skip expensive TH32CS_SNAPTHREAD telemetry scan while hidden in tray (P2-748)
            if bg_visible.load(Ordering::Relaxed) {
                let telem = tokio::task::spawn_blocking(process_telemetry)
                    .await
                    .unwrap_or((0, 0));
                {
                    let mut st = bg_ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.cached_telemetry = telem;
                }
                let _ = bg_ctrl
                    .proxy
                    .send_event(UserEvent::TelemetryTick(TelemetryPatch {
                        ram_mb: telem.0,
                        thread_count: telem.1,
                    }));
            }

            // Refresh ecosystem running-status every 30s when visible
            if tick_count % 3 == 0 && bg_visible.load(Ordering::Relaxed) {
                bg_ctrl.spawn_refresh_ecosystem_apps();
            }

            let (should_acc, should_wr) = {
                let st = bg_ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
    let mut last_is_max: Option<bool> = None;
    let mut fullscreen_state = FullscreenRestoreState::default();
    let mut last_reported_visible: Option<bool> = None;
    let mut last_bg_theme: Option<String> = Some(settings.theme.clone());
    let mut pending_state_while_hidden = false;
    event_loop.run(move |event, _, control_flow| {
        let _ = &web_context;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                let is_max = window.is_maximized();
                if last_is_max != Some(is_max) {
                    last_is_max = Some(is_max);
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormWindowState && window.__stormWindowState({{maximized:{is_max}}});"
                    ));
                }
                sync_window_visibility(
                    &window,
                    &webview,
                    &ctrl,
                    &window_visible,
                    &mut last_reported_visible,
                    &mut pending_state_while_hidden,
                );
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                sync_window_visibility(
                    &window,
                    &webview,
                    &ctrl,
                    &window_visible,
                    &mut last_reported_visible,
                    &mut pending_state_while_hidden,
                );
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                persist_window_geometry(&window, &ctrl);
                let close_to_tray = ctrl
                    .state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .settings
                    .close_to_tray;
                if close_to_tray {
                    window.set_visible(false);
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                } else {
                    let _ = webview.evaluate_script(
                        "window.__stormRequestExit && window.__stormRequestExit();",
                    );
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::UiReady => {
                    revoke_elevated_webview_drag_drop(win_hwnd);
                    raise_snap_overlay_top();
                    if !shown_once {
                        shown_once = true;
                        window.set_visible(true);
                        window.set_focus();
                    }
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                    let pending = ctrl
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .pending_deep_link
                        .take();
                    if let Some(arg) = pending {
                        ctrl.handle_deep_link(&arg);
                    }
                }
                UserEvent::SyncVisibility => {
                    if shown_once {
                        sync_window_visibility(
                            &window,
                            &webview,
                            &ctrl,
                            &window_visible,
                            &mut last_reported_visible,
                            &mut pending_state_while_hidden,
                        );
                    }
                }
                UserEvent::ShowWindow => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    raise_snap_overlay_top();
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                }
                UserEvent::HideToTray => {
                    persist_window_geometry(&window, &ctrl);
                    let close_to_tray = ctrl
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .settings
                        .close_to_tray;
                    if close_to_tray {
                        window.set_visible(false);
                        sync_window_visibility(
                            &window,
                            &webview,
                            &ctrl,
                            &window_visible,
                            &mut last_reported_visible,
                            &mut pending_state_while_hidden,
                        );
                    } else {
                        let _ = webview.evaluate_script(
                            "window.__stormRequestExit && window.__stormRequestExit();",
                        );
                    }
                }
                UserEvent::MinimizeWindow => {
                    window.set_minimized(true);
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                }
                UserEvent::ToggleMaximizeWindow => {
                    if fullscreen_state.is_fullscreen {
                        let _ = fullscreen_state.take_restore();
                        window.set_fullscreen(None);
                    }
                    let next_max = !window.is_maximized();
                    window.set_maximized(next_max);
                    last_is_max = Some(next_max);
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormWindowState && window.__stormWindowState({{maximized:{next_max},fullscreen:false}});"
                    ));
                }
                UserEvent::ToggleFullscreen => {
                    if !fullscreen_state.is_fullscreen {
                        let was_maximized = window.is_maximized();
                        let normal_rect = if was_maximized {
                            None
                        } else {
                            window.outer_position().ok().map(|p| {
                                let sz = window.inner_size();
                                (p.x, p.y, sz.width, sz.height)
                            })
                        };
                        fullscreen_state.capture_enter(was_maximized, normal_rect);
                        window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                        let is_max = window.is_maximized();
                        last_is_max = Some(is_max);
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormWindowState && window.__stormWindowState({{maximized:{is_max},fullscreen:true}});"
                        ));
                    } else if let Some((was_maximized, normal_rect)) = fullscreen_state.take_restore() {
                        window.set_fullscreen(None);
                        if was_maximized {
                            window.set_maximized(true);
                        } else {
                            window.set_maximized(false);
                            if let Some((x, y, w, h)) = normal_rect {
                                if w >= 360 && h >= 420 {
                                    window.set_inner_size(PhysicalSize::new(w, h));
                                    window.set_outer_position(PhysicalPosition::new(x, y));
                                }
                            }
                        }
                        let is_max = window.is_maximized();
                        last_is_max = Some(is_max);
                        raise_snap_overlay_top();
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormWindowState && window.__stormWindowState({{maximized:{is_max},fullscreen:false}});"
                        ));
                    }
                }
                UserEvent::ExitFullscreen => {
                    if let Some((was_maximized, normal_rect)) = fullscreen_state.take_restore() {
                        window.set_fullscreen(None);
                        if was_maximized {
                            window.set_maximized(true);
                        } else {
                            window.set_maximized(false);
                            if let Some((x, y, w, h)) = normal_rect {
                                if w >= 360 && h >= 420 {
                                    window.set_inner_size(PhysicalSize::new(w, h));
                                    window.set_outer_position(PhysicalPosition::new(x, y));
                                }
                            }
                        }
                        let is_max = window.is_maximized();
                        last_is_max = Some(is_max);
                        raise_snap_overlay_top();
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormWindowState && window.__stormWindowState({{maximized:{is_max},fullscreen:false}});"
                        ));
                    }
                }
                UserEvent::UpdateSnapOverlay(rect) => {
                    sync_snap_overlay_hwnd(win_hwnd, rect);
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::ApplyWindowMode {
                    compact,
                    always_on_top,
                } => {
                    if compact {
                        persist_window_geometry(&window, &ctrl);
                        apply_window_mode(&window, true, always_on_top);
                    } else {
                        let snap = ctrl
                            .state
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .settings
                            .clone();
                        apply_saved_window_geometry(&window, &snap);
                    }
                    last_topmost = Some(always_on_top || compact);
                }
                UserEvent::ToggleCompact => {
                    let was_compact = ctrl
                        .state
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .settings
                        .compact_mode;
                    if !was_compact {
                        persist_window_geometry(&window, &ctrl);
                    }
                    let (compact, top, snap) = {
                        let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        st.settings.compact_mode = !st.settings.compact_mode;
                        (
                            st.settings.compact_mode,
                            st.settings.always_on_top,
                            st.settings.clone(),
                        )
                    };
                    ctrl.persist_settings_async(snap.clone(), false);
                    if compact {
                        apply_window_mode(&window, true, top);
                    } else {
                        apply_saved_window_geometry(&window, &snap);
                    }
                    last_topmost = Some(top || compact);
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                    ctrl.push_state();
                }
                UserEvent::RefreshAll => {
                    ctrl.spawn_refresh_all(true);
                }
                UserEvent::PowerResume => {
                    push_active_totp_patch(&ctrl, None);
                    ctrl.push_state();
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                    ctrl.spawn_refresh_all(false);
                }
                UserEvent::EcosystemProfileChanged => {
                    ctrl.push_state();
                }
                UserEvent::DeepLink(arg) => {
                    ctrl.handle_deep_link(&arg);
                }
                UserEvent::DragHoverState(active) => {
                    let flag = if active { "true" } else { "false" };
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormDragState && window.__stormDragState({flag});"
                    ));
                }
                UserEvent::DragDropPaths(paths) => {
                    if let Some(first) = paths.first() {
                        ctrl.import_backup_from_path(Path::new(first));
                    }
                }
                UserEvent::ResetReadyNotify { title, body } => {
                    tray_handle.show_balloon(&title, &body);
                }
                UserEvent::OpenAbout => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
                    let _ = webview.evaluate_script(
                        "window.__stormOpenAbout && window.__stormOpenAbout();",
                    );
                }
                UserEvent::CheckUpdates => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    sync_window_visibility(
                        &window,
                        &webview,
                        &ctrl,
                        &window_visible,
                        &mut last_reported_visible,
                        &mut pending_state_while_hidden,
                    );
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
                UserEvent::UpdateState(payload) => {
                    if let Ok(json) = serde_json::to_string(&*payload) {
                        let script = format!(
                            "window.__stormOnUpdateState && window.__stormOnUpdateState({json});"
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::ExitApp => {
                    destroy_snap_overlay();
                    persist_window_geometry(&window, &ctrl);
                    tray_handle.shutdown();
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::UpdateTooltips => {
                    let tray_tip = {
                        let st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                        let eff_lang = storage::resolve_effective_language(&st.settings.language);
                        format_tray_tooltip(&st.accounts, &eff_lang)
                    };
                    tray_handle.update_tooltip(&tray_tip);
                }
                UserEvent::TelemetryTick(patch) => {
                    if compute_effective_window_visible(window.is_visible(), window.is_minimized()) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormPatchTelemetry && window.__stormPatchTelemetry({},{});",
                            patch.ram_mb, patch.thread_count
                        ));
                    }
                }
                UserEvent::InitStatic(boot) => {
                    if let Ok(json) = serde_json::to_string(&*boot) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormInitStatic && window.__stormInitStatic({json});"
                        ));
                    }
                }
                UserEvent::PatchTotp(patch) => {
                    if let Ok(json) = serde_json::to_string(&patch) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormPatchTotp && window.__stormPatchTotp({json});"
                        ));
                    }
                }
                UserEvent::PushState(payload) => {
                    apply_dwm_window_attributes(win_hwnd, &payload.settings.theme, &mut last_dwm_dark);
                    if last_bg_theme.as_deref() != Some(payload.settings.theme.as_str()) {
                        let _ = webview.set_background_color(models::theme_bg_rgba(&payload.settings.theme));
                        last_bg_theme = Some(payload.settings.theme.clone());
                    }
                    let eff_lang = storage::resolve_effective_language(&payload.settings.language);
                    tray_handle.update_theme(
                        &payload.settings.theme,
                        &payload.settings.accent,
                        &eff_lang,
                        payload.settings.compact_mode,
                    );
                    let tray_tip = if let Some(ref n) = payload.nearest_reset {
                        format!(
                            "STORM LIMITS - {} ({}): {}",
                            n.account_label,
                            format_window_tag(n.window_kind, &eff_lang),
                            format_short_duration((n.reset_time - Utc::now()).num_seconds(), &eff_lang)
                        )
                    } else {
                        "STORM LIMITS".to_string()
                    };
                    tray_handle.update_tooltip(&tray_tip);

                    let desired_top = payload.settings.always_on_top || payload.settings.compact_mode;
                    if last_topmost != Some(desired_top) {
                        window.set_always_on_top(desired_top);
                        last_topmost = Some(desired_top);
                    }

                    if !shown_once
                        || compute_effective_window_visible(
                            window.is_visible(),
                            window.is_minimized(),
                        )
                    {
                        if let Ok(json) = serde_json::to_string(&*payload) {
                            let script = format!(
                                "window.__stormReceiveState && window.__stormReceiveState({json});"
                            );
                            let _ = webview.evaluate_script(&script);
                        }
                    } else {
                        pending_state_while_hidden = true;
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
                UserEvent::ToastI18n { kind, key, args } => {
                    let k_json = serde_json::to_string(&kind).unwrap_or_else(|_| "\"info\"".into());
                    let key_json = serde_json::to_string(&key).unwrap_or_else(|_| "\"\"".into());
                    let args_json = serde_json::to_string(&args).unwrap_or_else(|_| "{}".into());
                    let script = format!(
                        "window.__stormToastI18n && window.__stormToastI18n({k_json}, {key_json}, {args_json});"
                    );
                    let _ = webview.evaluate_script(&script);
                }
            },
            _ => {}
        }
    });
}

fn compute_effective_window_visible(is_visible: bool, is_minimized: bool) -> bool {
    is_visible && !is_minimized
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VisibilitySyncPlan {
    should_notify_js: bool,
    visible: bool,
    should_flush_state: bool,
    should_refresh_totp: bool,
}

fn plan_visibility_sync(
    last_reported: Option<bool>,
    effective_visible: bool,
    pending_state_while_hidden: bool,
) -> VisibilitySyncPlan {
    if last_reported == Some(effective_visible) {
        return VisibilitySyncPlan {
            should_notify_js: false,
            visible: effective_visible,
            should_flush_state: false,
            should_refresh_totp: false,
        };
    }
    if effective_visible {
        VisibilitySyncPlan {
            should_notify_js: true,
            visible: true,
            should_flush_state: pending_state_while_hidden,
            should_refresh_totp: true,
        }
    } else {
        VisibilitySyncPlan {
            should_notify_js: true,
            visible: false,
            should_flush_state: false,
            should_refresh_totp: false,
        }
    }
}

fn resolve_totp_target_id(
    accounts: &[AccountRecord],
    req_id: Option<&str>,
    active_account_id: Option<&str>,
) -> Option<String> {
    let valid_req = req_id
        .map(str::trim)
        .filter(|id| !id.is_empty() && accounts.iter().any(|a| a.id == *id))
        .map(String::from);
    if valid_req.is_some() {
        return valid_req;
    }
    let valid_active = active_account_id
        .map(str::trim)
        .filter(|id| !id.is_empty() && accounts.iter().any(|a| a.id == *id))
        .map(String::from);
    valid_active.or_else(|| accounts.first().map(|a| a.id.clone()))
}

fn build_active_totp_patch(ctrl: &AppController, req_id: Option<String>) -> Option<TotpPatch> {
    let st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
    let target_id = resolve_totp_target_id(
        &st.accounts,
        req_id.as_deref(),
        st.active_account_id.as_deref(),
    );
    target_id.and_then(|tid| {
        let acc = st.accounts.iter().find(|a| a.id == tid)?;
        let enc = acc
            .encrypted_totp_secret
            .as_deref()
            .filter(|s| !s.is_empty())?;
        let mut sec = storage::dpapi_decrypt(enc).ok()?;
        let now_unix = Utc::now().timestamp().max(0) as u64;
        let snap = totp::generate_totp(&sec, now_unix).ok();
        zeroize_string(&mut sec);
        snap.map(|s| TotpPatch {
            account_id: tid,
            totp_code: s.code_formatted,
            totp_next_code: s.next_code_formatted,
            totp_window_end_unix: s.window_end_unix,
        })
    })
}

fn push_active_totp_patch(ctrl: &AppController, req_id: Option<String>) {
    if let Some(p) = build_active_totp_patch(ctrl, req_id) {
        let _ = ctrl.proxy.send_event(UserEvent::PatchTotp(p));
    }
}

fn sync_window_visibility(
    window: &tao::window::Window,
    webview: &wry::WebView,
    ctrl: &AppController,
    window_visible: &AtomicBool,
    last_reported_visible: &mut Option<bool>,
    pending_state_while_hidden: &mut bool,
) {
    let effective_visible =
        compute_effective_window_visible(window.is_visible(), window.is_minimized());
    let plan = plan_visibility_sync(
        *last_reported_visible,
        effective_visible,
        *pending_state_while_hidden,
    );
    *last_reported_visible = Some(effective_visible);
    window_visible.store(effective_visible, Ordering::Relaxed);
    if plan.should_notify_js {
        let flag = if plan.visible { "true" } else { "false" };
        let _ = webview.evaluate_script(&format!(
            "window.__stormWindowVisibility && window.__stormWindowVisibility({flag});"
        ));
        if plan.visible {
            raise_snap_overlay_top();
        }
    }
    if plan.should_flush_state {
        *pending_state_while_hidden = false;
        ctrl.push_state();
    }
    if plan.should_refresh_totp {
        push_active_totp_patch(ctrl, None);
    }
}

fn handle_ipc(ctrl: &AppController, msg: IpcMessage) {
    match msg.cmd.as_str() {
        "init" => {
            let boot = ctrl.static_bootstrap_payload();
            let _ = ctrl.proxy.send_event(UserEvent::InitStatic(Box::new(boot)));
            ctrl.push_state();
        }
        "ui_ready" => {
            let _ = ctrl.proxy.send_event(UserEvent::UiReady);
            let notice = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                st.startup_notice.take()
            };
            if let Some((kind, key, args)) = notice {
                ctrl.send_toast_i18n(&kind, &key, args);
            }
        }
        "window_minimize" => {
            let _ = ctrl.proxy.send_event(UserEvent::MinimizeWindow);
        }
        "window_toggle_maximize" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleMaximizeWindow);
        }
        "window_toggle_fullscreen" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleFullscreen);
        }
        "window_exit_fullscreen" => {
            let _ = ctrl.proxy.send_event(UserEvent::ExitFullscreen);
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
        "set_max_btn_rect" => {
            let visible = msg
                .payload
                .get("visible")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let x = msg.payload.get("x").and_then(|v| v.as_i64()).unwrap_or(0).clamp(-32768, 32767) as i32;
            let y = msg.payload.get("y").and_then(|v| v.as_i64()).unwrap_or(0).clamp(-32768, 32767) as i32;
            let w = msg.payload.get("w").and_then(|v| v.as_i64()).unwrap_or(0).clamp(0, 4096) as i32;
            let h = msg.payload.get("h").and_then(|v| v.as_i64()).unwrap_or(0).clamp(0, 4096) as i32;
            let rect = SnapMaxRect { visible, x, y, w, h };
            let _ = ctrl.proxy.send_event(UserEvent::UpdateSnapOverlay(rect));
        }
        "oauth_start" => {
            ctrl.spawn_oauth_login();
        }
        "oauth_cancel" => {
            let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(tx) = st.oauth_cancel_tx.take() {
                let _ = tx.send(true);
            }
            st.oauth_in_progress = false;
            drop(st);
            ctrl.push_state();
        }
        "select_account" => {
            if let Some(id) = msg.payload.get("id").and_then(|x| x.as_str()) {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                if st.accounts.iter().any(|a| a.id == id) {
                    st.active_account_id = Some(id.to_string());
                    drop(st);
                    ctrl.push_state();
                }
            }
        }
        "select_best_account" => {
            let now = Utc::now();
            let today = chrono::Local::now().date_naive();
            let chosen = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(best) = ecosystem::compute_best_ready_account_at(&st.accounts, now, today) {
                    st.active_account_id = Some(best.account_id.clone());
                    Some(best.account_label)
                } else {
                    None
                }
            };
            if let Some(label) = chosen {
                ctrl.push_state();
                ctrl.send_toast_i18n("success", "toast_best_selected", json!({ "label": label }));
            }
        }
        "rename_account" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let alias: Option<String> = msg
                .payload
                .get("alias")
                .and_then(|x| x.as_str())
                .map(|s| s.trim().chars().take(80).collect::<String>())
                .filter(|s| !s.is_empty());
            if !id.is_empty() {
                let snapshot = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(acc) = st.accounts.iter_mut().find(|a| a.id == id) {
                        acc.alias = alias;
                    }
                    st.accounts.clone()
                };
                ctrl.persist_accounts_async(snapshot, false);
                ctrl.push_state();
            }
        }
        "delete_account" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                quota::invalidate_access_token(id);
                let snapshot = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.accounts.retain(|a| a.id != id);
                    if st.active_account_id.as_deref() == Some(id) {
                        st.active_account_id = st.accounts.first().map(|a| a.id.clone());
                    }
                    st.accounts.clone()
                };
                ctrl.persist_accounts_async(snapshot, true);
                ctrl.push_state();
            }
        }
        "add_manual_account" => {
            let label: String = {
                let raw: String = msg
                    .payload
                    .get("label")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Manual Account")
                    .trim()
                    .chars()
                    .take(80)
                    .collect();
                if raw.is_empty() {
                    "Manual Account".to_string()
                } else {
                    raw
                }
            };
            let email: String = msg
                .payload
                .get("email")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .chars()
                .take(160)
                .collect();
            let tier: String = {
                let t: String = msg
                    .payload
                    .get("tier")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Gemini Pro")
                    .trim()
                    .chars()
                    .take(64)
                    .collect();
                if t.is_empty() {
                    "Gemini Pro".to_string()
                } else {
                    t
                }
            };
            let rem_5h = msg
                .payload
                .get("five_hour_percent")
                .and_then(|x| x.as_f64())
                .filter(|v| v.is_finite())
                .map(|p| (p / 100.0).clamp(0.0, 1.0));
            let rem_w = msg
                .payload
                .get("weekly_percent")
                .and_then(|x| x.as_f64())
                .filter(|v| v.is_finite())
                .map(|p| (p / 100.0).clamp(0.0, 1.0));
            // Strictly clamp manual timer inputs to prevent chrono::Duration overflow panic (P1-403)
            let mins_5h = msg
                .payload
                .get("five_hour_minutes")
                .and_then(|x| x.as_i64())
                .filter(|m| *m > 0)
                .map(|m| m.clamp(1, 300));
            let hours_w = msg
                .payload
                .get("weekly_hours")
                .and_then(|x| x.as_i64())
                .filter(|h| *h > 0)
                .map(|h| h.clamp(1, 168));

            let now = Utc::now();
            let r5: Option<DateTime<Utc>> =
                mins_5h.and_then(|m| now.checked_add_signed(chrono::Duration::minutes(m)));
            let rw: Option<DateTime<Utc>> =
                hours_w.and_then(|h| now.checked_add_signed(chrono::Duration::hours(h)));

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

            let snapshot = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                st.accounts.push(acc);
                st.active_account_id = Some(id);
                st.accounts.clone()
            };
            ctrl.persist_accounts_async(snapshot, false);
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
                    .filter(|v| v.is_finite())
                    .map(|p| (p / 100.0).clamp(0.0, 1.0));
                let pw = msg
                    .payload
                    .get("weekly_percent")
                    .and_then(|x| x.as_f64())
                    .filter(|v| v.is_finite())
                    .map(|p| (p / 100.0).clamp(0.0, 1.0));

                let now = Utc::now();
                let snapshot = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
                    st.accounts.clone()
                };
                ctrl.persist_accounts_async(snapshot, false);
                ctrl.send_toast_i18n("success", "toast_timers_saved", json!({}));
                ctrl.push_state();
            }
        }
        "clear_account_timers" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let (is_manual, snapshot) = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
                    (manual, st.accounts.clone())
                };
                ctrl.persist_accounts_async(snapshot, false);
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
        "refresh_ecosystem_apps" => {
            ctrl.spawn_refresh_ecosystem_apps();
        }
        "launch_ecosystem_app" => {
            if let Some(slug) = msg.payload.get("slug").and_then(|x| x.as_str()) {
                let slug_owned = slug.trim().to_string();
                let ctrl_bg = ctrl.clone();
                ctrl.rt.spawn_blocking(move || match ecosystem::launch_ecosystem_app(&slug_owned) {
                    Ok(name) => {
                        ctrl_bg.send_toast_i18n(
                            "success",
                            "toast_ecosystem_launched",
                            json!({ "name": name }),
                        );
                        std::thread::sleep(Duration::from_millis(600));
                        ctrl_bg.spawn_refresh_ecosystem_apps();
                    }
                    Err(err) => {
                        if let Some(key) = err.strip_prefix("ERR:") {
                            ctrl_bg.send_toast_i18n("error", key, json!({}));
                        } else {
                            ctrl_bg.send_toast("error", &err);
                        }
                    }
                });
            }
        }
        "ack_global_reset" => {
            let (wr_to_save, settings_to_save) = {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                let mut wr_clone = None;
                let seen_iso = if let Some(ref mut wr) = st.whenreset {
                    wr.is_new_unseen = false;
                    wr.is_recent_alert = false;
                    let iso = wr
                        .last_reset_at
                        .or_else(|| wr.events.first().map(|e| e.published_at))
                        .unwrap_or_else(Utc::now)
                        .to_rfc3339();
                    wr_clone = Some(wr.clone());
                    iso
                } else {
                    Utc::now().to_rfc3339()
                };
                st.settings.last_seen_global_reset = Some(seen_iso);
                (wr_clone, st.settings.clone())
            };
            if let Some(wr) = wr_to_save {
                ctrl.rt.spawn_blocking(move || {
                    let _ = storage::save_whenreset_cache(&wr);
                });
            }
            ctrl.persist_settings_async(settings_to_save, false);
            ctrl.push_state();
        }
        "update_settings" => {
            // Strictly allowlist & validate incoming settings patch fields (never accept raw DPAPI blobs from JS, P0-402)
            let Some(obj) = msg.payload.as_object() else {
                return;
            };
            let mode_changed;
            let mut eco_field_changed = false;
            let (compact, top, to_save);
            {
                let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                let s = &mut st.settings;
                let prev_compact = s.compact_mode;
                let prev_top = s.always_on_top;

                if let Some(v) = obj.get("theme").and_then(|x| x.as_str()) {
                    let norm = models::normalize_theme_name(v);
                    if s.theme != norm {
                        s.theme = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("accent").and_then(|x| x.as_str()) {
                    let norm = models::normalize_accent_hex(v);
                    if s.accent != norm {
                        s.accent = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("font").and_then(|x| x.as_str()) {
                    let norm = models::normalize_font_name(v);
                    if s.font != norm {
                        s.font = norm;
                        s.font_default_v2_migrated = true;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("scale") {
                    if let Some(norm) = models::normalize_scale_value(v) {
                        if s.scale != norm {
                            s.scale = norm;
                            eco_field_changed = true;
                        }
                    }
                }
                if let Some(v) = obj.get("language").and_then(|x| x.as_str()) {
                    let norm = storage::normalize_language_code(v);
                    if s.language != norm {
                        s.language = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("reduced_motion").and_then(|x| x.as_bool()) {
                    if s.reduced_motion != v {
                        s.reduced_motion = v;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("nav_structure").and_then(|x| x.as_str()) {
                    let norm = models::normalize_nav_structure(v);
                    if s.nav_structure != norm {
                        s.nav_structure = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("icon_pack").and_then(|x| x.as_str()) {
                    let norm = models::normalize_icon_pack(v);
                    if s.icon_pack != norm {
                        s.icon_pack = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("layout_view").and_then(|x| x.as_str()) {
                    let norm = models::normalize_layout_view(v);
                    if s.layout_view != norm {
                        s.layout_view = norm;
                        eco_field_changed = true;
                    }
                }
                if let Some(v) = obj.get("icon_only_nav").and_then(|x| x.as_bool()) {
                    if s.icon_only_nav != v {
                        s.icon_only_nav = v;
                        eco_field_changed = true;
                    }
                    if !v && obj.get("sidebar_collapsed").is_none() && s.nav_structure == "s1" {
                        s.sidebar_collapsed = false;
                    }
                }
                if let Some(v) = obj.get("refresh_interval_secs").and_then(|x| x.as_u64()) {
                    s.refresh_interval_secs = v.clamp(30, 3600);
                }
                if let Some(v) = obj.get("compact_mode").and_then(|x| x.as_bool()) {
                    s.compact_mode = v;
                }
                if let Some(v) = obj.get("always_on_top").and_then(|x| x.as_bool()) {
                    s.always_on_top = v;
                }
                if let Some(v) = obj.get("account_sort").and_then(|x| x.as_str()) {
                    s.account_sort = models::normalize_account_sort(v);
                }
                if let Some(v) = obj.get("close_to_tray").and_then(|x| x.as_bool()) {
                    s.close_to_tray = v;
                }
                if let Some(v) = obj.get("auto_check_updates").and_then(|x| x.as_bool()) {
                    s.auto_check_updates = v;
                }
                if let Some(v) = obj.get("sync_ecosystem_profile").and_then(|x| x.as_bool()) {
                    // Toggling sync itself must NOT clobber ecosystem_profile.json (only explicit appearance changes do, P0-731)
                    s.sync_ecosystem_profile = v;
                }
                if let Some(v) = obj.get("notify_on_reset").and_then(|x| x.as_bool()) {
                    s.notify_on_reset = v;
                }
                if let Some(v) = obj.get("sidebar_collapsed").and_then(|x| x.as_bool()) {
                    s.sidebar_collapsed = v;
                }
                if let Some(v) = obj.get("sidebar_width") {
                    if v.is_null() {
                        s.sidebar_width = None;
                    } else if let Some(w) = v.as_u64() {
                        s.sidebar_width = models::clamp_sidebar_width(Some(w as u32));
                    }
                }
                if let Some(v) = obj.get("settings_modal_w").and_then(|x| x.as_u64()) {
                    s.settings_modal_w = Some((v as u32).clamp(600, 1800));
                }
                if let Some(v) = obj.get("settings_modal_h").and_then(|x| x.as_u64()) {
                    s.settings_modal_h = Some((v as u32).clamp(420, 1200));
                }
                if let Some(cid_val) = obj.get("custom_oauth_client_id") {
                    if cid_val.is_null() {
                        s.custom_oauth_client_id = None;
                    } else if let Some(cid) = cid_val.as_str() {
                        let clean: String = cid.trim().chars().take(256).collect();
                        s.custom_oauth_client_id = if clean.is_empty() { None } else { Some(clean) };
                    }
                }
                if obj
                    .get("clear_custom_oauth_client_secret")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false)
                {
                    if let Some(ref mut old) = s.custom_oauth_client_secret {
                        zeroize_string(old);
                    }
                    s.custom_oauth_client_secret = None;
                    s.custom_oauth_client_secret_dpapi = None;
                } else if let Some(new_sec) = obj
                    .get("custom_oauth_client_secret")
                    .and_then(|x| x.as_str())
                    .map(str::trim)
                    .filter(|sec| !sec.is_empty())
                {
                    let clean: String = new_sec.chars().take(256).collect();
                    s.custom_oauth_client_secret = Some(clean);
                }

                s.font_default_v2_migrated = true;
                mode_changed = prev_compact != s.compact_mode || prev_top != s.always_on_top;
                compact = s.compact_mode;
                top = s.always_on_top;
                to_save = s.clone();
            }
            ctrl.persist_settings_async(to_save, eco_field_changed);
            if mode_changed {
                let _ = ctrl.proxy.send_event(UserEvent::ApplyWindowMode {
                    compact,
                    always_on_top: top,
                });
            }
            ctrl.push_state();
        }
        "totp_refresh" => {
            // Lightweight differential TOTP patch for active or requested account (P0-202, P0-906, P1-909)
            let req_id = msg
                .payload
                .get("id")
                .or_else(|| msg.payload.get("account_id"))
                .and_then(|x| x.as_str())
                .map(String::from);
            push_active_totp_patch(ctrl, req_id);
        }
        "copy_text" => {
            if let Some(txt) = msg.payload.get("text").and_then(|x| x.as_str()) {
                let sensitive = msg
                    .payload
                    .get("sensitive")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false);
                copy_text_to_clipboard(txt, sensitive, &ctrl.rt);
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

            let (mut pw, mut totp_sec, login, recovery_email, exp, pw_remind, decrypt_err) = {
                let st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(acc) = st.accounts.iter().find(|a| a.id == id) {
                    let mut dec_err: Option<String> = None;
                    let pw = if field == "password" || field == "both" {
                        match acc.encrypted_password.as_deref().filter(|s| !s.is_empty()) {
                            Some(enc) => match storage::dpapi_decrypt(enc) {
                                Ok(v) => Some(v),
                                Err(e) => {
                                    dec_err = Some(e);
                                    None
                                }
                            },
                            None => None,
                        }
                    } else {
                        None
                    };
                    let ts = if field == "totp_secret" || field == "both" {
                        match acc.encrypted_totp_secret.as_deref().filter(|s| !s.is_empty()) {
                            Some(enc) => match storage::dpapi_decrypt(enc) {
                                Ok(v) => Some(v),
                                Err(e) => {
                                    if dec_err.is_none() {
                                        dec_err = Some(e);
                                    }
                                    None
                                }
                            },
                            None => None,
                        }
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
                        dec_err,
                    )
                } else {
                    (None, None, None, None, None, None, None)
                }
            };

            if let Some(err_msg) = decrypt_err {
                ctrl.send_toast("error", &err_msg);
            }

            if mode == "copy_password" {
                if let Some(ref p) = pw {
                    copy_text_to_clipboard(p, true, &ctrl.rt);
                }
            } else if mode == "copy_totp_secret" {
                if let Some(ref t) = totp_sec {
                    copy_text_to_clipboard(t, true, &ctrl.rt);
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
            if let Some(ref mut p) = pw {
                zeroize_string(p);
            }
            if let Some(ref mut t) = totp_sec {
                zeroize_string(t);
            }
            let script =
                format!("window.__stormVaultRevealed && window.__stormVaultRevealed({data});");
            let _ = ctrl.proxy.send_event(UserEvent::EvalJs(script));
        }
        "save_account_vault" => {
            let id = msg.payload.get("id").and_then(|x| x.as_str()).unwrap_or("");
            if !id.is_empty() {
                let login = msg
                    .payload
                    .get("login")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().chars().take(160).collect::<String>())
                    .filter(|s| !s.is_empty());
                let recovery_email = msg
                    .payload
                    .get("recovery_email")
                    .and_then(|x| x.as_str())
                    .map(|s| s.trim().chars().take(160).collect::<String>())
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
                        ctrl.send_toast_i18n("error", "toast_invalid_expiry_date", json!({}));
                        return;
                    }
                }
                if let Some(ref rem) = pw_remind_raw {
                    if NaiveDate::parse_from_str(rem, "%Y-%m-%d").is_err() {
                        ctrl.send_toast_i18n("error", "toast_invalid_remind_date", json!({}));
                        return;
                    }
                }

                let mut normalized_totp = if !totp_raw.is_empty() {
                    match totp::extract_totp_secret(totp_raw) {
                        Ok(norm) => Some(norm),
                        Err(err) => {
                            ctrl.send_toast_i18n(
                                "error",
                                "toast_invalid_totp_key",
                                json!({ "err": err }),
                            );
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

                let enc_totp = if let Some(ref mut norm) = normalized_totp {
                    let res = storage::dpapi_encrypt(norm);
                    zeroize_string(norm);
                    match res {
                        Ok(enc) => Some(enc),
                        Err(e) => {
                            ctrl.send_toast("error", &e);
                            return;
                        }
                    }
                } else {
                    None
                };

                let snapshot = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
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
                        Some(st.accounts.clone())
                    } else {
                        None
                    }
                };

                if let Some(snapshot) = snapshot {
                    ctrl.persist_accounts_async(snapshot, false);
                    ctrl.send_toast_i18n("success", "toast_vault_saved", json!({}));
                    let _ = ctrl.proxy.send_event(UserEvent::EvalJs(
                        "window.__stormVaultSaved && window.__stormVaultSaved({ok:true});"
                            .to_string(),
                    ));
                    ctrl.push_state();
                }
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
            let mirror = msg
                .payload
                .get("mirror")
                .and_then(|x| x.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            ctrl.spawn_download_update(mirror);
        }
        "cancel_update" => {
            ctrl.cancel_download_update();
        }
        "skip_update_version" => {
            if let Some(ver) = msg.payload.get("version").and_then(|x| x.as_str()) {
                let snap = {
                    let mut st = ctrl.state.lock().unwrap_or_else(|e| e.into_inner());
                    st.settings.skipped_update_version = Some(ver.trim().to_string());
                    st.settings.clone()
                };
                ctrl.persist_settings_async(snap, false);
            }
        }
        "open_url" => {
            if let Some(u) = msg.payload.get("url").and_then(|x| x.as_str()) {
                let trimmed = u.trim();
                if let Ok(parsed) = url::Url::parse(trimmed) {
                    if parsed.scheme() == "https" && parsed.host_str().is_some() {
                        let url_owned = trimmed.to_string();
                        ctrl.rt.spawn_blocking(move || {
                            let _ = open::that(url_owned);
                        });
                    }
                }
            }
        }
        "open_data_dir" => {
            ctrl.rt.spawn_blocking(|| {
                let _ = open::that(storage::app_data_dir());
            });
        }
        "export_backup" => {
            let ctrl_bg = ctrl.clone();
            std::thread::spawn(move || {
                let date_str = chrono::Local::now().format("%Y%m%d").to_string();
                let default_name = format!("STORM_LIMITS_backup_{date_str}.json");
                let Some(path) = pick_backup_file(true, &default_name) else {
                    return;
                };
                let json_res = {
                    let st = ctrl_bg.state.lock().unwrap_or_else(|e| e.into_inner());
                    storage::export_safe_backup_json(&st.accounts, &st.settings)
                };
                match json_res.and_then(|json| storage::write_bytes_atomic(&path, json.as_bytes())) {
                    Ok(()) => {
                        ctrl_bg.send_toast_i18n("success", "toast_backup_exported", json!({}));
                    }
                    Err(err) => {
                        if let Some(key) = err.strip_prefix("ERR:") {
                            ctrl_bg.send_toast_i18n("error", key, json!({}));
                        } else {
                            ctrl_bg.send_toast("error", &err);
                        }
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
                ctrl_bg.import_backup_from_path(&path);
            });
        }
        "import_backup_json" => {
            // Law 71 HTML5 drag-and-drop File.text() import path (zero file.path!)
            if let Some(raw) = msg.payload.get("json").and_then(|x| x.as_str()) {
                ctrl.import_backup_raw(raw.to_string());
            }
        }
        _ => {}
    }
}

/// Copies text to Windows clipboard; when `sensitive == true`, marks clipboard as excluded from
/// Windows Clipboard History & Cloud Sync and schedules a guarded 30-second auto-clear (P2-401).
fn copy_text_to_clipboard(text: &str, sensitive: bool, rt: &Arc<tokio::runtime::Runtime>) {
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let bytes_len = wide.len() * std::mem::size_of::<u16>();

    let seq_after = unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes_len);
        if hmem.is_null() {
            CloseClipboard();
            return;
        }
        let locked = GlobalLock(hmem) as *mut u16;
        if locked.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return;
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
        GlobalUnlock(hmem);
        SetClipboardData(CF_UNICODETEXT, hmem);

        if sensitive {
            for fmt_name in [
                "CanIncludeInClipboardHistory",
                "ExcludeClipboardContentFromMonitorProcessing",
            ] {
                let fmt_w = to_wide(fmt_name);
                let fmt_id = RegisterClipboardFormatW(fmt_w.as_ptr());
                if fmt_id != 0 {
                    let hflag = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of::<u32>());
                    if !hflag.is_null() {
                        let ptr_flag = GlobalLock(hflag) as *mut u32;
                        if !ptr_flag.is_null() {
                            *ptr_flag = 0u32;
                            GlobalUnlock(hflag);
                            SetClipboardData(fmt_id, hflag);
                        } else {
                            GlobalFree(hflag);
                        }
                    }
                }
            }
        }
        CloseClipboard();
        GetClipboardSequenceNumber()
    };

    if sensitive && seq_after != 0 {
        rt.spawn(async move {
            tokio::time::sleep(Duration::from_secs(30)).await;
            unsafe {
                if GetClipboardSequenceNumber() == seq_after && OpenClipboard(ptr::null_mut()) != 0 {
                    EmptyClipboard();
                    CloseClipboard();
                }
            }
        });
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

    #[test]
    fn reset_ready_balloon_covers_all_16_languages_without_forbidden_dashes() {
        let langs = [
            "de", "en", "es", "fr", "it", "pt-BR", "vi", "be", "ru", "uk", "ur", "ar", "hi", "bn",
            "ja", "zh",
        ];
        for l in langs {
            let (title, body) = format_reset_ready_balloon("Main", WindowKind::FiveHour, l);
            assert_eq!(title, "STORM LIMITS");
            assert!(body.contains("100%"));
            assert!(!body.contains('\u{2014}'));
            assert!(!body.contains('\u{2013}'));
        }
    }

    #[test]
    fn snap_max_rect_and_signed_multimonitor_coords_work() {
        let rect = SnapMaxRect {
            visible: true,
            x: 1200,
            y: 6,
            w: 34,
            h: 28,
        };
        assert!(rect.contains_client_point(1200, 6));
        assert!(rect.contains_client_point(1233, 33));
        assert!(!rect.contains_client_point(1234, 6));
        assert!(!rect.contains_client_point(1200, 34));
        assert!(!rect.contains_client_point(1199, 10));

        let hidden = SnapMaxRect { visible: false, ..rect };
        assert!(!hidden.contains_client_point(1210, 15));

        // Verify signed 16-bit coordinate extraction for monitors left/above primary (negative coords)
        let neg_x: i16 = -540;
        let neg_y: i16 = -120;
        let packed = ((neg_x as u16 as u32) | ((neg_y as u16 as u32) << 16)) as isize;
        let pt = decode_lparam_screen_pt(packed);
        assert_eq!(pt.x, -540);
        assert_eq!(pt.y, -120);

        let pos_packed = ((1842u16 as u32) | ((18u16 as u32) << 16)) as isize;
        let pt2 = decode_lparam_screen_pt(pos_packed);
        assert_eq!(pt2.x, 1842);
        assert_eq!(pt2.y, 18);
    }

    #[test]
    fn snap_overlay_child_hwnd_returns_htmaxbutton_and_zero_ex_transparent() {
        ensure_snap_overlay_class();
        let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
        let static_w = to_wide("STATIC");
        unsafe {
            let hinst = GetModuleHandleW(ptr::null());
            // Hidden offscreen parent window (zero visible UI / zero focus steal, #3052)
            let parent = CreateWindowExW(
                0,
                static_w.as_ptr(),
                ptr::null(),
                0,
                -32000,
                -32000,
                300,
                100,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(!parent.is_null(), "offscreen test parent HWND must be created");

            let overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                220,
                6,
                34,
                28,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(!overlay.is_null(), "STORM_SNAP_MAX_OVERLAY child HWND must be created");

            // Must NOT set WS_EX_TRANSPARENT (0x20), otherwise Win32 skips same-thread sibling overlay -> WRY_WEBVIEW
            let ex = GetWindowLongPtrW(overlay, GWL_EXSTYLE) as u32;
            assert_eq!(ex & 0x20, 0, "overlay must not set WS_EX_TRANSPARENT");

            let ht = SendMessageW(overlay, WM_NCHITTEST, 0, 0);
            assert_eq!(ht, HTMAXBUTTON as LRESULT, "overlay WM_NCHITTEST must return HTMAXBUTTON (9)");

            let erase = SendMessageW(overlay, WM_ERASEBKGND, 0, 0);
            assert_eq!(erase, 1, "overlay WM_ERASEBKGND must return 1 to prevent opaque background paint");

            let ncpaint = SendMessageW(overlay, WM_NCPAINT, 0, 0);
            assert_eq!(ncpaint, 0, "overlay WM_NCPAINT must return 0");

            let ldown = SendMessageW(overlay, WM_NCLBUTTONDOWN, HTMAXBUTTON as WPARAM, 0);
            assert_eq!(ldown, 0, "overlay WM_NCLBUTTONDOWN(HTMAXBUTTON) must return 0");

            let lup = SendMessageW(overlay, WM_NCLBUTTONUP, HTMAXBUTTON as WPARAM, 0);
            assert_eq!(lup, 0, "overlay WM_NCLBUTTONUP(HTMAXBUTTON) must return 0");

            let _ = DestroyWindow(overlay);
            let _ = DestroyWindow(parent);
        }
    }

    #[test]
    fn visibility_sync_plan_handles_minimize_restore_steady_tray_and_compact() {
        assert!(compute_effective_window_visible(true, false));
        assert!(!compute_effective_window_visible(true, true));
        assert!(!compute_effective_window_visible(false, false));
        assert!(!compute_effective_window_visible(false, true));

        // Initial reveal (None -> true)
        assert_eq!(
            plan_visibility_sync(None, true, false),
            VisibilitySyncPlan {
                should_notify_js: true,
                visible: true,
                should_flush_state: false,
                should_refresh_totp: true,
            }
        );

        // Minimize (true -> false)
        assert_eq!(
            plan_visibility_sync(Some(true), false, false),
            VisibilitySyncPlan {
                should_notify_js: true,
                visible: false,
                should_flush_state: false,
                should_refresh_totp: false,
            }
        );

        // Taskbar / Alt+Tab / Compact / About restore (false -> true) with pending state
        assert_eq!(
            plan_visibility_sync(Some(false), true, true),
            VisibilitySyncPlan {
                should_notify_js: true,
                visible: true,
                should_flush_state: true,
                should_refresh_totp: true,
            }
        );

        // Steady visible (no redundant JS eval or TOTP push spam)
        assert_eq!(
            plan_visibility_sync(Some(true), true, false),
            VisibilitySyncPlan {
                should_notify_js: false,
                visible: true,
                should_flush_state: false,
                should_refresh_totp: false,
            }
        );

        // Hide to tray (true -> false)
        assert_eq!(
            plan_visibility_sync(Some(true), false, true),
            VisibilitySyncPlan {
                should_notify_js: true,
                visible: false,
                should_flush_state: false,
                should_refresh_totp: false,
            }
        );
    }

    #[test]
    fn totp_target_resolution_filters_empty_and_unknown_ids() {
        let make_acc = |id: &str| AccountRecord {
            id: id.into(),
            email: format!("{id}@test"),
            display_name: id.into(),
            alias: None,
            avatar_url: None,
            tier: "Free".into(),
            custom_tier: None,
            project_id: None,
            encrypted_refresh_token: None,
            is_manual: true,
            manual_5h_reset: None,
            manual_weekly_reset: None,
            manual_5h_remaining: None,
            manual_weekly_remaining: None,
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
        let accounts = vec![make_acc("acc-1"), make_acc("acc-2")];

        assert_eq!(
            resolve_totp_target_id(&accounts, Some("acc-2"), Some("acc-1")).as_deref(),
            Some("acc-2")
        );
        assert_eq!(
            resolve_totp_target_id(&accounts, Some("  "), Some("acc-2")).as_deref(),
            Some("acc-2")
        );
        assert_eq!(
            resolve_totp_target_id(&accounts, Some("deleted-id"), Some("acc-2")).as_deref(),
            Some("acc-2")
        );
        assert_eq!(
            resolve_totp_target_id(&accounts, None, Some("deleted-active")).as_deref(),
            Some("acc-1")
        );
        assert_eq!(resolve_totp_target_id(&[], Some("acc-1"), None), None);
    }

    #[test]
    fn fullscreen_toggle_snapshot_and_restore_preserves_prior_state() {
        let mut fs = FullscreenRestoreState::default();
        assert!(!fs.is_fullscreen);
        assert_eq!(fs.take_restore(), None);

        // Normal window -> fullscreen -> exact bounds restored
        fs.capture_enter(false, Some((120, 80, 1280, 820)));
        assert!(fs.is_fullscreen);
        assert_eq!(fs.take_restore(), Some((false, Some((120, 80, 1280, 820)))));
        assert!(!fs.is_fullscreen);

        // Maximized window -> fullscreen -> maximized restored
        fs.capture_enter(true, Some((0, 0, 1920, 1080)));
        assert!(fs.is_fullscreen);
        assert_eq!(fs.take_restore(), Some((true, None)));
        assert!(!fs.is_fullscreen);
    }
}
