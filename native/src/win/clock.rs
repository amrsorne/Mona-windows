use std::time::Instant;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
    TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MsgWaitForMultipleObjectsEx, MWMO_INPUTAVAILABLE, QS_ALLINPUT,
};

/// A high-resolution waitable timer keeps a 60 Hz loop accurate without
/// raising the global system timer resolution.
pub struct FrameClock {
    timer: HANDLE,
    start: Instant,
}

impl FrameClock {
    pub fn new() -> Self {
        let timer = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
        };
        Self {
            timer,
            start: Instant::now(),
        }
    }

    pub fn seconds(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// Sleep until the next frame while staying responsive to window messages.
    pub fn wait(&self, seconds: f64) {
        let millis = (seconds * 1000.0).clamp(1.0, 1000.0) as u32;
        unsafe {
            if !self.timer.is_null() {
                let due = -(seconds * 10_000_000.0) as i64;
                if SetWaitableTimer(self.timer, &due, 0, None, std::ptr::null(), 0) != 0 {
                    let handles = [self.timer];
                    MsgWaitForMultipleObjectsEx(
                        1,
                        handles.as_ptr(),
                        millis + 4,
                        QS_ALLINPUT,
                        MWMO_INPUTAVAILABLE,
                    );
                    return;
                }
            }
            MsgWaitForMultipleObjectsEx(
                0,
                std::ptr::null(),
                millis,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
        }
    }
}

impl Drop for FrameClock {
    fn drop(&mut self) {
        unsafe {
            if !self.timer.is_null() {
                CloseHandle(self.timer);
            }
        }
    }
}