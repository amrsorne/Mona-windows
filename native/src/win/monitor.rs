use std::sync::Mutex;

use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};

use crate::motion::geom::{Point, Rect};

#[derive(Clone, Debug)]
pub struct DisplayMonitor {
    pub work: Rect,
    /// Full monitor bounds (includes taskbar region).
    pub bounds: Rect,
    pub label: String,
}

struct Collect(Vec<DisplayMonitor>);

unsafe extern "system" fn enum_proc(
    monitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) == 0 {
        return 1;
    }
    let collect = &mut *(data as *mut Collect);
    let w = info.rcWork;
    let b = info.rcMonitor;
    let width = b.right - b.left;
    let height = b.bottom - b.top;
    collect.0.push(DisplayMonitor {
        work: Rect {
            x: w.left as f64,
            y: w.top as f64,
            width: (w.right - w.left) as f64,
            height: (w.bottom - w.top) as f64,
        },
        bounds: Rect {
            x: b.left as f64,
            y: b.top as f64,
            width: (b.right - b.left) as f64,
            height: (b.bottom - b.top) as f64,
        },
        label: format!("Monitor {} ({width}×{height})", collect.0.len() + 1),
    });
    1
}

fn fetch_monitors() -> Vec<DisplayMonitor> {
    let mut list = Collect(Vec::new());
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(enum_proc),
            &mut list as *mut _ as LPARAM,
        );
    }
    list.0.sort_by(|a, b| {
        a.bounds
            .x
            .partial_cmp(&b.bounds.x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                a.bounds
                    .y
                    .partial_cmp(&b.bounds.y)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    for (i, m) in list.0.iter_mut().enumerate() {
        let w = m.bounds.width as i32;
        let h = m.bounds.height as i32;
        m.label = format!("Monitor {} ({w}×{h})", i + 1);
    }
    list.0
}

static MONITORS: Mutex<Option<Vec<DisplayMonitor>>> = Mutex::new(None);

pub fn monitors() -> Vec<DisplayMonitor> {
    let mut guard = MONITORS.lock().unwrap_or_else(|e| e.into_inner());
    let list = fetch_monitors();
    *guard = Some(list.clone());
    list
}

fn cached_monitors() -> Vec<DisplayMonitor> {
    let mut guard = MONITORS.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = Some(fetch_monitors());
    }
    guard.clone().unwrap_or_default()
}

fn rect_contains(r: Rect, p: Point) -> bool {
    p.x >= r.x && p.y >= r.y && p.x < r.max_x() && p.y < r.max_y()
}

/// `-1` = follow the monitor under the cursor (legacy behavior).
pub fn work_area(cursor: Point, monitor_index: i32) -> Rect {
    if monitor_index < 0 {
        return super::input::work_area(cursor);
    }
    let list = cached_monitors();
    let Some(m) = list.get(monitor_index as usize) else {
        return super::input::work_area(cursor);
    };
    m.work
}

/// When pinned to one display, Luna hides unless the cursor is on that display.
pub fn cursor_on_selected(cursor: Point, monitor_index: i32) -> bool {
    if monitor_index < 0 {
        return true;
    }
    let list = cached_monitors();
    let Some(m) = list.get(monitor_index as usize) else {
        return true;
    };
    rect_contains(m.bounds, cursor)
}

pub fn clamp_monitor_index(index: i32, count: usize) -> i32 {
    if index < 0 {
        -1
    } else if count == 0 {
        -1
    } else {
        index.min(count as i32 - 1).max(0)
    }
}