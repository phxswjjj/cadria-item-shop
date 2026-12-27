use cadria_item_shop::RuntimeState;
use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

type Handle = *mut c_void;
type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;
type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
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

#[allow(non_snake_case)]
#[link(name = "user32")]
unsafe extern "system" {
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
    fn IsWindowVisible(window: Handle) -> i32;
    fn IsIconic(window: Handle) -> i32;
    fn GetWindowTextLengthW(window: Handle) -> i32;
    fn GetWindowTextW(window: Handle, text: *mut u16, max_count: i32) -> i32;
    fn GetWindowRect(window: Handle, rect: *mut Rect) -> i32;
    fn GetKeyState(key: i32) -> i16;
    fn GetAsyncKeyState(key: i32) -> i16;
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
    fn CreateSolidBrush(color: u32) -> Handle;
    fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> Handle;
    fn CombineRgn(dest: Handle, first: Handle, second: Handle, mode: i32) -> i32;
    fn DeleteObject(object: Handle) -> i32;
}

#[allow(non_snake_case)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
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
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_POPUP: u32 = 0x8000_0000;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const SWP_NOACTIVATE: u32 = 0x0010;
const BORDER: i32 = 3;

static STOP: AtomicBool = AtomicBool::new(false);
static CAPS_ON: AtomicBool = AtomicBool::new(false);
static CAPS_DOWN: AtomicBool = AtomicBool::new(false);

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
}

impl Overlay {
    fn new() -> io::Result<Self> {
        let class_name: Vec<u16> = "CadriaItemShopOverlay\0".encode_utf16().collect();
        unsafe {
            let instance = GetModuleHandleW(null());
            if instance.is_null() {
                return Err(io::Error::last_os_error());
            }
            let brush = CreateSolidBrush(0x00ff_dc00);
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
            };
            if SetLayeredWindowAttributes(window, 0, 255, 2) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(overlay)
        }
    }

    fn show(&mut self, bounds: Rect) -> io::Result<()> {
        if self.bounds == Some(bounds) {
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
            if SetWindowRgn(self.window, outer, 1) == 0 {
                let error = io::Error::last_os_error();
                DeleteObject(outer);
                return Err(error);
            }
            ShowWindow(self.window, SW_SHOWNOACTIVATE);
        }
        self.bounds = Some(bounds);
        Ok(())
    }

    fn hide(&mut self) {
        if self.bounds.take().is_some() {
            unsafe { ShowWindow(self.window, SW_HIDE) };
        }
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

pub fn run(title: &str) -> io::Result<()> {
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
    let title = title.to_lowercase();
    let mut state = RuntimeState::Running;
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
        let bounds = if state == RuntimeState::Running {
            foreground_bounds(&title, overlay.window)
        } else {
            None
        };
        match bounds {
            Some(bounds) => overlay.show(bounds)?,
            None => overlay.hide(),
        }
        thread::sleep(Duration::from_millis(25));
    }
    Ok(())
}
