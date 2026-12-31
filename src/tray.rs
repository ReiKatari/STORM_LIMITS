use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::{Arc, Mutex};

use tao::event_loop::EventLoopProxy;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW,
    InvalidateRect, LineTo, MonitorFromPoint, MoveToEx, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_LEFT,
    DT_SINGLELINE, DT_VCENTER, FF_SWISS, FW_BOLD, FW_NORMAL, HFONT, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, LoadCursorW, LoadImageW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TranslateMessage, CW_USEDEFAULT, GWLP_USERDATA, HICON, HWND_TOPMOST, IDC_ARROW, IMAGE_ICON,
    LR_DEFAULTSIZE, LR_SHARED, MSG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
    WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN,
    WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP,
    WNDCLASSW, WS_CLIPSIBLINGS, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::models::{theme_tray_colors, TrayThemeColors, UserEvent};

const WM_TRAY_ICON: u32 = WM_APP + 42;
const WM_UPDATE_TOOLTIP: u32 = WM_APP + 43;
const WM_EXIT_TRAY_THREAD: u32 = WM_APP + 44;
const WM_SHOW_BALLOON: u32 = WM_APP + 45;
const WM_MOUSELEAVE: u32 = 0x02A3;

const CMD_OPEN: usize = 1001;
const CMD_REFRESH: usize = 1002;
const CMD_COMPACT: usize = 1003;
const CMD_UPDATES: usize = 1004;
const CMD_ABOUT: usize = 1005;
const CMD_EXIT: usize = 1006;

const MENU_WIDTH: i32 = 240;
const ITEM_HEIGHT: i32 = 34;
const SEP_HEIGHT: i32 = 9;
const PAD_V: i32 = 5;

fn dpi_scale(val: i32, dpi: u32) -> i32 {
    let d = if dpi == 0 { 96 } else { dpi as i32 };
    (val * d + 48) / 96
}

#[derive(Clone)]
struct TraySharedState {
    colors: TrayThemeColors,
    language: String,
    compact_mode: bool,
    tooltip: String,
    balloon: Option<(String, String)>,
}

pub struct TrayHandle {
    hwnd: isize,
    shared: Arc<Mutex<TraySharedState>>,
    join: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl TrayHandle {
    pub fn update_theme(&self, theme: &str, accent: &str, language: &str, compact_mode: bool) {
        if let Ok(mut s) = self.shared.lock() {
            s.colors = theme_tray_colors(theme, accent);
            s.language = language.to_string();
            s.compact_mode = compact_mode;
        }
    }

    /// Deduplicates `Shell_NotifyIconW(NIM_MODIFY)` calls when tooltip text is unchanged (P1-202).
    pub fn update_tooltip(&self, tooltip: &str) {
        let changed = if let Ok(mut s) = self.shared.lock() {
            if s.tooltip == tooltip {
                false
            } else {
                s.tooltip = tooltip.to_string();
                true
            }
        } else {
            false
        };
        if changed && self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_UPDATE_TOOLTIP, 0, 0);
            }
        }
    }

    /// Shows a native Windows tray balloon notification (`NIF_INFO`, P1-503).
    pub fn show_balloon(&self, title: &str, body: &str) {
        if let Ok(mut s) = self.shared.lock() {
            s.balloon = Some((title.to_string(), body.to_string()));
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_SHOW_BALLOON, 0, 0);
            }
        }
    }

    pub fn shutdown(&self) {
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_EXIT_TRAY_THREAD, 0, 0);
            }
        }
        if let Ok(mut guard) = self.join.lock() {
            if let Some(handle) = guard.take() {
                // Bounded wait so NIM_DELETE completes without risking a shutdown hang
                let (tx, rx) = std::sync::mpsc::sync_channel::<()>(1);
                let _ = std::thread::Builder::new()
                    .name("storm-tray-join".to_string())
                    .spawn(move || {
                        let _ = handle.join();
                        let _ = tx.send(());
                    });
                let _ = rx.recv_timeout(std::time::Duration::from_millis(800));
            }
        }
    }
}

struct ThreadCtx {
    proxy: EventLoopProxy<UserEvent>,
    shared: Arc<Mutex<TraySharedState>>,
    nid: NOTIFYICONDATAW,
    menu_hwnd: HWND,
    hovered_idx: i32,
    tracking_mouse: bool,
    cached_dpi: u32,
    cached_font_bold: HFONT,
    cached_font_norm: HFONT,
}

