use cadria_item_shop::RuntimeState;
use cadria_item_shop::bot_action::BotAction;
use cadria_item_shop::log_service;
use cadria_item_shop::main_bot::MainBot;
use cadria_item_shop::recognition::{
    IconKind, IconMatch, classify_resource_at, completion_belongs_to_work_bar, find_back_icons,
    find_close_icons, find_collect_resource_icons, find_completed_work_bar_icons,
    find_completed_work_bar_icons_at_width, find_deception_watch_icons, find_empty_work_bar_icons,
    find_faction_icons, find_general_manufacture_icons, find_go_town_icons, find_leave_icons,
    find_manufacture_diamond_icons, find_manufacture_execute_icons, find_manufacture_icons,
    find_reconnect_icons, find_resource_icons, find_shop_orders_icons, find_sixfold_power_icons,
    find_submit_icons, find_war_region_icons, verify_work_bar_at,
};
use cadria_item_shop::state::{Scenario, StateMachine};
use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;
type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;
type EnumWindowsProc = unsafe extern "system" fn(Handle, isize) -> i32;

#[repr(C)]
struct LastInputInfo {
    size: u32,
    time: u32,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct PaintStruct {
    dc: Handle,
    erase: i32,
    rect: Rect,
    restore: i32,
    incremental: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct Size {
    width: i32,
    height: i32,
}

#[repr(C)]
struct Message {
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct WindowClass {
    style: u32,
    proc: Option<WindowProc>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[repr(C)]
struct KeyboardEvent {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    extra_info: usize,
}

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    colors_used: u32,
    colors_important: u32,
}

#[allow(non_snake_case)]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetDC(window: Handle) -> Handle;
    fn ReleaseDC(window: Handle, dc: Handle) -> i32;
    fn BeginPaint(window: Handle, paint: *mut PaintStruct) -> Handle;
    fn EndPaint(window: Handle, paint: *const PaintStruct) -> i32;
    fn InvalidateRect(window: Handle, rect: *const Rect, erase: i32) -> i32;
    fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    fn SetProcessDpiAwarenessContext(context: Handle) -> i32;
    fn RegisterClassW(class: *const WindowClass) -> u16;
    fn UnregisterClassW(name: *const u16, instance: Handle) -> i32;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: Handle,
    ) -> Handle;
    fn DestroyWindow(window: Handle) -> i32;
    fn DefWindowProcW(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
    fn SetLayeredWindowAttributes(window: Handle, color: u32, alpha: u8, flags: u32) -> i32;
    fn SetWindowPos(
        window: Handle,
        insert_after: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn SetWindowRgn(window: Handle, region: Handle, redraw: i32) -> i32;
    fn ShowWindow(window: Handle, command: i32) -> i32;
    fn GetForegroundWindow() -> Handle;
    fn EnumWindows(callback: Option<EnumWindowsProc>, parameter: isize) -> i32;
    fn SetForegroundWindow(window: Handle) -> i32;
    fn IsWindowVisible(window: Handle) -> i32;
    fn IsIconic(window: Handle) -> i32;
    fn GetWindowTextLengthW(window: Handle) -> i32;
    fn GetWindowTextW(window: Handle, text: *mut u16, max_count: i32) -> i32;
    fn GetWindowRect(window: Handle, rect: *mut Rect) -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn mouse_event(flags: u32, dx: u32, dy: u32, data: u32, extra: usize);
    fn keybd_event(key: u8, scan: u8, flags: u32, extra: usize);
    fn SetWindowsHookExW(kind: i32, proc: Option<HookProc>, module: Handle, thread: u32) -> Handle;
    fn UnhookWindowsHookEx(hook: Handle) -> i32;
    fn CallNextHookEx(hook: Handle, code: i32, wparam: usize, lparam: isize) -> isize;
    fn PeekMessageW(message: *mut Message, window: Handle, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
}

#[allow(non_snake_case)]
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn CreateDIBSection(
        dc: Handle,
        info: *const BitmapInfoHeader,
        usage: u32,
        bits: *mut Handle,
        section: Handle,
        offset: u32,
    ) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn BitBlt(
        dest: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        source: Handle,
        source_x: i32,
        source_y: i32,
        operation: u32,
    ) -> i32;
    fn GdiFlush() -> i32;
    fn CreateSolidBrush(color: u32) -> Handle;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        output_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> Handle;
    fn GetStockObject(index: i32) -> Handle;
    fn GetTextExtentPoint32W(dc: Handle, text: *const u16, count: i32, size: *mut Size) -> i32;
    fn SetTextColor(dc: Handle, color: u32) -> u32;
    fn SetBkMode(dc: Handle, mode: i32) -> i32;
    fn TextOutW(dc: Handle, x: i32, y: i32, text: *const u16, count: i32) -> i32;
    fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> Handle;
    fn CombineRgn(dest: Handle, first: Handle, second: Handle, mode: i32) -> i32;
    fn DeleteObject(object: Handle) -> i32;
}

#[allow(non_snake_case)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetTickCount() -> u32;
    fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
}

#[allow(non_snake_case)]
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(window: Handle, attribute: u32, value: Handle, size: u32) -> i32;
}

const VK_CAPITAL: i32 = 0x14;
const VK_F12: u32 = 0x7b;
const WH_KEYBOARD_LL: i32 = 13;
const WM_KEYDOWN: usize = 0x0100;
const WM_KEYUP: usize = 0x0101;
const WM_SYSKEYDOWN: usize = 0x0104;
const WM_SYSKEYUP: usize = 0x0105;
const WM_QUIT: u32 = 0x0012;
const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_POPUP: u32 = 0x8000_0000;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_RESTORE: i32 = 9;
const SWP_NOACTIVATE: u32 = 0x0010;
const BORDER: i32 = 3;
const LABEL_PADDING: i32 = 4;
const SCENARIO_LABEL_LEFT: i32 = 210;
const OVERLAY_COLOR: u32 = 0x00ff_dc00;
const WM_PAINT: u32 = 0x000f;
const DEFAULT_GUI_FONT: i32 = 17;
const GENERAL_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const COMPLETED_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const FULL_WORK_BAR_SCAN_INTERVAL: Duration = Duration::from_millis(500);
const COLLECT_ACTION_SCAN_INTERVAL: Duration = Duration::from_millis(200);
const RESOURCE_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const BACK_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const FACTION_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const MANUFACTURE_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const SHOP_ORDERS_SCAN_INTERVAL: Duration = Duration::from_millis(100);
const SUBMIT_SCAN_INTERVAL: Duration = Duration::from_millis(200);
const TRACK_RETENTION: Duration = Duration::from_secs(2);

static STOP: AtomicBool = AtomicBool::new(false);
static CAPS_ON: AtomicBool = AtomicBool::new(false);
static CAPS_DOWN: AtomicBool = AtomicBool::new(false);

thread_local! {
    static LABEL_RECTS: RefCell<Vec<(Rect, &'static str)>> = const { RefCell::new(Vec::new()) };
}

struct LabelFont(Handle);

impl LabelFont {
    fn new() -> Self {
        let face: Vec<u16> = "Microsoft JhengHei\0".encode_utf16().collect();
        Self(unsafe { CreateFontW(-16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, face.as_ptr()) })
    }

    fn handle(&self) -> Handle {
        if self.0.is_null() {
            unsafe { GetStockObject(DEFAULT_GUI_FONT) }
        } else {
            self.0
        }
    }
}

impl Drop for LabelFont {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { DeleteObject(self.0) };
        }
    }
}

unsafe extern "system" fn keyboard_hook(code: i32, message: usize, data: isize) -> isize {
    if code >= 0 && data != 0 {
        let event = unsafe { &*(data as *const KeyboardEvent) };
        if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
            if event.vk_code == VK_F12 {
                STOP.store(true, Ordering::Relaxed);
            } else if event.vk_code == VK_CAPITAL as u32 && !CAPS_DOWN.swap(true, Ordering::Relaxed)
            {
                CAPS_ON.fetch_xor(true, Ordering::Relaxed);
            }
        } else if (message == WM_KEYUP || message == WM_SYSKEYUP)
            && event.vk_code == VK_CAPITAL as u32
        {
            CAPS_DOWN.store(false, Ordering::Relaxed);
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, message, data) }
}

