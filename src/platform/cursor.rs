use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ClipCursor, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowRect, SetCursorPos,
    SM_CXSCREEN, SM_CYSCREEN,
};

const MAX_STEP: i32 = 35;
const DRIFT_LIMIT: i32 = 80;
const RECENTER_EVERY: u32 = 50;

pub struct CursorLock {
    center: POINT,
    last: POINT,
    suppress: u32,
    ticks: u32,
}

impl CursorLock {
    pub fn new() -> Self {
        Self {
            center: POINT { x: 0, y: 0 },
            last: POINT { x: 0, y: 0 },
            suppress: 0,
            ticks: 0,
        }
    }

    pub fn engage(&mut self) {
        unsafe {
            let fg = GetForegroundWindow();
            let mut rect: RECT = std::mem::zeroed();
            if !fg.is_null() && GetWindowRect(fg, &mut rect) != 0 {
                self.center = POINT {
                    x: (rect.left + rect.right) / 2,
                    y: (rect.top + rect.bottom) / 2,
                };
                ClipCursor(&rect);
            } else {
                self.center = POINT {
                    x: GetSystemMetrics(SM_CXSCREEN) / 2,
                    y: GetSystemMetrics(SM_CYSCREEN) / 2,
                };
            }
            SetCursorPos(self.center.x, self.center.y);
            self.last = self.center;
            self.suppress = 5;
        }
    }

    pub fn release() {
        unsafe { ClipCursor(std::ptr::null()) };
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    // Cursor-delta fallback; rejects click warps and recenters drift.
    pub fn delta(&mut self) -> (i32, i32) {
        let mut cur = POINT { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&mut cur) != 0 };

        let mut delta = (0, 0);
        if ok && self.suppress == 0 {
            let d = (cur.x - self.last.x, cur.y - self.last.y);
            if d.0.abs() <= MAX_STEP && d.1.abs() <= MAX_STEP {
                delta = d;
            }
        }

        if self.suppress > 0 {
            self.suppress -= 1;
        }
        if ok {
            self.last = cur;
            let drift_x = (cur.x - self.center.x).abs();
            let drift_y = (cur.y - self.center.y).abs();
            if drift_x > DRIFT_LIMIT || drift_y > DRIFT_LIMIT || self.ticks % RECENTER_EVERY == 0 {
                unsafe { SetCursorPos(self.center.x, self.center.y) };
                self.last = self.center;
                self.suppress = 2;
            }
        }
        self.ticks = self.ticks.wrapping_add(1);
        delta
    }
}