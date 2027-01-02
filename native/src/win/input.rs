use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

use crate::motion::geom::{Point, Rect};

pub fn cursor() -> Point {
    let mut p = POINT { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut p) == 0 {
            return Point::new(0.0, 0.0);
        }
    }
    Point::new(p.x as f64, p.y as f64)
}

/// Bit 1 left, 2 right, 4 middle.
pub fn buttons() -> u32 {
    let mut mask = 0;
    unsafe {
        if GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000 != 0 {
            mask |= 1;
        }
        if GetAsyncKeyState(VK_RBUTTON as i32) as u16 & 0x8000 != 0 {
            mask |= 2;
        }
        if GetAsyncKeyState(VK_MBUTTON as i32) as u16 & 0x8000 != 0 {
            mask |= 4;
        }
    }
    mask
}

/// Work area of the monitor under the pointer, so Luna stays off the taskbar.
pub fn work_area(at: Point) -> Rect {
    unsafe {
        let monitor = MonitorFromPoint(
            POINT {
                x: at.x as i32,
                y: at.y as i32,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if !monitor.is_null() && GetMonitorInfoW(monitor, &mut info) != 0 {
            let r = info.rcWork;
            return Rect {
                x: r.left as f64,
                y: r.top as f64,
                width: (r.right - r.left) as f64,
                height: (r.bottom - r.top) as f64,
            };
        }
        Rect {
            x: 0.0,
            y: 0.0,
            width: GetSystemMetrics(SM_CXSCREEN) as f64,
            height: GetSystemMetrics(SM_CYSCREEN) as f64,
        }
    }
}