unsafe extern "system" fn window_proc(
    window: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if message == WM_PAINT {
        unsafe {
            let mut paint: PaintStruct = zeroed();
            let dc = BeginPaint(window, &mut paint);
            if !dc.is_null() {
                let font = LabelFont::new();
                let previous_font = SelectObject(dc, font.handle());
                SetTextColor(dc, 0);
                SetBkMode(dc, 1);
                let brush = CreateSolidBrush(OVERLAY_COLOR);
                LABEL_RECTS.with(|rects| {
                    for (rect, label) in rects.borrow().iter() {
                        let text: Vec<u16> = label.encode_utf16().collect();
                        if !brush.is_null() {
                            FillRect(dc, rect, brush);
                        }
                        TextOutW(
                            dc,
                            rect.left + LABEL_PADDING,
                            rect.top + LABEL_PADDING,
                            text.as_ptr(),
                            text.len() as i32,
                        );
                    }
                });
                if !brush.is_null() {
                    DeleteObject(brush);
                }
                if !previous_font.is_null() {
                    SelectObject(dc, previous_font);
                }
            }
            EndPaint(window, &paint);
        }
        return 0;
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

struct KeyboardHook(Handle);

impl Drop for KeyboardHook {
    fn drop(&mut self) {
        unsafe { UnhookWindowsHookEx(self.0) };
    }
}

struct Overlay {
    window: Handle,
    instance: Handle,
    class_name: Vec<u16>,
    bounds: Option<Rect>,
    marks: Vec<IconMatch>,
    status_label: &'static str,
}

fn measure_label(window: Handle, label: &str) -> Size {
    unsafe {
        let dc = GetDC(window);
        let mut size = Size {
            width: 100,
            height: 16,
        };
        if !dc.is_null() {
            let font = LabelFont::new();
            let previous = SelectObject(dc, font.handle());
            let text: Vec<u16> = label.encode_utf16().collect();
            GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size);
            if !previous.is_null() {
                SelectObject(dc, previous);
            }
            ReleaseDC(window, dc);
        }
        Size {
            width: size.width + LABEL_PADDING * 2,
            height: size.height + LABEL_PADDING * 2,
        }
    }
}

fn execute_bot_action(
    source: &str,
    target: Option<&str>,
    action: BotAction,
    bounds: Rect,
) -> io::Result<()> {
    log_service::record_bot_action(source, target, action);
    match action {
        BotAction::MouseClick { x, y } => unsafe {
            let screen_x = bounds.left.saturating_add(x as i32);
            let screen_y = bounds.top.saturating_add(y as i32);
            if SetCursorPos(screen_x, screen_y) == 0 {
                return Err(io::Error::last_os_error());
            }
            mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
            mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
        },
        BotAction::MouseMove {
            x,
            y,
            delta_y,
            duration,
        } => {
            let start_x = bounds.left.saturating_add(x as i32);
            let start_y = bounds.top.saturating_add(y as i32);
            let destination_y = start_y.saturating_add(delta_y as i32);
            const STEPS: u32 = 60;
            let delay = duration / STEPS;
            for step in 0..=STEPS {
                let progress = step as i64;
                let x = i64::from(start_x);
                let y = i64::from(start_y)
                    + (i64::from(destination_y - start_y) * progress / i64::from(STEPS));
                if unsafe { SetCursorPos(x as i32, y as i32) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                if step < STEPS {
                    thread::sleep(delay);
                }
            }
        }
        BotAction::KeyPress { virtual_key } => unsafe {
            keybd_event(virtual_key as u8, 0, 0, 0);
            keybd_event(virtual_key as u8, 0, KEYEVENTF_KEYUP, 0);
        },
    }
    Ok(())
}

fn label_rect(mark: IconMatch, width: i32, height: i32, size: &Size) -> Rect {
    let left = (BORDER + mark.x as i32).clamp(BORDER, (width - BORDER - size.width).max(BORDER));
    let top = BORDER + mark.y as i32;
    let bottom = top + mark.height as i32;
    let y = if top - size.height >= BORDER {
        top - size.height
    } else if bottom + size.height <= height - BORDER {
        bottom
    } else {
        top.clamp(BORDER, (height - BORDER - size.height).max(BORDER))
    };
    Rect {
        left,
        top: y,
        right: left + size.width,
        bottom: y + size.height,
    }
}

fn scenario_label(scenario: Option<Scenario>) -> &'static str {
    match scenario {
        Some(Scenario::Shop) => "店舖",
        Some(Scenario::Faction) => "勢力",
        Some(Scenario::ShopOrders) => "商舖訂單",
        Some(Scenario::Manufacture) => "製造",
        Some(Scenario::GeneralManufacture) => "一般製造",
        Some(Scenario::FactionWar) => "勢力戰爭",
        None => "無",
    }
}

fn scenario_label_rect(width: i32, size: &Size) -> Rect {
    let left = SCENARIO_LABEL_LEFT.min((width - BORDER - size.width).max(BORDER));
    Rect {
        left,
        top: BORDER,
        right: left + size.width,
        bottom: BORDER + size.height,
    }
}

impl Overlay {
    fn new() -> io::Result<Self> {
        let class_name: Vec<u16> = "CadriaItemShopOverlay\0".encode_utf16().collect();
        unsafe {
            let instance = GetModuleHandleW(null());
            if instance.is_null() {
                return Err(io::Error::last_os_error());
            }
            let brush = CreateSolidBrush(OVERLAY_COLOR);
            if brush.is_null() {
                return Err(io::Error::last_os_error());
            }
            let class = WindowClass {
                style: 0,
                proc: Some(window_proc),
                class_extra: 0,
                window_extra: 0,
                instance,
                icon: null_mut(),
                cursor: null_mut(),
                background: brush,
                menu_name: null(),
                class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&class) == 0 {
                let error = io::Error::last_os_error();
                DeleteObject(brush);
                return Err(error);
            }
            let window = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOOLWINDOW
                    | WS_EX_LAYERED
                    | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            );
            if window.is_null() {
                let error = io::Error::last_os_error();
                UnregisterClassW(class_name.as_ptr(), instance);
                return Err(error);
            }
            let overlay = Self {
                window,
                instance,
                class_name,
                bounds: None,
                marks: Vec::new(),
                status_label: "",
            };
            if SetLayeredWindowAttributes(window, 0, 255, 2) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(overlay)
        }
    }

    fn show(
        &mut self,
        bounds: Rect,
        marks: &[IconMatch],
        status_label: &'static str,
    ) -> io::Result<()> {
        if self.bounds == Some(bounds) && self.marks == marks && self.status_label == status_label {
            return Ok(());
        }
        let width = bounds.right - bounds.left + BORDER * 2;
        let height = bounds.bottom - bounds.top + BORDER * 2;
        if width <= BORDER * 2 || height <= BORDER * 2 {
            self.hide();
            return Ok(());
        }
        unsafe {
            ShowWindow(self.window, SW_HIDE);
            if SetWindowPos(
                self.window,
                -1isize as Handle,
                bounds.left - BORDER,
                bounds.top - BORDER,
                width,
                height,
                SWP_NOACTIVATE,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let outer = CreateRectRgn(0, 0, width, height);
            let inner = CreateRectRgn(BORDER, BORDER, width - BORDER, height - BORDER);
            if outer.is_null() || inner.is_null() {
                let error = io::Error::last_os_error();
                if !outer.is_null() {
                    DeleteObject(outer);
                }
                if !inner.is_null() {
                    DeleteObject(inner);
                }
                return Err(error);
            }
            let combined = CombineRgn(outer, outer, inner, 4);
            DeleteObject(inner);
            if combined == 0 {
                DeleteObject(outer);
                return Err(io::Error::last_os_error());
            }
            let mut labels: Vec<(Rect, &'static str)> = marks
                .iter()
                .map(|&mark| {
                    let label = mark.kind.label();
                    let size = measure_label(self.window, label);
                    (label_rect(mark, width, height, &size), label)
                })
                .collect();
            let status_size = measure_label(self.window, status_label);
            labels.push((scenario_label_rect(width, &status_size), status_label));
            for mark in marks {
                let left = BORDER + mark.x as i32;
                let top = BORDER + mark.y as i32;
                let right = left + mark.width as i32;
                let bottom = top + mark.height as i32;
                let edge =
                    CreateRectRgn(left - BORDER, top - BORDER, right + BORDER, bottom + BORDER);
                let center = CreateRectRgn(left, top, right, bottom);
                if edge.is_null() || center.is_null() {
                    let error = io::Error::last_os_error();
                    if !edge.is_null() {
                        DeleteObject(edge);
                    }
                    if !center.is_null() {
                        DeleteObject(center);
                    }
                    DeleteObject(outer);
                    return Err(error);
                }
                let ring = CombineRgn(edge, edge, center, 4);
                DeleteObject(center);
                let joined = if ring != 0 {
                    CombineRgn(outer, outer, edge, 2)
                } else {
                    0
                };
                DeleteObject(edge);
                if joined == 0 {
                    DeleteObject(outer);
                    return Err(io::Error::last_os_error());
                }
            }
            for (label, _) in &labels {
                let region = CreateRectRgn(label.left, label.top, label.right, label.bottom);
                if region.is_null() {
                    let error = io::Error::last_os_error();
                    DeleteObject(outer);
                    return Err(error);
                }
                let joined = CombineRgn(outer, outer, region, 2);
                DeleteObject(region);
                if joined == 0 {
                    DeleteObject(outer);
                    return Err(io::Error::last_os_error());
                }
            }
            LABEL_RECTS.with(|rects| *rects.borrow_mut() = labels);
            if SetWindowRgn(self.window, outer, 1) == 0 {
                let error = io::Error::last_os_error();
                DeleteObject(outer);
                return Err(error);
            }
            InvalidateRect(self.window, null(), 1);
            ShowWindow(self.window, SW_SHOWNOACTIVATE);
        }
        self.bounds = Some(bounds);
        self.marks = marks.to_vec();
        self.status_label = status_label;
        Ok(())
    }

    fn hide(&mut self) {
        if self.bounds.take().is_some() {
            unsafe { ShowWindow(self.window, SW_HIDE) };
        }
        self.marks.clear();
        self.status_label = "";
        LABEL_RECTS.with(|rects| rects.borrow_mut().clear());
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.window);
            UnregisterClassW(self.class_name.as_ptr(), self.instance);
        }
    }
}

