#![windows_subsystem = "windows"]

mod app;
mod brand;
mod motion;
mod settings;
mod sprites;
mod win;

use brand::APP_NAME;
use win::util::wide;
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

fn alert(text: &str) {
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(text).as_ptr(),
            wide(APP_NAME).as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn main() {
    // Sprites are embedded in the executable; a sheets folder beside it is
    // only used when running a development build with fresh artwork.
    match app::App::new(app::sheets_dir()) {
        Some(mut app) => app.run(),
        None => alert(
            "Luna could not start.\n\n\
             She could not build her desktop window or load her sprites.",
        ),
    }
}