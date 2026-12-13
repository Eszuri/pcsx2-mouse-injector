use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassExW,
    TranslateMessage, MSG, WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::logging::{log, LogThrottle};

static RAW_HWND: AtomicIsize = AtomicIsize::new(0);
static ACCUMULATOR: OnceLock<Arc<RawMouseAccumulator>> = OnceLock::new();
static RAW_COUNT: AtomicU64 = AtomicU64::new(0);
static REG_ERR_LOG: LogThrottle = LogThrottle::new();

pub struct RawMouseAccumulator {
    pub dx: AtomicI32,
    pub dy: AtomicI32,
}

impl RawMouseAccumulator {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            dx: AtomicI32::new(0),
            dy: AtomicI32::new(0),
        })
    }

    pub fn take(&self) -> (i32, i32) {
        (
            self.dx.swap(0, Ordering::Relaxed),
            self.dy.swap(0, Ordering::Relaxed),
        )
    }

    pub fn reset(&self) {
        self.dx.store(0, Ordering::Relaxed);
        self.dy.store(0, Ordering::Relaxed);
    }
}

pub fn ensure_raw_input_registered() {
    let raw = RAW_HWND.load(Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    if register(raw as HWND) == 0 {
        REG_ERR_LOG.log(false, 5000, || {
            format!(
                "Raw input registration failed: {}",
                unsafe { windows_sys::Win32::Foundation::GetLastError() }
            )
        });
    }
}

fn register(hwnd: HWND) -> i32 {
    let rid = RAWINPUTDEVICE {
        usUsagePage: 0x01,
        usUsage: 0x02,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: hwnd,
    };
    unsafe { RegisterRawInputDevices(&rid, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) }
}

unsafe extern "system" fn raw_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    const WM_INPUT: u32 = 0x00FF;

    if msg == WM_INPUT {
        #[repr(C, align(8))]
        struct RawBuffer {
            bytes: [u8; 256],
        }
        let mut raw_buf = RawBuffer { bytes: [0u8; 256] };
        let mut size = std::mem::size_of::<RawBuffer>() as u32;
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;

        unsafe {
            let res = GetRawInputData(
                lparam as HRAWINPUT,
                RID_INPUT,
                raw_buf.bytes.as_mut_ptr() as *mut c_void,
                &mut size,
                header_size,
            );

            if res != u32::MAX && res > 0 {
                let raw = &*(raw_buf.bytes.as_ptr() as *const RAWINPUT);
                if raw.header.dwType == 0 {
                    let mouse = &raw.data.mouse;
                    let (last_x, last_y) = (mouse.lLastX, mouse.lLastY);
                    // Skip absolute-coordinate devices.
                    if (mouse.usFlags & 0x01) == 0
                        && (last_x != 0 || last_y != 0)
                        && let Some(acc) = ACCUMULATOR.get()
                    {
                        acc.dx.fetch_add(last_x, Ordering::Relaxed);
                        acc.dy.fetch_add(last_y, Ordering::Relaxed);

                        let c = RAW_COUNT.fetch_add(1, Ordering::Relaxed);
                        if c < 5 || c % 1000 == 0 {
                            log(&format!(
                                "[RAW_INPUT] #{} dx={}, dy={}, flags=0x{:X}",
                                c + 1, last_x, last_y, mouse.usFlags
                            ));
                        }
                    }
                }
            }
        }
        return 0;
    }

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub fn start_raw_input_listener(acc: Arc<RawMouseAccumulator>) -> std::thread::JoinHandle<()> {
    let _ = ACCUMULATOR.set(acc);

    std::thread::spawn(|| unsafe {
        let instance = GetModuleHandleW(null_mut());
        let class_name: Vec<u16> = "Pcsx2RawMouseListener\0".encode_utf16().collect();
        let win_name: Vec<u16> = "Pcsx2RawMouseTopWindow\0".encode_utf16().collect();

        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(raw_wnd_proc);
        wc.hInstance = instance;
        wc.lpszClassName = class_name.as_ptr();

        let atom = RegisterClassExW(&wc);
        log(&format!("RawListener RegisterClassExW atom: {}", atom));

        // RIDEV_INPUTSINK requires a top-level window with no parent.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name.as_ptr(),
            win_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );

        log(&format!("RawListener CreateWindowExW hwnd: {:?}", hwnd));
        if hwnd.is_null() {
            log(&format!(
                "Failed CreateWindowExW: {}",
                windows_sys::Win32::Foundation::GetLastError()
            ));
            return;
        }

        RAW_HWND.store(hwnd as isize, Ordering::SeqCst);

        let reg = register(hwnd);
        log(&format!("Initial RegisterRawInputDevices hwnd ({:?}): {}", hwnd, reg));
        if reg == 0 {
            log(&format!(
                "Failed RegisterRawInputDevices: {}",
                windows_sys::Win32::Foundation::GetLastError()
            ));
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    })
}