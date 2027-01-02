use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_GUID, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NIM_SETVERSION, NOTIFYICON_VERSION_4, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW,
    SetForegroundWindow, TrackPopupMenu, HICON, ICONINFO, MF_CHECKED, MF_SEPARATOR, MF_STRING,
    TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_CONTEXTMENU, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_NULL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_USER,
};

use super::util::{fill_wide, wide};

/// Stable GUID so Windows replaces one tray icon instead of stacking ghosts.
const TRAY_GUID: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x8c4f2a9e,
    data2: 0x7b3d,
    data3: 0x4e11,
    data4: [0x9f, 0x2a, 0x6e, 0x8b, 0x1c, 0x4d, 0x5a, 0x90],
};

/// Vista+ tray notify: `NIN_SELECT` / `NIN_KEYSELECT` (Win11 often uses these instead of mouse-up).
const NIN_SELECT: u32 = WM_USER;
const NIN_KEYSELECT: u32 = WM_USER + 1;

pub fn is_menu_activation(event: u32) -> bool {
    matches!(
        event,
        WM_LBUTTONUP
            | WM_RBUTTONUP
            | WM_LBUTTONDOWN
            | WM_RBUTTONDOWN
            | WM_CONTEXTMENU
            | NIN_SELECT
            | NIN_KEYSELECT
    )
}

pub struct MenuItem {
    pub id: u32,
    pub label: String,
    pub checked: bool,
    pub separator: bool,
}

impl MenuItem {
    pub fn new(id: u32, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            checked: false,
            separator: false,
        }
    }
    pub fn check(mut self, on: bool) -> Self {
        self.checked = on;
        self
    }
    pub fn sep() -> Self {
        Self {
            id: 0,
            label: String::new(),
            checked: false,
            separator: true,
        }
    }
}

pub struct Tray {
    hwnd: HWND,
    icon: HICON,
}

impl Tray {
    pub fn new(hwnd: HWND, callback: u32, tooltip: &str, bgra: &[u8], side: usize) -> Tray {
        let icon = icon_from_bgra(bgra, side);
        unsafe {
            let mut data = notify_data(hwnd, callback, icon, tooltip);
            // Drop stale icons from older builds (same GUID / legacy ID).
            Shell_NotifyIconW(NIM_DELETE, &data);
            data.uID = 1;
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
        Tray { hwnd, icon }
    }

    /// Shows the menu and returns the chosen command id.
    pub fn popup(&self, items: &[MenuItem]) -> u32 {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return 0;
            }
            for item in items {
                if item.separator {
                    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
                } else {
                    let flags = MF_STRING | if item.checked { MF_CHECKED } else { 0 };
                    let text = wide(&item.label);
                    AppendMenuW(menu, flags, item.id as usize, text.as_ptr());
                }
            }
            let mut point = POINT { x: 0, y: 0 };
            GetCursorPos(&mut point);
            SetForegroundWindow(self.hwnd);
            let chosen = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                point.x,
                point.y,
                0,
                self.hwnd,
                std::ptr::null(),
            );
            DestroyMenu(menu);
            PostMessageW(self.hwnd, WM_NULL, 0, 0);
            chosen as u32
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let data = notify_data(self.hwnd, 0, self.icon, "");
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        }
    }
}

fn notify_data(hwnd: HWND, callback: u32, icon: HICON, tooltip: &str) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_GUID;
    data.uCallbackMessage = callback;
    data.hIcon = icon;
    data.guidItem = TRAY_GUID;
    fill_wide(&mut data.szTip, tooltip);
    data
}

/// Builds the tray icon from an already decoded sprite frame.
fn icon_from_bgra(bgra: &[u8], side: usize) -> HICON {
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side as i32,
            biHeight: -(side as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color: HBITMAP = CreateDIBSection(
            std::ptr::null_mut(),
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        if color.is_null() || bits.is_null() {
            return std::ptr::null_mut();
        }
        let bytes = side * side * 4;
        let copy = bytes.min(bgra.len());
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, copy);

        let mask: HBITMAP = CreateBitmap(side as i32, side as i32, 1, 1, std::ptr::null());
        let mut icon_info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: color,
        };
        let icon = CreateIconIndirect(&mut icon_info);
        DeleteObject(color as HGDIOBJ);
        DeleteObject(mask as HGDIOBJ);
        icon
    }
}