fn foreground_bounds(title: &str, overlay: Handle) -> Option<Rect> {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null()
            || window == overlay
            || IsWindowVisible(window) == 0
            || IsIconic(window) != 0
        {
            return None;
        }
        let length = GetWindowTextLengthW(window);
        if length <= 0 {
            return None;
        }
        let mut text = vec![0u16; length as usize + 1];
        let count = GetWindowTextW(window, text.as_mut_ptr(), length + 1);
        if count <= 0
            || !String::from_utf16_lossy(&text[..count as usize])
                .to_lowercase()
                .contains(title)
        {
            return None;
        }
        let mut rect: Rect = zeroed();
        if DwmGetWindowAttribute(
            window,
            9,
            (&mut rect as *mut Rect).cast(),
            size_of::<Rect>() as u32,
        ) < 0
            && GetWindowRect(window, &mut rect) == 0
        {
            return None;
        }
        Some(rect)
    }
}

fn window_title_matches(window: Handle, title: &str) -> bool {
    unsafe {
        if window.is_null() || IsWindowVisible(window) == 0 {
            return false;
        }
        let length = GetWindowTextLengthW(window);
        if length <= 0 {
            return false;
        }
        let mut text = vec![0u16; length as usize + 1];
        let count = GetWindowTextW(window, text.as_mut_ptr(), length + 1);
        count > 0
            && String::from_utf16_lossy(&text[..count as usize])
                .to_lowercase()
                .contains(title)
    }
}

struct WindowSearch<'a> {
    title: &'a str,
    excluded: Handle,
    found: Handle,
}

unsafe extern "system" fn find_matching_window(window: Handle, parameter: isize) -> i32 {
    let search = unsafe { &mut *(parameter as *mut WindowSearch<'_>) };
    if window != search.excluded && window_title_matches(window, search.title) {
        search.found = window;
        0
    } else {
        1
    }
}

fn find_game_window(title: &str, excluded: Handle) -> Handle {
    let mut search = WindowSearch {
        title,
        excluded,
        found: null_mut(),
    };
    unsafe { EnumWindows(Some(find_matching_window), (&mut search as *mut _) as isize) };
    search.found
}

fn input_idle_duration() -> Option<Duration> {
    unsafe {
        let mut info = LastInputInfo {
            size: size_of::<LastInputInfo>() as u32,
            time: 0,
        };
        if GetLastInputInfo(&mut info) == 0 {
            return None;
        }
        Some(Duration::from_millis(
            GetTickCount().wrapping_sub(info.time) as u64,
        ))
    }
}

fn focus_matching_window(window: Handle) {
    if window.is_null() {
        return;
    }
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
}

fn capture(bounds: Rect) -> Option<(Vec<u8>, usize, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 || width > 8192 || height > 8192 {
        return None;
    }
    let length = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if length > 160 * 1024 * 1024 {
        return None;
    }
    unsafe {
        let screen = GetDC(null_mut());
        if screen.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(screen);
        if dc.is_null() {
            ReleaseDC(null_mut(), screen);
            return None;
        }
        let info = BitmapInfoHeader {
            size: size_of::<BitmapInfoHeader>() as u32,
            width,
            height: -height,
            planes: 1,
            bit_count: 32,
            compression: 0,
            size_image: 0,
            x_pels_per_meter: 0,
            y_pels_per_meter: 0,
            colors_used: 0,
            colors_important: 0,
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(screen, &info, 0, &mut bits, null_mut(), 0);
        let mut result = None;
        if !bitmap.is_null() && !bits.is_null() {
            let previous = SelectObject(dc, bitmap);
            if !previous.is_null() && previous as isize != -1 {
                // SRCCOPY without CAPTUREBLT excludes layered overlay windows.
                if BitBlt(
                    dc,
                    0,
                    0,
                    width,
                    height,
                    screen,
                    bounds.left,
                    bounds.top,
                    0x00cc_0020,
                ) != 0
                {
                    GdiFlush();
                    let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), length).to_vec();
                    result = Some((pixels, width as usize, height as usize));
                }
                SelectObject(dc, previous);
            }
        }
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        result
    }
}

struct ResourceTrack {
    mark: IconMatch,
    fingerprint: Option<u64>,
    visible: bool,
    last_seen: Instant,
}

fn resource_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = (i64::from(width) * 35 / 100).max(256).min(i64::from(width)) as i32;
    let search_height = (i64::from(height) * 35 / 100)
        .max(256)
        .min(i64::from(height)) as i32;
    Some((
        Rect {
            left: bounds.right - search_width,
            top: bounds.top,
            right: bounds.right,
            bottom: bounds.top + search_height,
        },
        (width - search_width) as usize,
    ))
}

fn general_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if height <= 0 || bounds.right <= bounds.left {
        return None;
    }
    let offset_y = (i64::from(height) * 70 / 100) as i32;
    Some((
        Rect {
            top: bounds.top + offset_y,
            ..bounds
        },
        offset_y as usize,
    ))
}

fn back_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = (i64::from(width) * 25 / 100).max(256).min(i64::from(width)) as i32;
    let search_height = (i64::from(height) * 30 / 100)
        .max(256)
        .min(i64::from(height)) as i32;
    Some((
        Rect {
            right: bounds.left + search_width,
            top: bounds.bottom - search_height,
            ..bounds
        },
        (height - search_height) as usize,
    ))
}

fn faction_search_bounds(bounds: Rect) -> Option<Rect> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = (i64::from(width) * 25 / 100).max(256).min(i64::from(width)) as i32;
    let search_height = (i64::from(height) * 30 / 100)
        .max(256)
        .min(i64::from(height)) as i32;
    Some(Rect {
        right: bounds.left + search_width,
        bottom: bounds.top + search_height,
        ..bounds
    })
}

fn war_search_bounds(bounds: Rect) -> Option<Rect> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    Some(Rect {
        right: bounds.left + width / 2,
        bottom: bounds.top + height / 2,
        ..bounds
    })
}

fn submit_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    if width < 2 || bounds.bottom <= bounds.top {
        return None;
    }
    let offset_x = width / 2;
    Some((
        Rect {
            left: bounds.left + offset_x,
            ..bounds
        },
        offset_x as usize,
    ))
}

fn manufacture_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = ((i64::from(width) * 30 + 99) / 100) as i32;
    Some((
        Rect {
            left: bounds.right - search_width,
            ..bounds
        },
        (width - search_width) as usize,
    ))
}

fn shop_orders_search_bounds(bounds: Rect) -> Option<(Rect, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = (i64::from(width) * 40 / 100).max(256).min(i64::from(width)) as i32;
    let search_height = (i64::from(height) * 25 / 100)
        .max(256)
        .min(i64::from(height)) as i32;
    let offset_x = (width - search_width) / 2;
    Some((
        Rect {
            left: bounds.left + offset_x,
            right: bounds.left + offset_x + search_width,
            bottom: bounds.top + search_height,
            ..bounds
        },
        offset_x as usize,
    ))
}