impl ThreadCtx {
    unsafe fn ensure_fonts(&mut self, hwnd: HWND) -> (HFONT, HFONT) {
        let dpi = {
            let d = GetDpiForWindow(hwnd);
            if d == 0 { 96 } else { d }
        };
        if self.cached_dpi == dpi
            && !self.cached_font_bold.is_null()
            && !self.cached_font_norm.is_null()
        {
            return (self.cached_font_bold, self.cached_font_norm);
        }
        self.destroy_fonts();
        let font_height_9pt = -((9 * dpi as i32 + 36) / 72);
        let font_name = to_wide("Segoe UI");
        self.cached_font_bold = CreateFontW(
            font_height_9pt,
            0,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            font_name.as_ptr(),
        );
        self.cached_font_norm = CreateFontW(
            font_height_9pt,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            font_name.as_ptr(),
        );
        self.cached_dpi = dpi;
        (self.cached_font_bold, self.cached_font_norm)
    }

    unsafe fn destroy_fonts(&mut self) {
        if !self.cached_font_bold.is_null() {
            DeleteObject(self.cached_font_bold);
            self.cached_font_bold = ptr::null_mut();
        }
        if !self.cached_font_norm.is_null() {
            DeleteObject(self.cached_font_norm);
            self.cached_font_norm = ptr::null_mut();
        }
        self.cached_dpi = 0;
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn menu_labels(
    lang: &str,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    match lang {
        "de" => (
            "STORM LIMITS öffnen",
            "Limits aktualisieren",
            "Kompaktmodus",
            "Nach Updates suchen",
            "Über das Programm",
            "Beenden",
        ),
        "es" => (
            "Abrir STORM LIMITS",
            "Actualizar límites",
            "Modo compacto",
            "Buscar actualizaciones",
            "Acerca de",
            "Salir",
        ),
        "fr" => (
            "Ouvrir STORM LIMITS",
            "Actualiser les limites",
            "Mode compact",
            "Vérifier les mises à jour",
            "À propos",
            "Quitter",
        ),
        "it" => (
            "Apri STORM LIMITS",
            "Aggiorna limiti",
            "Modalità compatta",
            "Controlla aggiornamenti",
            "Informazioni",
            "Esci",
        ),
        "pt-BR" | "pt" => (
            "Abrir STORM LIMITS",
            "Atualizar limites",
            "Modo compacto",
            "Verificar atualizações",
            "Sobre",
            "Sair",
        ),
        "vi" => (
            "Mở STORM LIMITS",
            "Làm mới giới hạn",
            "Chế độ gọn",
            "Kiểm tra cập nhật",
            "Giới thiệu",
            "Thoát",
        ),
        "be" => (
            "Адкрыць STORM LIMITS",
            "Абнавіць ліміты",
            "Кампактны рэжым",
            "Праверыць абнаўленні",
            "Пра праграму",
            "Выхад",
        ),
        "ru" => (
            "Открыть STORM LIMITS",
            "Обновить лимиты",
            "Компактный режим",
            "Проверить обновления",
            "О программе",
            "Выход",
        ),
        "uk" => (
            "Відкрити STORM LIMITS",
            "Оновити ліміти",
            "Компактний режим",
            "Перевірити оновлення",
            "Про програму",
            "Вихід",
        ),
        "ur" => (
            "STORM LIMITS کھولیں",
            "حدود تازہ کریں",
            "کمپیکٹ موڈ",
            "اپ ڈیٹس چیک کریں",
            "پروگرام کے بارے میں",
            "باہر نکلیں",
        ),
        "ar" => (
            "فتح STORM LIMITS",
            "تحديث الحدود",
            "الوضع المضغوط",
            "التحقق من التحديثات",
            "حول البرنامج",
            "خروج",
        ),
        "hi" => (
            "STORM LIMITS खोलें",
            "सीमाएं रीफ्रेश करें",
            "कॉम्पैक्ट मोड",
            "अपडेट जांचें",
            "प्रोग्राम के बारे में",
            "बाहर निकलें",
        ),
        "bn" => (
            "STORM LIMITS খুলুন",
            "সীমা রিফ্রেশ করুন",
            "কম্প্যাক্ট মোড",
            "আপডেট পরীক্ষা করুন",
            "অ্যাপ সম্পর্কে",
            "প্রস্থান",
        ),
        "ja" => (
            "STORM LIMITS を開く",
            "上限を更新",
            "コンパクト表示",
            "更新を確認",
            "アプリについて",
            "終了",
        ),
        "zh" => (
            "打开 STORM LIMITS",
            "刷新额度",
            "紧凑模式",
            "检查更新",
            "关于程序",
            "退出",
        ),
        _ => (
            "Open STORM LIMITS",
            "Refresh Limits",
            "Compact Mode",
            "Check for Updates",
            "About",
            "Exit",
        ),
    }
}

#[derive(Clone, Copy)]
struct MenuRow {
    top: i32,
    bottom: i32,
    cmd: Option<usize>,
}

fn menu_metrics_for_dpi(dpi: u32) -> (i32, i32, i32, i32, i32) {
    let w = dpi_scale(MENU_WIDTH, dpi);
    let item_h = dpi_scale(ITEM_HEIGHT, dpi);
    let sep_h = dpi_scale(SEP_HEIGHT, dpi);
    let pad_v = dpi_scale(PAD_V, dpi);
    let total_h = pad_v * 2 + item_h * 6 + sep_h;
    (w, item_h, sep_h, pad_v, total_h)
}

fn menu_rows_for_dpi(dpi: u32) -> [MenuRow; 7] {
    let (_, item_h, sep_h, pad_v, _) = menu_metrics_for_dpi(dpi);
    let y0 = pad_v;
    let y1 = y0 + item_h;
    let y2 = y1 + item_h;
    let y3 = y2 + item_h;
    let y4 = y3 + item_h;
    let y5 = y4 + item_h;
    let y6 = y5 + sep_h;
    let y7 = y6 + item_h;
    [
        MenuRow {
            top: y0,
            bottom: y1,
            cmd: Some(CMD_OPEN),
        },
        MenuRow {
            top: y1,
            bottom: y2,
            cmd: Some(CMD_REFRESH),
        },
        MenuRow {
            top: y2,
            bottom: y3,
            cmd: Some(CMD_COMPACT),
        },
        MenuRow {
            top: y3,
            bottom: y4,
            cmd: Some(CMD_UPDATES),
        },
        MenuRow {
            top: y4,
            bottom: y5,
            cmd: Some(CMD_ABOUT),
        },
        MenuRow {
            top: y5,
            bottom: y6,
            cmd: None,
        },
        MenuRow {
            top: y6,
            bottom: y7,
            cmd: Some(CMD_EXIT),
        },
    ]
}

fn hit_test_row_for_dpi(y: i32, dpi: u32) -> i32 {
    for (i, row) in menu_rows_for_dpi(dpi).iter().enumerate() {
        if row.cmd.is_some() && y >= row.top && y < row.bottom {
            return i as i32;
        }
    }
    -1
}

pub fn spawn_tray(
    proxy: EventLoopProxy<UserEvent>,
    theme: &str,
    accent: &str,
    language: &str,
) -> TrayHandle {
    let shared = Arc::new(Mutex::new(TraySharedState {
        colors: theme_tray_colors(theme, accent),
        language: language.to_string(),
        compact_mode: false,
        tooltip: "STORM LIMITS".to_string(),
        balloon: None,
    }));
    let shared_clone = Arc::clone(&shared);
    let (tx, rx) = std::sync::mpsc::sync_channel::<isize>(1);

    let spawned = std::thread::Builder::new()
        .name("storm-tray".to_string())
        .spawn(move || unsafe {
            let hinstance = GetModuleHandleW(ptr::null());
            let class_name = to_wide("STORM_LIMITS_TRAY_WND");
            let menu_class_name = to_wide("STORM_LIMITS_TRAY_MENU_WND");

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(tray_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: ptr::null_mut(),
                hCursor: ptr::null_mut(),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let menu_wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(menu_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: ptr::null_mut(),
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: menu_class_name.as_ptr(),
            };
            RegisterClassW(&menu_wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                to_wide("STORM LIMITS").as_ptr(),
                0,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );

            let (init_w, _, _, _, init_h) = menu_metrics_for_dpi(96);
            let menu_hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                menu_class_name.as_ptr(),
                to_wide("STORM LIMITS").as_ptr(),
                WS_POPUP | WS_CLIPSIBLINGS,
                0,
                0,
                init_w,
                init_h,
                hwnd,
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );

            let hicon = LoadImageW(
                hinstance,
                1usize as *const u16,
                IMAGE_ICON,
                0,
                0,
                LR_DEFAULTSIZE | LR_SHARED,
            ) as HICON;

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_ICON;
            nid.hIcon = hicon;
            write_tip(&mut nid, "STORM LIMITS");

            let ctx = Box::new(ThreadCtx {
                proxy,
                shared: shared_clone,
                nid,
                menu_hwnd,
                hovered_idx: -1,
                tracking_mouse: false,
                cached_dpi: 0,
                cached_font_bold: ptr::null_mut(),
                cached_font_norm: ptr::null_mut(),
            });
            let ctx_ptr = Box::into_raw(ctx);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);
            SetWindowLongPtrW(menu_hwnd, GWLP_USERDATA, ctx_ptr as isize);

            Shell_NotifyIconW(NIM_ADD, &(*ctx_ptr).nid);
            let _ = tx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let mut boxed = Box::from_raw(ctx_ptr);
            boxed.destroy_fonts();
        });

    let join_handle = match spawned {
        Ok(h) => Some(h),
        Err(_) => {
            return TrayHandle {
                hwnd: 0,
                shared,
                join: Mutex::new(None),
            };
        }
    };

    let hwnd = rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or(0);
    TrayHandle {
        hwnd,
        shared,
        join: Mutex::new(join_handle),
    }
}

fn write_tip(nid: &mut NOTIFYICONDATAW, text: &str) {
    nid.szTip.fill(0);
    let wide: Vec<u16> = text.encode_utf16().take(127).collect();
    for (i, ch) in wide.iter().enumerate() {
        nid.szTip[i] = *ch;
    }
}

unsafe fn show_custom_popup_menu(ctx: &mut ThreadCtx) {
    let mut pt: POINT = std::mem::zeroed();
    GetCursorPos(&mut pt);

    let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    let (work_left, work_top, work_right, work_bottom) = if GetMonitorInfoW(hmon, &mut mi) != 0 {
        (
            mi.rcWork.left,
            mi.rcWork.top,
            mi.rcWork.right,
            mi.rcWork.bottom,
        )
    } else {
        (0, 0, 1920, 1080)
    };

    let dpi = {
        let d = GetDpiForWindow(ctx.menu_hwnd);
        if d == 0 { 96 } else { d }
    };
    let (menu_w, _, _, _, menu_h) = menu_metrics_for_dpi(dpi);

    let mut x = pt.x;
    let mut y = pt.y - menu_h;
    if x + menu_w > work_right {
        x = (work_right - menu_w).max(work_left);
    }
    if x < work_left {
        x = work_left;
    }
    if y < work_top {
        y = pt.y;
    }
    if y + menu_h > work_bottom {
        y = (work_bottom - menu_h).max(work_top);
    }

    let colors = ctx
        .shared
        .lock()
        .map(|s| s.colors)
        .unwrap_or_else(|_| theme_tray_colors("day", "#8B5CF6"));

    // Eliminate any Windows 11 white non-client DWM frame
    let corner_pref: u32 = 1;
    let _ = DwmSetWindowAttribute(
        ctx.menu_hwnd,
        33,
        &corner_pref as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );
    let border_col = colors.border;
    let _ = DwmSetWindowAttribute(
        ctx.menu_hwnd,
        34,
        &border_col as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    ctx.hovered_idx = -1;
    ctx.tracking_mouse = false;

    SetWindowPos(
        ctx.menu_hwnd,
        HWND_TOPMOST,
        x,
        y,
        menu_w,
        menu_h,
        SWP_SHOWWINDOW | SWP_NOACTIVATE,
    );
    ShowWindow(ctx.menu_hwnd, SW_SHOW);
    SetForegroundWindow(ctx.menu_hwnd);
    InvalidateRect(ctx.menu_hwnd, ptr::null(), 0);
}

unsafe fn dispatch_menu_cmd(ctx: &ThreadCtx, cmd: usize) {
    match cmd {
        CMD_OPEN => {
            let _ = ctx.proxy.send_event(UserEvent::ShowWindow);
        }
        CMD_REFRESH => {
            let _ = ctx.proxy.send_event(UserEvent::RefreshAll);
        }
        CMD_COMPACT => {
            let _ = ctx.proxy.send_event(UserEvent::ToggleCompact);
        }
        CMD_UPDATES => {
            let _ = ctx.proxy.send_event(UserEvent::CheckUpdates);
        }
        CMD_ABOUT => {
            let _ = ctx.proxy.send_event(UserEvent::OpenAbout);
        }
        CMD_EXIT => {
            let _ = ctx.proxy.send_event(UserEvent::ExitApp);
        }
        _ => {}
    }
}

unsafe extern "system" fn menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ThreadCtx;

    match msg {
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) as u32 == WA_INACTIVE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KILLFOCUS => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_KEYDOWN => {
            if wparam as u16 == VK_ESCAPE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_MOUSEMOVE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                if !ctx.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    ctx.tracking_mouse = true;
                }
                let y = ((lparam as usize) >> 16) as i16 as i32;
                let dpi = {
                    let d = GetDpiForWindow(hwnd);
                    if d == 0 { 96 } else { d }
                };
                let idx = hit_test_row_for_dpi(y, dpi);
                if idx != ctx.hovered_idx {
                    ctx.hovered_idx = idx;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                ctx.tracking_mouse = false;
                if ctx.hovered_idx != -1 {
                    ctx.hovered_idx = -1;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            ShowWindow(hwnd, SW_HIDE);
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                let y = ((lparam as usize) >> 16) as i16 as i32;
                let dpi = {
                    let d = GetDpiForWindow(hwnd);
                    if d == 0 { 96 } else { d }
                };
                let idx = hit_test_row_for_dpi(y, dpi);
                if idx >= 0 {
                    if let Some(cmd) = menu_rows_for_dpi(dpi)[idx as usize].cmd {
                        dispatch_menu_cmd(ctx, cmd);
                    }
                }
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ctx_ptr.is_null() && !hdc.is_null() {
                let ctx = &mut *ctx_ptr;
                let dpi = {
                    let d = GetDpiForWindow(hwnd);
                    if d == 0 { 96 } else { d }
                };
                let (colors, lang, compact_active) = ctx
                    .shared
                    .lock()
                    .map(|s| (s.colors, s.language.clone(), s.compact_mode))
                    .unwrap_or_else(|_| (theme_tray_colors("day", "#8B5CF6"), "en".to_string(), false));
                let (lbl_open, lbl_refresh, lbl_compact, lbl_updates, lbl_about, lbl_exit) =
                    menu_labels(&lang);

                let mut client_rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut client_rc);
                let w = client_rc.right - client_rc.left;
                let h = client_rc.bottom - client_rc.top;

                let mem_dc = CreateCompatibleDC(hdc);
                let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
                let old_bmp = SelectObject(mem_dc, mem_bmp);

                let bg_brush = CreateSolidBrush(colors.bg);
                FillRect(mem_dc, &client_rc, bg_brush);
                DeleteObject(bg_brush);

                // Crisp 1px outer accent border (zero white lines)
                let border_pen = CreatePen(PS_SOLID as i32, 1, colors.border);
                let old_pen = SelectObject(mem_dc, border_pen);
                MoveToEx(mem_dc, 0, 0, ptr::null_mut());
                LineTo(mem_dc, w - 1, 0);
                LineTo(mem_dc, w - 1, h - 1);
                LineTo(mem_dc, 0, h - 1);
                LineTo(mem_dc, 0, 0);
                SelectObject(mem_dc, old_pen);
                DeleteObject(border_pen);

                let (font_bold, font_norm) = ctx.ensure_fonts(hwnd);

                SetBkMode(mem_dc, TRANSPARENT as i32);
                SetTextColor(mem_dc, colors.text);

                let pad_x = dpi_scale(16, dpi);
                let inset_x = dpi_scale(4, dpi);
                let bar_w = dpi_scale(3, dpi).max(2);
                let rows = menu_rows_for_dpi(dpi);
                for (i, row) in rows.iter().enumerate() {
                    if let Some(cmd) = row.cmd {
                        let selected = ctx.hovered_idx == i as i32;
                        let is_checked_compact = cmd == CMD_COMPACT && compact_active;
                        if selected {
                            let hover_rc = RECT {
                                left: inset_x,
                                top: row.top + 1,
                                right: w - inset_x,
                                bottom: row.bottom - 1,
                            };
                            let hbrush = CreateSolidBrush(colors.hover);
                            FillRect(mem_dc, &hover_rc, hbrush);
                            DeleteObject(hbrush);
                        }
                        if selected || is_checked_compact {
                            let bar_rc = RECT {
                                left: inset_x,
                                top: row.top + dpi_scale(6, dpi),
                                right: inset_x + bar_w,
                                bottom: row.bottom - dpi_scale(6, dpi),
                            };
                            let bbrush = CreateSolidBrush(colors.border);
                            FillRect(mem_dc, &bar_rc, bbrush);
                            DeleteObject(bbrush);
                        }

                        let compact_text = if is_checked_compact {
                            format!("[*] {lbl_compact}")
                        } else {
                            lbl_compact.to_string()
                        };
                        let text: &str = match cmd {
                            CMD_OPEN => lbl_open,
                            CMD_REFRESH => lbl_refresh,
                            CMD_COMPACT => &compact_text,
                            CMD_UPDATES => lbl_updates,
                            CMD_ABOUT => lbl_about,
                            CMD_EXIT => lbl_exit,
                            _ => "",
                        };

                        let old_font = SelectObject(
                            mem_dc,
                            if cmd == CMD_OPEN || is_checked_compact {
                                font_bold
                            } else {
                                font_norm
                            },
                        );
                        let mut text_rc = RECT {
                            left: pad_x,
                            top: row.top,
                            right: w - dpi_scale(12, dpi),
                            bottom: row.bottom,
                        };
                        let mut wide_text = to_wide(text);
                        let char_len = (wide_text.len().saturating_sub(1)) as i32;
                        DrawTextW(
                            mem_dc,
                            wide_text.as_mut_ptr(),
                            char_len,
                            &mut text_rc,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                        );
                        SelectObject(mem_dc, old_font);
                    } else {
                        let sep_pen = CreatePen(PS_SOLID as i32, 1, colors.muted);
                        let old_sp = SelectObject(mem_dc, sep_pen);
                        let mid_y = (row.top + row.bottom) / 2;
                        MoveToEx(mem_dc, 12, mid_y, ptr::null_mut());
                        LineTo(mem_dc, w - 12, mid_y);
                        SelectObject(mem_dc, old_sp);
                        DeleteObject(sep_pen);
                    }
                }

                BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
                SelectObject(mem_dc, old_bmp);
                DeleteObject(mem_bmp);
                DeleteDC(mem_dc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ThreadCtx;

    match msg {
        WM_TRAY_ICON => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let event = lparam as u32;
                if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    ShowWindow(ctx.menu_hwnd, SW_HIDE);
                    let _ = ctx.proxy.send_event(UserEvent::ShowWindow);
                } else if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                    show_custom_popup_menu(ctx);
                }
            }
            0
        }
        WM_UPDATE_TOOLTIP => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let tip = ctx
                    .shared
                    .lock()
                    .map(|s| s.tooltip.clone())
                    .unwrap_or_else(|_| "STORM LIMITS".to_string());
                ctx.nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                write_tip(&mut ctx.nid, &tip);
                Shell_NotifyIconW(NIM_MODIFY, &ctx.nid);
            }
            0
        }
        WM_SHOW_BALLOON => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let pending = ctx.shared.lock().ok().and_then(|mut s| s.balloon.take());
                if let Some((title, body)) = pending {
                    ctx.nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_INFO;
                    ctx.nid.dwInfoFlags = NIIF_INFO;
                    ctx.nid.szInfoTitle.fill(0);
                    for (i, ch) in title.encode_utf16().take(63).enumerate() {
                        ctx.nid.szInfoTitle[i] = ch;
                    }
                    ctx.nid.szInfo.fill(0);
                    for (i, ch) in body.encode_utf16().take(255).enumerate() {
                        ctx.nid.szInfo[i] = ch;
                    }
                    Shell_NotifyIconW(NIM_MODIFY, &ctx.nid);
                    ctx.nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                }
            }
            0
        }
        WM_EXIT_TRAY_THREAD => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                Shell_NotifyIconW(NIM_DELETE, &ctx.nid);
                DestroyWindow(ctx.menu_hwnd);
            }
            DestroyWindow(hwnd);
            PostQuitMessage(0);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