fn reconnect_search_bounds(bounds: Rect) -> Option<(Rect, usize, usize)> {
    let width = bounds.right.checked_sub(bounds.left)?;
    let height = bounds.bottom.checked_sub(bounds.top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let search_width = (i64::from(width) / 2).max(256).min(i64::from(width)) as i32;
    let search_height = (i64::from(height) / 2).max(256).min(i64::from(height)) as i32;
    let offset_x = (width - search_width) / 2;
    let offset_y = ((i64::from(height) * 40 / 100) as i32).min(height - search_height);
    Some((
        Rect {
            left: bounds.left + offset_x,
            top: bounds.top + offset_y,
            right: bounds.left + offset_x + search_width,
            bottom: bounds.top + offset_y + search_height,
        },
        offset_x as usize,
        offset_y as usize,
    ))
}

fn mark_patch(bounds: Rect, mark: IconMatch) -> Option<Rect> {
    let window_width = bounds
        .right
        .checked_sub(bounds.left)
        .and_then(|n| usize::try_from(n).ok())?;
    let window_height = bounds
        .bottom
        .checked_sub(bounds.top)
        .and_then(|n| usize::try_from(n).ok())?;
    let mark_right = mark.x.checked_add(mark.width)?;
    let mark_bottom = mark.y.checked_add(mark.height)?;
    if mark_right > window_width || mark_bottom > window_height {
        return None;
    }
    let left = mark.x.saturating_sub(3);
    let top = mark.y.saturating_sub(3);
    Some(Rect {
        left: bounds.left + left as i32,
        top: bounds.top + top as i32,
        right: bounds.left + mark_right.saturating_add(3).min(window_width) as i32,
        bottom: bounds.top + mark_bottom.saturating_add(3).min(window_height) as i32,
    })
}

fn patch_area(patch: Rect) -> i64 {
    i64::from(patch.right - patch.left) * i64::from(patch.bottom - patch.top)
}

fn patch_union(a: Rect, b: Rect) -> Rect {
    Rect {
        left: a.left.min(b.left),
        top: a.top.min(b.top),
        right: a.right.max(b.right),
        bottom: a.bottom.max(b.bottom),
    }
}

// Nearby marks share one GDI capture. Keep distant marks in separate
// patches so a few small labels never force a full-window capture.
fn visible_marks(bounds: Rect, marks: impl Iterator<Item = IconMatch>) -> HashSet<IconMatch> {
    let mut marks: Vec<_> = marks.collect();
    marks.sort_unstable_by_key(|mark| (mark.y, mark.x));
    marks.dedup();
    let mut groups: Vec<(Rect, Vec<IconMatch>)> = Vec::new();
    for mark in marks {
        let Some(patch) = mark_patch(bounds, mark) else {
            continue;
        };
        let group = groups.iter_mut().find(|(region, _)| {
            let union = patch_union(*region, patch);
            patch_area(union) <= 1_000_000
                && patch_area(union) <= 2 * (patch_area(*region) + patch_area(patch))
        });
        if let Some((region, members)) = group {
            *region = patch_union(*region, patch);
            members.push(mark);
        } else {
            groups.push((patch, vec![mark]));
        }
    }
    let mut visible = HashSet::new();
    for (region, members) in groups {
        let Some((pixels, width, height)) = capture(region) else {
            continue;
        };
        for mark in members {
            let local = IconMatch {
                x: mark.x - (region.left - bounds.left) as usize,
                y: mark.y - (region.top - bounds.top) as usize,
                ..mark
            };
            if verify_work_bar_at(&pixels, width, height, local) {
                visible.insert(mark);
            }
        }
    }
    visible
}

enum ScanResult {
    General(u64, Vec<IconMatch>),
    Completed(u64, Vec<IconMatch>),
    FullWorkBars(u64, Vec<IconMatch>),
    CollectActions(u64, Vec<IconMatch>),
    Resources(u64, Vec<IconMatch>),
    Back(u64, Vec<IconMatch>),
    Faction(u64, Vec<IconMatch>),
    War(u64, Vec<IconMatch>),
    WarManufacture(u64, Vec<IconMatch>),
    WarSubmit(u64, Vec<IconMatch>),
    Submit(u64, Vec<IconMatch>),
    Close(u64, Vec<IconMatch>),
    Reconnect(u64, Vec<IconMatch>),
    GeneralManufacture(u64, Vec<IconMatch>),
    Manufacture(u64, Vec<IconMatch>),
    ShopOrders(u64, Vec<IconMatch>),
    GoTown(u64, Vec<IconMatch>),
    ManufactureExecute(u64, Vec<IconMatch>),
    ManufactureDiamond(u64, Vec<IconMatch>),
    Leave(u64, Vec<IconMatch>),
    DeceptionWatch(u64, Vec<IconMatch>),
    SixfoldPower(u64, Vec<IconMatch>),
}

fn same_resource_position(a: IconMatch, b: IconMatch) -> bool {
    let radius = a.width.min(b.width) / 2;
    (a.x + a.width / 2).abs_diff(b.x + b.width / 2) < radius
        && (a.y + a.height / 2).abs_diff(b.y + b.height / 2) < radius
}

fn merge_work_bar_marks(
    bottom: &[IconMatch],
    full: &[IconMatch],
    completed: &[IconMatch],
) -> Vec<IconMatch> {
    let mut marks = Vec::new();
    for &mark in bottom.iter().chain(full) {
        if !completed
            .iter()
            .any(|&complete| completion_belongs_to_work_bar(mark, complete))
            && !marks
                .iter()
                .any(|&other| same_resource_position(mark, other))
        {
            marks.push(mark);
        }
    }
    marks.extend_from_slice(completed);
    marks
}

fn arrow_fingerprint(pixels: &[u8], stride: usize, mark: IconMatch) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for row in 0..9 {
        for column in 0..9 {
            let x = mark.x + (column + 4) * mark.width / 16;
            let y = mark.y + (row + 4) * mark.height / 16;
            let index = (y * stride + x) * 4;
            for &channel in &pixels[index..index + 3] {
                hash = (hash ^ u64::from(channel)).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    hash
}

impl ResourceTrack {
    fn new(mark: IconMatch, now: Instant) -> Self {
        Self {
            mark,
            fingerprint: None,
            visible: true,
            last_seen: now,
        }
    }

    fn refresh(&mut self, bounds: Rect, now: Instant) {
        let window_width = (bounds.right - bounds.left) as usize;
        let window_height = (bounds.bottom - bounds.top) as usize;
        let padding = (self.mark.width / 5).max(8);
        let left = self.mark.x.saturating_sub(padding);
        let top = self.mark.y.saturating_sub(padding);
        let right = (self.mark.x + self.mark.width + padding).min(window_width);
        let bottom = (self.mark.y + self.mark.height + padding).min(window_height);
        let patch = Rect {
            left: bounds.left + left as i32,
            top: bounds.top + top as i32,
            right: bounds.left + right as i32,
            bottom: bounds.top + bottom as i32,
        };
        let Some((pixels, width, height)) = capture(patch) else {
            self.visible = false;
            self.fingerprint = None;
            return;
        };
        let local = IconMatch {
            x: self.mark.x - left,
            y: self.mark.y - top,
            ..self.mark
        };
        let fingerprint = arrow_fingerprint(&pixels, width, local);
        if self.fingerprint == Some(fingerprint) {
            if self.visible {
                self.last_seen = now;
            }
            return;
        }
        match classify_resource_at(&pixels, width, height, local) {
            Some(found) => {
                self.fingerprint = Some(arrow_fingerprint(&pixels, width, found));
                self.mark = IconMatch {
                    x: found.x + left,
                    y: found.y + top,
                    ..found
                };
                self.visible = true;
                self.last_seen = now;
            }
            None => {
                self.fingerprint = Some(fingerprint);
                self.visible = false;
            }
        }
    }
}

pub fn run(title: &str, enable_shop_manufacture_bot: bool) -> io::Result<()> {
    log_service::initialize();
    tracing::info!("application started");
    unsafe { SetProcessDpiAwarenessContext(-4isize as Handle) };
    CAPS_ON.store(
        unsafe { GetKeyState(VK_CAPITAL) } & 1 != 0,
        Ordering::Relaxed,
    );
    CAPS_DOWN.store(
        unsafe { GetAsyncKeyState(VK_CAPITAL) } < 0,
        Ordering::Relaxed,
    );
    STOP.store(false, Ordering::Relaxed);
    let instance = unsafe { GetModuleHandleW(null()) };
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), instance, 0) };
    if hook.is_null() {
        return Err(io::Error::last_os_error());
    }
    let _hook = KeyboardHook(hook);
    let mut overlay = Overlay::new()?;
    let mut state_machine = StateMachine::default();
    let mut main_bot = MainBot::new(enable_shop_manufacture_bot);
    let title = title.to_lowercase();
    let mut state = RuntimeState::Running;
    let (general_frames, receive_general_frames) =
        mpsc::sync_channel::<(u64, usize, Vec<u8>, usize, usize)>(1);
    let (completed_frames, receive_completed_frames) =
        mpsc::sync_channel::<(u64, usize, Vec<u8>, usize, usize)>(1);
    let (full_work_bar_frames, receive_full_work_bar_frames) =
        mpsc::sync_channel::<(u64, Vec<u8>, usize, usize)>(1);
    let (collect_frames, receive_collect_frames) =
        mpsc::sync_channel::<(u64, Vec<u8>, usize, usize)>(1);
    let (watch_frames, receive_watch_frames) =
        mpsc::sync_channel::<(u64, Arc<Vec<u8>>, usize, usize)>(1);
    let (power_frames, receive_power_frames) =
        mpsc::sync_channel::<(u64, Arc<Vec<u8>>, usize, usize)>(1);
    let (resource_frames, receive_resource_frames) =
        mpsc::sync_channel::<(u64, usize, Vec<u8>, usize, usize)>(1);
    let (region_frames, receive_region_frames) =
        mpsc::sync_channel::<(u64, IconKind, usize, usize, Vec<u8>, usize, usize)>(4);
    let (results, receive_results) = mpsc::channel::<ScanResult>();
    let region_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, kind, offset_x, offset_y, pixels, width, height)) =
            receive_region_frames.recv()
        {
            if kind == IconKind::War {
                let mut marks = find_war_region_icons(&pixels, width, height);
                for mark in &mut marks {
                    mark.x += offset_x;
                    mark.y += offset_y;
                }
                let (war, actions): (Vec<_>, Vec<_>) =
                    marks.into_iter().partition(|m| m.kind == IconKind::War);
                let (manufacture, submit): (Vec<_>, Vec<_>) = actions
                    .into_iter()
                    .partition(|m| m.kind == IconKind::WarManufacture);
                if region_results
                    .send(ScanResult::WarManufacture(generation, manufacture))
                    .is_err()
                    || region_results
                        .send(ScanResult::WarSubmit(generation, submit))
                        .is_err()
                    || region_results
                        .send(ScanResult::War(generation, war))
                        .is_err()
                {
                    break;
                }
                continue;
            }
            if kind == IconKind::Faction {
                let mut marks = find_general_manufacture_icons(&pixels, width, height);
                for mark in &mut marks {
                    mark.x += offset_x;
                    mark.y += offset_y;
                }
                if region_results
                    .send(ScanResult::GeneralManufacture(generation, marks))
                    .is_err()
                {
                    break;
                }
            }
            // The back and town buttons share the lower-left capture.
            if kind == IconKind::Back {
                let mut town = find_go_town_icons(&pixels, width, height);
                for mark in &mut town {
                    mark.x += offset_x;
                    mark.y += offset_y;
                }
                if region_results
                    .send(ScanResult::GoTown(generation, town))
                    .is_err()
                {
                    break;
                }
            }
            let mut marks = match kind {
                IconKind::Back => find_back_icons(&pixels, width, height),
                IconKind::Faction => find_faction_icons(&pixels, width, height),
                IconKind::Reconnect => find_reconnect_icons(&pixels, width, height),
                IconKind::Submit => find_submit_icons(&pixels, width, height),
                IconKind::Manufacture => find_manufacture_icons(&pixels, width, height),
                IconKind::ShopOrders => find_shop_orders_icons(&pixels, width, height),
                _ => continue,
            };
            for mark in &mut marks {
                mark.x += offset_x;
                mark.y += offset_y;
            }
            let result = match kind {
                IconKind::Back => ScanResult::Back(generation, marks),
                IconKind::Faction => ScanResult::Faction(generation, marks),
                IconKind::Reconnect => ScanResult::Reconnect(generation, marks),
                IconKind::Submit => ScanResult::Submit(generation, marks),
                IconKind::Manufacture => ScanResult::Manufacture(generation, marks),
                IconKind::ShopOrders => ScanResult::ShopOrders(generation, marks),
                _ => continue,
            };
            if region_results.send(result).is_err() {
                break;
            }
        }
    });
    let general_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, offset_y, pixels, width, height)) = receive_general_frames.recv()
        {
            let mut leave = find_leave_icons(&pixels, width, height);
            for mark in &mut leave {
                mark.y += offset_y;
            }
            if general_results
                .send(ScanResult::Leave(generation, leave))
                .is_err()
            {
                break;
            }
            let mut execute = find_manufacture_execute_icons(&pixels, width, height);
            for mark in &mut execute {
                mark.y += offset_y;
            }
            if general_results
                .send(ScanResult::ManufactureExecute(generation, execute))
                .is_err()
            {
                break;
            }
            let mut diamonds = find_manufacture_diamond_icons(&pixels, width, height);
            for mark in &mut diamonds {
                mark.y += offset_y;
            }
            if general_results
                .send(ScanResult::ManufactureDiamond(generation, diamonds))
                .is_err()
            {
                break;
            }
            let mut marks = find_empty_work_bar_icons(&pixels, width, height);
            for mark in &mut marks {
                mark.y += offset_y;
            }
            if general_results
                .send(ScanResult::General(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    let completed_results = results.clone();
    thread::spawn(move || {
        let mut preferred_width = 82;
        let mut misses = 20;
        let mut frame_size = (0, 0);
        while let Ok((generation, offset_y, pixels, width, height)) =
            receive_completed_frames.recv()
        {
            if frame_size != (width, height) {
                frame_size = (width, height);
                preferred_width = 82;
                misses = 20;
            }
            let mut marks =
                find_completed_work_bar_icons_at_width(&pixels, width, height, preferred_width);
            if marks.is_empty() {
                misses += 1;
                if misses >= 20 {
                    marks = find_completed_work_bar_icons(&pixels, width, height);
                    misses = 0;
                }
            }
            if let Some(mark) = marks.first() {
                preferred_width = mark.width;
                misses = 0;
            }
            for mark in &mut marks {
                mark.y += offset_y;
            }
            if completed_results
                .send(ScanResult::Completed(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    let full_work_bar_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, pixels, width, height)) = receive_full_work_bar_frames.recv() {
            let marks = find_empty_work_bar_icons(&pixels, width, height);
            if full_work_bar_results
                .send(ScanResult::FullWorkBars(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    let collect_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, pixels, width, height)) = receive_collect_frames.recv() {
            let pixels = Arc::new(pixels);
            let _ = watch_frames.try_send((generation, Arc::clone(&pixels), width, height));
            let _ = power_frames.try_send((generation, Arc::clone(&pixels), width, height));
            let actions = find_collect_resource_icons(&pixels, width, height);
            if collect_results
                .send(ScanResult::CollectActions(generation, actions))
                .is_err()
            {
                break;
            }
        }
    });
    let watch_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, pixels, width, height)) = receive_watch_frames.recv() {
            let marks = find_deception_watch_icons(&pixels, width, height);
            if watch_results
                .send(ScanResult::DeceptionWatch(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    let power_results = results.clone();
    thread::spawn(move || {
        while let Ok((generation, pixels, width, height)) = receive_power_frames.recv() {
            let marks = find_sixfold_power_icons(&pixels, width, height);
            if power_results
                .send(ScanResult::SixfoldPower(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    thread::spawn(move || {
        while let Ok((generation, offset_x, pixels, width, height)) = receive_resource_frames.recv()
        {
            let mut close = find_close_icons(&pixels, width, height);
            for mark in &mut close {
                mark.x += offset_x;
            }
            if results.send(ScanResult::Close(generation, close)).is_err() {
                break;
            }
            let mut marks = find_resource_icons(&pixels, width, height);
            for mark in &mut marks {
                mark.x += offset_x;
            }
            if results
                .send(ScanResult::Resources(generation, marks))
                .is_err()
            {
                break;
            }
        }
    });
    let mut previous_bounds = None;
    let mut generation = 0u64;
    let mut general_marks = Vec::new();
    let mut completed_marks = Vec::new();
    let mut full_work_bar_marks = Vec::new();
    let mut action_marks = Vec::new();
    let mut watch_marks = Vec::new();
    let mut power_marks = Vec::new();
    let mut back_marks = Vec::new();
    let mut faction_marks = Vec::new();
    let mut close_marks = Vec::new();
    let mut reconnect_marks = Vec::new();
    let mut war_marks = Vec::new();
    let mut war_manufacture_marks = Vec::new();
    let mut war_submit_marks = Vec::new();
    let mut submit_marks = Vec::new();
    let mut general_manufacture_marks = Vec::new();
    let mut manufacture_marks = Vec::new();
    let mut shop_orders_marks = Vec::new();
    let mut go_town_marks = Vec::new();
    let mut execute_marks = Vec::new();
    let mut diamond_marks = Vec::new();
    let mut leave_marks = Vec::new();
    let mut resource_tracks: Vec<ResourceTrack> = Vec::new();
    let mut general_pending = false;
    let mut completed_pending = false;
    let mut full_work_bar_pending = false;
    let mut collect_pending = false;
    let mut resource_pending = false;
    let mut back_pending = false;
    let mut faction_pending = false;
    let mut reconnect_pending = false;
    let mut war_pending = false;
    let mut submit_pending = false;
    let mut manufacture_pending = false;
    let mut shop_orders_pending = false;
    let mut last_general_scan = Instant::now() - GENERAL_SCAN_INTERVAL;
    let mut last_completed_scan = Instant::now() - COMPLETED_SCAN_INTERVAL;
    let mut last_full_work_bar_scan = Instant::now() - FULL_WORK_BAR_SCAN_INTERVAL;
    let mut last_collect_scan = Instant::now() - COLLECT_ACTION_SCAN_INTERVAL;
    let mut last_resource_scan = Instant::now() - RESOURCE_SCAN_INTERVAL;
    let mut last_back_scan = Instant::now() - BACK_SCAN_INTERVAL;
    let mut last_faction_scan = Instant::now() - FACTION_SCAN_INTERVAL;
    let mut last_reconnect_scan = Instant::now() - RESOURCE_SCAN_INTERVAL;
    let mut last_war_scan = Instant::now() - FACTION_SCAN_INTERVAL;
    let mut last_submit_scan = Instant::now() - SUBMIT_SCAN_INTERVAL;
    let mut last_manufacture_scan = Instant::now() - MANUFACTURE_SCAN_INTERVAL;
    let mut last_shop_orders_scan = Instant::now() - SHOP_ORDERS_SCAN_INTERVAL;
    loop {
        unsafe {
            let mut message: Message = zeroed();
            while PeekMessageW(&mut message, null_mut(), 0, 0, 1) != 0 {
                if message.message == WM_QUIT {
                    STOP.store(true, Ordering::Relaxed);
                    break;
                }
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        state = state.update(
            STOP.load(Ordering::Relaxed),
            CAPS_ON.load(Ordering::Relaxed),
        );
        if state == RuntimeState::Stopped {
            break;
        }
        if state == RuntimeState::Running
            && let Some(idle) = input_idle_duration()
        {
            let foreground_matches = window_title_matches(unsafe { GetForegroundWindow() }, &title);
            if main_bot.should_focus_window(foreground_matches, idle) {
                let target = find_game_window(&title, overlay.window);
                if !target.is_null() {
                    focus_matching_window(target);
                    tracing::info!("TopFocusBot brought the matching game window forward");
                } else {
                    tracing::debug!("TopFocusBot found no matching visible game window");
                }
            }
        }
        let bounds = if state == RuntimeState::Running {
            foreground_bounds(&title, overlay.window)
        } else {
            None
        };
        if bounds != previous_bounds {
            generation = generation.wrapping_add(1);
            state_machine.update(Vec::new());
            general_marks.clear();
            completed_marks.clear();
            full_work_bar_marks.clear();
            action_marks.clear();
            watch_marks.clear();
            power_marks.clear();
            back_marks.clear();
            faction_marks.clear();
            close_marks.clear();
            reconnect_marks.clear();
            war_marks.clear();
            war_manufacture_marks.clear();
            war_submit_marks.clear();
            submit_marks.clear();
            general_manufacture_marks.clear();
            manufacture_marks.clear();
            shop_orders_marks.clear();
            go_town_marks.clear();
            execute_marks.clear();
            diamond_marks.clear();
            leave_marks.clear();
            resource_tracks.clear();
            previous_bounds = bounds;
            last_general_scan = Instant::now() - GENERAL_SCAN_INTERVAL;
            last_completed_scan = Instant::now() - COMPLETED_SCAN_INTERVAL;
            last_full_work_bar_scan = Instant::now() - FULL_WORK_BAR_SCAN_INTERVAL;
            last_collect_scan = Instant::now() - COLLECT_ACTION_SCAN_INTERVAL;
            last_resource_scan = Instant::now() - RESOURCE_SCAN_INTERVAL;
            last_back_scan = Instant::now() - BACK_SCAN_INTERVAL;
            last_faction_scan = Instant::now() - FACTION_SCAN_INTERVAL;
            last_reconnect_scan = Instant::now() - RESOURCE_SCAN_INTERVAL;
            last_war_scan = Instant::now() - FACTION_SCAN_INTERVAL;
            last_submit_scan = Instant::now() - SUBMIT_SCAN_INTERVAL;
            last_manufacture_scan = Instant::now() - MANUFACTURE_SCAN_INTERVAL;
            last_shop_orders_scan = Instant::now() - SHOP_ORDERS_SCAN_INTERVAL;
        }
        while let Ok(result) = receive_results.try_recv() {
            match result {
                ScanResult::General(result_generation, found) => {
                    general_pending = false;
                    if result_generation == generation {
                        general_marks = found;
                    }
                }
                ScanResult::Completed(result_generation, found) => {
                    completed_pending = false;
                    if result_generation == generation {
                        completed_marks = found;
                    }
                }
                ScanResult::FullWorkBars(result_generation, found) => {
                    full_work_bar_pending = false;
                    if result_generation == generation {
                        full_work_bar_marks = found;
                    }
                }
                ScanResult::CollectActions(result_generation, found) => {
                    collect_pending = false;
                    if result_generation == generation {
                        action_marks = found;
                    }
                }
                ScanResult::DeceptionWatch(result_generation, found) => {
                    if result_generation == generation {
                        watch_marks = found;
                    }
                }
                ScanResult::SixfoldPower(result_generation, found) => {
                    if result_generation == generation {
                        power_marks = found;
                    }
                }
                ScanResult::Back(result_generation, found) => {
                    back_pending = false;
                    if result_generation == generation {
                        back_marks = found;
                    }
                }
                ScanResult::Faction(result_generation, found) => {
                    faction_pending = false;
                    if result_generation == generation {
                        faction_marks = found;
                    }
                }
                ScanResult::Close(result_generation, found) => {
                    if result_generation == generation {
                        close_marks = found;
                    }
                }
                ScanResult::Reconnect(result_generation, found) => {
                    reconnect_pending = false;
                    if result_generation == generation {
                        reconnect_marks = found;
                    }
                }
                ScanResult::War(result_generation, found) => {
                    war_pending = false;
                    if result_generation == generation {
                        war_marks = found;
                    }
                }
                ScanResult::WarManufacture(result_generation, found) => {
                    if result_generation == generation {
                        war_manufacture_marks = found;
                    }
                }
                ScanResult::WarSubmit(result_generation, found) => {
                    if result_generation == generation {
                        war_submit_marks = found;
                    }
                }
                ScanResult::Submit(result_generation, found) => {
                    submit_pending = false;
                    if result_generation == generation {
                        submit_marks = found;
                    }
                }
                ScanResult::GeneralManufacture(result_generation, found) => {
                    if result_generation == generation {
                        general_manufacture_marks = found;
                    }
                }
                ScanResult::Manufacture(result_generation, found) => {
                    manufacture_pending = false;
                    if result_generation == generation {
                        manufacture_marks = found;
                    }
                }
                ScanResult::ShopOrders(result_generation, found) => {
                    shop_orders_pending = false;
                    if result_generation == generation {
                        shop_orders_marks = found;
                    }
                }
                ScanResult::GoTown(result_generation, found) => {
                    if result_generation == generation {
                        go_town_marks = found;
                    }
                }
                ScanResult::ManufactureExecute(result_generation, found) => {
                    if result_generation == generation {
                        execute_marks = found;
                    }
                }
                ScanResult::ManufactureDiamond(result_generation, found) => {
                    if result_generation == generation {
                        diamond_marks = found;
                    }
                }
                ScanResult::Leave(result_generation, found) => {
                    if result_generation == generation {
                        leave_marks = found;
                    }
                }
                ScanResult::Resources(result_generation, found) => {
                    resource_pending = false;
                    if result_generation != generation {
                        continue;
                    }
                    for mark in found {
                        if !resource_tracks
                            .iter()
                            .any(|track| same_resource_position(track.mark, mark))
                            && resource_tracks.len() < 32
                        {
                            resource_tracks.push(ResourceTrack::new(mark, Instant::now()));
                        }
                    }
                }
            }
        }
        match bounds {
            Some(bounds) => {
                let now = Instant::now();
                for track in &mut resource_tracks {
                    track.refresh(bounds, now);
                }
                resource_tracks
                    .retain(|track| now.duration_since(track.last_seen) < TRACK_RETENTION);
                let groups = [
                    &mut general_marks,
                    &mut completed_marks,
                    &mut full_work_bar_marks,
                    &mut action_marks,
                    &mut watch_marks,
                    &mut power_marks,
                    &mut back_marks,
                    &mut faction_marks,
                    &mut close_marks,
                    &mut reconnect_marks,
                    &mut war_marks,
                    &mut war_manufacture_marks,
                    &mut war_submit_marks,
                    &mut submit_marks,
                    &mut general_manufacture_marks,
                    &mut manufacture_marks,
                    &mut shop_orders_marks,
                    &mut go_town_marks,
                    &mut execute_marks,
                    &mut diamond_marks,
                    &mut leave_marks,
                ];
                let visible = visible_marks(
                    bounds,
                    groups.iter().flat_map(|marks| marks.iter().copied()),
                );
                for marks in groups {
                    marks.retain(|mark| visible.contains(mark));
                }
                let mut visible_marks =
                    merge_work_bar_marks(&general_marks, &full_work_bar_marks, &completed_marks);
                visible_marks.extend_from_slice(&action_marks);
                visible_marks.extend_from_slice(&watch_marks);
                visible_marks.extend_from_slice(&power_marks);
                visible_marks.extend_from_slice(&back_marks);
                visible_marks.extend_from_slice(&faction_marks);
                visible_marks.extend_from_slice(&close_marks);
                visible_marks.extend_from_slice(&reconnect_marks);
                visible_marks.extend_from_slice(&war_marks);
                visible_marks.extend_from_slice(&war_manufacture_marks);
                visible_marks.extend_from_slice(&war_submit_marks);
                visible_marks.extend(submit_marks.iter().copied().filter(|&mark| {
                    !war_submit_marks
                        .iter()
                        .any(|&war| same_resource_position(mark, war))
                }));
                visible_marks.extend_from_slice(&general_manufacture_marks);
                visible_marks.extend(manufacture_marks.iter().copied().filter(|&mark| {
                    !war_manufacture_marks
                        .iter()
                        .any(|&war| same_resource_position(mark, war))
                        && !execute_marks
                            .iter()
                            .any(|&execute| same_resource_position(mark, execute))
                        && !diamond_marks
                            .iter()
                            .any(|&diamond| same_resource_position(mark, diamond))
                }));
                visible_marks.extend_from_slice(&shop_orders_marks);
                visible_marks.extend_from_slice(&go_town_marks);
                visible_marks.extend_from_slice(&execute_marks);
                visible_marks.extend_from_slice(&diamond_marks);
                visible_marks.extend_from_slice(&leave_marks);
                visible_marks.extend(
                    resource_tracks
                        .iter()
                        .filter(|track| track.visible)
                        .map(|track| track.mark),
                );
                state_machine.update(visible_marks);
                let screen_height = (bounds.bottom - bounds.top).max(0) as usize;
                let command = main_bot.next_command(&state_machine, screen_height);
                if let Some(command) = command {
                    execute_bot_action(command.source, command.target, command.action, bounds)?;
                }
                let status_label = if matches!(
                    state_machine.scenario(),
                    Some(Scenario::GeneralManufacture | Scenario::FactionWar)
                ) {
                    scenario_label(state_machine.scenario())
                } else {
                    main_bot
                        .active_bot_name()
                        .unwrap_or_else(|| scenario_label(state_machine.scenario()))
                };
                overlay.show(bounds, state_machine.marks(), status_label)?;
                if !general_pending && last_general_scan.elapsed() >= GENERAL_SCAN_INTERVAL {
                    last_general_scan = Instant::now();
                    if let Some((region, offset_y)) = general_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        general_pending = general_frames
                            .try_send((generation, offset_y, pixels, width, height))
                            .is_ok();
                    } else {
                        general_marks.clear();
                        execute_marks.clear();
                        diamond_marks.clear();
                        leave_marks.clear();
                    }
                }
                if !completed_pending && last_completed_scan.elapsed() >= COMPLETED_SCAN_INTERVAL {
                    last_completed_scan = Instant::now();
                    if let Some((region, offset_y)) = general_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        completed_pending = completed_frames
                            .try_send((generation, offset_y, pixels, width, height))
                            .is_ok();
                    } else {
                        completed_marks.clear();
                    }
                }
                if !collect_pending && last_collect_scan.elapsed() >= COLLECT_ACTION_SCAN_INTERVAL {
                    last_collect_scan = Instant::now();
                    if let Some((pixels, width, height)) = capture(bounds) {
                        collect_pending = collect_frames
                            .try_send((generation, pixels, width, height))
                            .is_ok();
                    } else {
                        action_marks.clear();
                    }
                }
                if !full_work_bar_pending
                    && last_full_work_bar_scan.elapsed() >= FULL_WORK_BAR_SCAN_INTERVAL
                {
                    last_full_work_bar_scan = Instant::now();
                    if let Some((pixels, width, height)) = capture(bounds) {
                        full_work_bar_pending = full_work_bar_frames
                            .try_send((generation, pixels, width, height))
                            .is_ok();
                    } else {
                        full_work_bar_marks.clear();
                    }
                }
                if !back_pending && last_back_scan.elapsed() >= BACK_SCAN_INTERVAL {
                    last_back_scan = Instant::now();
                    if let Some((region, offset_y)) = back_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        back_pending = region_frames
                            .try_send((
                                generation,
                                IconKind::Back,
                                0,
                                offset_y,
                                pixels,
                                width,
                                height,
                            ))
                            .is_ok();
                    } else {
                        back_marks.clear();
                        go_town_marks.clear();
                    }
                }
                if !faction_pending && last_faction_scan.elapsed() >= FACTION_SCAN_INTERVAL {
                    last_faction_scan = Instant::now();
                    if let Some(region) = faction_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        faction_pending = region_frames
                            .try_send((generation, IconKind::Faction, 0, 0, pixels, width, height))
                            .is_ok();
                    } else {
                        faction_marks.clear();
                        general_manufacture_marks.clear();
                    }
                }
                if !reconnect_pending && last_reconnect_scan.elapsed() >= RESOURCE_SCAN_INTERVAL {
                    last_reconnect_scan = Instant::now();
                    if let Some((region, offset_x, offset_y)) = reconnect_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        reconnect_pending = region_frames
                            .try_send((
                                generation,
                                IconKind::Reconnect,
                                offset_x,
                                offset_y,
                                pixels,
                                width,
                                height,
                            ))
                            .is_ok();
                    } else {
                        reconnect_marks.clear();
                    }
                }
                if !war_pending && last_war_scan.elapsed() >= FACTION_SCAN_INTERVAL {
                    last_war_scan = Instant::now();
                    if let Some(region) = war_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        war_pending = region_frames
                            .try_send((generation, IconKind::War, 0, 0, pixels, width, height))
                            .is_ok();
                    } else {
                        war_marks.clear();
                        war_manufacture_marks.clear();
                        war_submit_marks.clear();
                    }
                }
                if !submit_pending && last_submit_scan.elapsed() >= SUBMIT_SCAN_INTERVAL {
                    last_submit_scan = Instant::now();
                    if let Some((region, offset_x)) = submit_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        submit_pending = region_frames
                            .try_send((
                                generation,
                                IconKind::Submit,
                                offset_x,
                                0,
                                pixels,
                                width,
                                height,
                            ))
                            .is_ok();
                    } else {
                        submit_marks.clear();
                    }
                }
                if !manufacture_pending
                    && last_manufacture_scan.elapsed() >= MANUFACTURE_SCAN_INTERVAL
                {
                    last_manufacture_scan = Instant::now();
                    if let Some((region, offset_x)) = manufacture_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        manufacture_pending = region_frames
                            .try_send((
                                generation,
                                IconKind::Manufacture,
                                offset_x,
                                0,
                                pixels,
                                width,
                                height,
                            ))
                            .is_ok();
                    } else {
                        manufacture_marks.clear();
                    }
                }
                if !shop_orders_pending
                    && last_shop_orders_scan.elapsed() >= SHOP_ORDERS_SCAN_INTERVAL
                {
                    last_shop_orders_scan = Instant::now();
                    if let Some((region, offset_x)) = shop_orders_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        shop_orders_pending = region_frames
                            .try_send((
                                generation,
                                IconKind::ShopOrders,
                                offset_x,
                                0,
                                pixels,
                                width,
                                height,
                            ))
                            .is_ok();
                    } else {
                        shop_orders_marks.clear();
                    }
                }
                if !resource_pending && last_resource_scan.elapsed() >= RESOURCE_SCAN_INTERVAL {
                    last_resource_scan = Instant::now();
                    if let Some((region, offset_x)) = resource_search_bounds(bounds)
                        && let Some((pixels, width, height)) = capture(region)
                    {
                        resource_pending = resource_frames
                            .try_send((generation, offset_x, pixels, width, height))
                            .is_ok();
                    }
                }
            }
            None => {
                state_machine.update(Vec::new());
                overlay.hide();
            }
        }
        thread::sleep(Duration::from_millis(25));
    }
    log_service::shutdown();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        BORDER, IconMatch, Rect, SCENARIO_LABEL_LEFT, Size, arrow_fingerprint, back_search_bounds,
        faction_search_bounds, general_search_bounds, label_rect, manufacture_search_bounds,
        merge_work_bar_marks, reconnect_search_bounds, resource_search_bounds,
        same_resource_position, scenario_label, scenario_label_rect, shop_orders_search_bounds,
        submit_search_bounds, war_search_bounds,
    };
    use cadria_item_shop::recognition::IconKind;
    use cadria_item_shop::state::Scenario;

    #[test]
    fn submit_search_is_in_the_right_half() {
        let bounds = Rect {
            left: -100,
            top: 20,
            right: 1500,
            bottom: 920,
        };
        let (region, offset) = submit_search_bounds(bounds).unwrap();
        assert_eq!(
            (region.left, region.top, region.right, region.bottom, offset),
            (700, 20, 1500, 920, 800)
        );
        assert!(
            submit_search_bounds(Rect {
                right: -100,
                ..bounds
            })
            .is_none()
        );
    }

    #[test]
    fn war_search_is_the_upper_left_quadrant() {
        let bounds = Rect {
            left: -100,
            top: 20,
            right: 1500,
            bottom: 920,
        };
        let region = war_search_bounds(bounds).unwrap();
        assert_eq!(
            (region.left, region.top, region.right, region.bottom),
            (-100, 20, 700, 470)
        );
        assert!(
            war_search_bounds(Rect {
                right: -100,
                ..bounds
            })
            .is_none()
        );
        assert_eq!(scenario_label(Some(Scenario::FactionWar)), "勢力戰爭");
    }

    #[test]
    fn reconnect_search_is_centered_below_the_middle() {
        let bounds = Rect {
            left: 10,
            top: 20,
            right: 1610,
            bottom: 920,
        };
        let (region, x, y) = reconnect_search_bounds(bounds).unwrap();
        assert_eq!(
            (region.left, region.top, region.right, region.bottom),
            (410, 380, 1210, 830)
        );
        assert_eq!((x, y), (400, 360));
        assert!(reconnect_search_bounds(Rect { right: 0, ..bounds }).is_none());
    }

    #[test]
    fn merges_overlapping_work_bar_scans_and_prefers_completion() {
        let empty = IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 20,
            y: 10,
            width: 100,
            height: 125,
        };
        let duplicate = IconMatch {
            x: 22,
            width: 98,
            ..empty
        };
        let next = IconMatch { x: 125, ..empty };
        let complete = IconMatch {
            kind: IconKind::WorkBarComplete,
            x: 30,
            y: 115,
            width: 82,
            height: 30,
        };
        assert_eq!(
            merge_work_bar_marks(&[empty, next], &[duplicate, next], &[]),
            vec![empty, next]
        );
        assert_eq!(
            merge_work_bar_marks(&[empty, next], &[duplicate], &[complete]),
            vec![next, complete]
        );
    }

    #[test]
    fn active_scenario_label_is_anchored_near_the_window_title() {
        let size = Size {
            width: 120,
            height: 24,
        };
        let rect = scenario_label_rect(800, &size);

        assert_eq!(rect.left, SCENARIO_LABEL_LEFT);
        assert_eq!(rect.right, SCENARIO_LABEL_LEFT + size.width);
        assert_eq!(rect.top, BORDER);
        assert_eq!(scenario_label(Some(Scenario::Manufacture)), "製造");
        assert_eq!(scenario_label(None), "無");
    }

    #[test]
    fn shop_orders_search_is_centered_at_the_top() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        let (region, offset_x) = shop_orders_search_bounds(bounds).unwrap();
        assert!(
            region
                == Rect {
                    left: -1344,
                    top: 100,
                    right: -576,
                    bottom: 370
                }
        );
        assert_eq!(offset_x, 576);
        let small = Rect {
            left: 20,
            top: 30,
            right: 120,
            bottom: 110,
        };
        assert!(shop_orders_search_bounds(small).unwrap().0 == small);
        assert!(
            shop_orders_search_bounds(Rect {
                right: -1920,
                ..bounds
            })
            .is_none()
        );
    }

    #[test]
    fn manufacture_search_uses_the_right_thirty_percent() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        let (region, offset_x) = manufacture_search_bounds(bounds).unwrap();
        assert!(
            region
                == Rect {
                    left: -576,
                    ..bounds
                }
        );
        assert_eq!(offset_x, 1344);
        assert!(
            manufacture_search_bounds(Rect {
                right: -1920,
                ..bounds
            })
            .is_none()
        );
    }

    #[test]
    fn faction_search_is_in_the_upper_left_of_the_game_window() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        assert!(
            faction_search_bounds(bounds).unwrap()
                == Rect {
                    left: -1920,
                    top: 100,
                    right: -1440,
                    bottom: 424,
                }
        );
        let small = Rect {
            left: 20,
            top: 30,
            right: 120,
            bottom: 110,
        };
        assert!(faction_search_bounds(small).unwrap() == small);
        assert!(
            faction_search_bounds(Rect {
                right: -1920,
                ..bounds
            })
            .is_none()
        );
    }

    #[test]
    fn back_search_is_in_the_lower_left_of_the_game_window() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        let (region, offset_y) = back_search_bounds(bounds).unwrap();
        assert!(
            region
                == Rect {
                    left: -1920,
                    top: 856,
                    right: -1440,
                    bottom: 1180
                }
        );
        assert_eq!(offset_y, 756);
        let small = Rect {
            left: 20,
            top: 30,
            right: 120,
            bottom: 110,
        };
        assert!(back_search_bounds(small).unwrap().0 == small);
        assert!(
            back_search_bounds(Rect {
                right: -1920,
                ..bounds
            })
            .is_none()
        );
    }

    #[test]
    fn label_appears_above_icon_and_stays_inside_window() {
        let mark = IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 180,
            y: 50,
            width: 74,
            height: 92,
        };
        let rect = label_rect(
            mark,
            260,
            200,
            &Size {
                width: 110,
                height: 24,
            },
        );
        assert_eq!(rect.left, 147);
        assert_eq!(rect.top, 29);
        assert_eq!(rect.right, 260 - BORDER);
        assert_eq!(rect.bottom, 53);
    }

    #[test]
    fn label_appears_below_icon_near_top_edge() {
        let mark = IconMatch {
            kind: IconKind::WorkBarEmpty,
            x: 10,
            y: 0,
            width: 74,
            height: 92,
        };
        let rect = label_rect(
            mark,
            260,
            200,
            &Size {
                width: 110,
                height: 24,
            },
        );
        assert_eq!(rect.left, 13);
        assert_eq!(rect.top, 95);
        assert_eq!(rect.bottom, 119);
    }

    #[test]
    fn resource_switch_changes_the_arrow_fingerprint() {
        let expanded = include_bytes!("../assets/resource-expanded.bgra");
        let closed = include_bytes!("../assets/resource-closed.bgra");
        let a = IconMatch {
            kind: IconKind::CollectResourcesExpanded,
            x: 0,
            y: 0,
            width: 61,
            height: 55,
        };
        let b = IconMatch {
            kind: IconKind::CollectResourcesClosed,
            width: 64,
            height: 56,
            ..a
        };
        assert_ne!(
            arrow_fingerprint(expanded, 61, a),
            arrow_fingerprint(closed, 64, b)
        );
        assert!(same_resource_position(a, b));
        assert!(!same_resource_position(a, IconMatch { x: 100, ..b }));
    }

    #[test]
    fn resource_search_is_in_the_upper_right_of_the_game_window() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        let (region, offset_x) = resource_search_bounds(bounds).unwrap();
        assert!(
            region
                == Rect {
                    left: -672,
                    top: 100,
                    right: 0,
                    bottom: 478
                }
        );
        assert_eq!(offset_x, 1248);
    }

    #[test]
    fn resource_search_handles_small_and_invalid_windows() {
        let small = Rect {
            left: 20,
            top: 30,
            right: 120,
            bottom: 110,
        };
        let (region, offset_x) = resource_search_bounds(small).unwrap();
        assert!(region == small);
        assert_eq!(offset_x, 0);
        assert!(resource_search_bounds(Rect { right: 10, ..small }).is_none());
    }

    #[test]
    fn general_search_uses_bottom_thirty_percent() {
        let bounds = Rect {
            left: -1920,
            top: 100,
            right: 0,
            bottom: 1180,
        };
        let (region, offset_y) = general_search_bounds(bounds).unwrap();
        assert!(region == Rect { top: 856, ..bounds });
        assert_eq!(offset_y, 756);
        assert!(
            general_search_bounds(Rect {
                bottom: 50,
                ..bounds
            })
            .is_none()
        );
    }
}
