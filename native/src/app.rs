use std::path::PathBuf;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE, WM_LBUTTONUP, WM_QUIT,
    WM_RBUTTONUP,
};

use crate::brand::{ABOUT, APP_NAME};
use crate::motion::geom::Point;
use crate::motion::pose::Pose;
use crate::motion::{Den, DesktopMotion};
use crate::settings::Settings;
use crate::sprites::sheet::Sheet;
use crate::sprites::{embedded, frame_key, FrameKey, SpriteBank};
use crate::win::canvas::Canvas;
use crate::win::clock::FrameClock;
use crate::win::input;
use crate::win::monitor;
use crate::win::tray::{MenuItem, Tray};
use crate::win::util::wide;
use crate::win::window::{self, WM_TRAY};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};

const ID_TOGGLE: u32 = 1;
const ID_BED: u32 = 2;
const ID_WAKE: u32 = 3;
const ID_AUTOREST: u32 = 4;
const ID_BEDSIDE: u32 = 5;
const ID_ABOUT: u32 = 8;
const ID_QUIT: u32 = 9;
const ID_SIZE_BASE: u32 = 10;
const ID_NAP_BASE: u32 = 20;
const ID_MONITOR_ALL: u32 = 30;
const ID_MONITOR_BASE: u32 = 31;

const SIZES: [u32; 4] = [56, 78, 100, 128];
const NAPS: [(f64, &str); 4] = [
    (-1.0, "Automatic"),
    (0.0, "Never"),
    (30.0, "After 30 seconds"),
    (120.0, "After 2 minutes"),
];

pub struct App {
    settings: Settings,
    motion: DesktopMotion,
    bank: SpriteBank,
    canvas: Option<Canvas>,
    cat: HWND,
    owner: HWND,
    tray: Tray,
    clock: FrameClock,
    last_key: Option<FrameKey>,
    last_pos: (i32, i32),
    last_buttons: u32,
    cursor_on_display: bool,
    running: bool,
}

pub fn sheets_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let base = exe.parent()?.to_path_buf();
    let candidates = [
        base.join("sheets"),
        base.join("assets").join("sheets"),
        base.join("..").join("..").join("assets").join("sheets"),
        base.join("..").join("..").join("..").join("assets").join("sheets"),
        PathBuf::from("assets").join("sheets"),
    ];
    candidates.into_iter().find(|p| p.join("idle-0.png").exists())
}

/// Icons expect straight alpha, the canvas expects premultiplied.
fn unpremultiply(bgra: &[u8]) -> Vec<u8> {
    let mut out = bgra.to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a == 0 || a == 255 {
            continue;
        }
        for c in 0..3 {
            px[c] = ((px[c] as u32 * 255 / a).min(255)) as u8;
        }
    }
    out
}

impl App {
    pub fn new(directory: Option<PathBuf>) -> Option<App> {
        let mut settings = Settings::load();
        let displays = monitor::monitors();
        settings.monitor = monitor::clamp_monitor_index(settings.monitor, displays.len());
        let icon_sheet = match embedded("sit-0") {
            Some(bytes) => Sheet::from_bytes(bytes, 32),
            None => directory
                .as_ref()
                .and_then(|dir| Sheet::load(&dir.join("sit-0.png"), 32)),
        };
        let icon = icon_sheet
            .and_then(|s| s.frames.first().cloned())
            .map(|f| unpremultiply(&f))
            .unwrap_or_else(|| vec![0u8; 32 * 32 * 4]);

        let cat = window::create_cat_window();
        let owner = window::create_owner_window();
        if cat.is_null() || owner.is_null() {
            return None;
        }
        let tray = Tray::new(owner, WM_TRAY, APP_NAME, &icon, 32);
        let size = settings.size as usize;

        let mut app = App {
            settings,
            motion: DesktopMotion::new(),
            bank: SpriteBank::new(directory, size),
            canvas: Canvas::new(size),
            cat,
            owner,
            tray,
            clock: FrameClock::new(),
            last_key: None,
            last_pos: (i32::MIN, i32::MIN),
            last_buttons: 0,
            cursor_on_display: true,
            running: true,
        };
        app.motion.set_nap(app.settings.nap);
        app.apply_visibility();
        Some(app)
    }

    fn apply_visibility(&mut self) {
        if self.settings.enabled {
            window::show(self.cat);
            window::keep_on_top(self.cat);
        } else {
            window::hide(self.cat);
        }
    }

    fn menu(&self) -> Vec<MenuItem> {
        let mut items = vec![
            MenuItem::new(
                ID_TOGGLE,
                if self.settings.enabled {
                    "Hide Luna"
                } else {
                    "Show Luna"
                },
            ),
            MenuItem::sep(),
            MenuItem::new(ID_BED, "Go to Bed"),
            MenuItem::new(ID_WAKE, "Wake Up"),
            MenuItem::sep(),
        ];
        for (i, size) in SIZES.iter().enumerate() {
            items.push(
                MenuItem::new(ID_SIZE_BASE + i as u32, format!("Size {size} px"))
                    .check(self.settings.size == *size),
            );
        }
        items.push(MenuItem::sep());
        for (i, (value, label)) in NAPS.iter().enumerate() {
            items.push(
                MenuItem::new(ID_NAP_BASE + i as u32, format!("Nap: {label}"))
                    .check((self.settings.nap - value).abs() < 0.01),
            );
        }
        items.push(MenuItem::sep());
        let displays = monitor::monitors();
        items.push(
            MenuItem::new(ID_MONITOR_ALL, "Show on: All monitors")
                .check(self.settings.monitor < 0),
        );
        for (i, display) in displays.iter().enumerate() {
            items.push(
                MenuItem::new(ID_MONITOR_BASE + i as u32, format!("Show on: {}", display.label))
                    .check(self.settings.monitor == i as i32),
            );
        }
        items.push(MenuItem::sep());
        items.push(MenuItem::new(ID_AUTOREST, "Rest in bed when tired").check(self.settings.auto_rest));
        items.push(MenuItem::new(ID_BEDSIDE, "Bed on left side").check(self.settings.bed_on_left));
        items.push(MenuItem::sep());
        items.push(MenuItem::new(ID_ABOUT, "About Luna & credits"));
        items.push(MenuItem::new(ID_QUIT, "Quit Luna"));
        items
    }

    fn show_about(&self) {
        unsafe {
            MessageBoxW(
                self.owner,
                wide(ABOUT).as_ptr(),
                wide("About Luna").as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }

    fn command(&mut self, id: u32) {
        let now = self.clock.seconds();
        match id {
            ID_TOGGLE => {
                self.settings.enabled = !self.settings.enabled;
                self.apply_visibility();
            }
            ID_BED => self.motion.rest(now),
            ID_WAKE => self.motion.recall(now),
            ID_AUTOREST => self.settings.auto_rest = !self.settings.auto_rest,
            ID_BEDSIDE => self.settings.bed_on_left = !self.settings.bed_on_left,
            ID_ABOUT => self.show_about(),
            ID_QUIT => self.running = false,
            ID_MONITOR_ALL => self.settings.monitor = -1,
            _ => {
                if id >= ID_MONITOR_BASE {
                    let idx = (id - ID_MONITOR_BASE) as usize;
                    let count = monitor::monitors().len();
                    if idx < count {
                        self.settings.monitor = idx as i32;
                        self.cursor_on_display = true;
                        self.apply_visibility();
                    } else {
                        return;
                    }
                } else
                if (ID_SIZE_BASE..ID_SIZE_BASE + SIZES.len() as u32).contains(&id) {
                    self.settings.size = SIZES[(id - ID_SIZE_BASE) as usize];
                    self.resize();
                } else if (ID_NAP_BASE..ID_NAP_BASE + NAPS.len() as u32).contains(&id) {
                    self.settings.nap = NAPS[(id - ID_NAP_BASE) as usize].0;
                    self.motion.set_nap(self.settings.nap);
                } else {
                    return;
                }
            }
        }
        self.settings.save();
    }

    fn resize(&mut self) {
        let size = self.settings.size as usize;
        self.bank.resize(size);
        self.canvas = Canvas::new(size);
        self.last_key = None;
        self.last_pos = (i32::MIN, i32::MIN);
    }

    fn pump(&mut self) {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        unsafe {
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    self.running = false;
                    return;
                }
                if msg.message == WM_TRAY {
                    let event = (msg.lParam as u32) & 0xFFFF;
                    if event == WM_RBUTTONUP || event == WM_LBUTTONUP {
                        let items = self.menu();
                        let chosen = self.tray.popup(&items);
                        if chosen != 0 {
                            self.command(chosen);
                        }
                    }
                    continue;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn tick(&mut self) {
        let now = self.clock.seconds();
        let cursor = input::cursor();
        let mask = input::buttons();
        if mask != self.last_buttons {
            if mask & 1 != 0 && self.last_buttons & 1 == 0 {
                self.motion.click(cursor, now);
            }
            if mask & 2 != 0 && self.last_buttons & 2 == 0 {
                self.motion.trigger(Pose::Right, now, 0.42);
            }
            if mask & 4 != 0 && self.last_buttons & 4 == 0 {
                self.motion.trigger(Pose::Both, now, 0.53);
            }
            self.last_buttons = mask;
        }

        let on_display = monitor::cursor_on_selected(cursor, self.settings.monitor);
        if on_display != self.cursor_on_display {
            self.cursor_on_display = on_display;
            if on_display && self.settings.enabled {
                window::show(self.cat);
                window::keep_on_top(self.cat);
            } else {
                window::hide(self.cat);
            }
        }
        if !on_display {
            return;
        }

        let screen = monitor::work_area(cursor, self.settings.monitor);
        let size = self.settings.size as f64;
        let moment = self.motion.update(
            now,
            cursor,
            screen,
            size,
            self.settings.auto_rest,
            self.settings.bed_on_left,
        );

        let center: Point = self.motion.center;
        let x = (center.x - size / 2.0).round() as i32;
        let y = (center.y - size / 2.0).round() as i32;
        let key = frame_key(&moment);

        // Nothing moved and the clip is on the same frame: skip the compositor.
        if self.last_key == Some(key) && self.last_pos == (x, y) {
            return;
        }
        self.last_key = Some(key);
        self.last_pos = (x, y);

        let alpha = if self.motion.den == Den::Asleep || self.motion.den == Den::Resting {
            212
        } else {
            255
        };
        let Some(canvas) = self.canvas.as_mut() else {
            return;
        };
        match self.bank.frame(key) {
            Some(pixels) => canvas.write(pixels),
            None => canvas.clear(),
        }
        canvas.present(self.cat, x, y, alpha);
    }

    pub fn run(&mut self) {
        let mut topmost_check = 0.0;
        while self.running {
            self.pump();
            if !self.running {
                break;
            }
            if self.settings.enabled {
                self.tick();
                let now = self.clock.seconds();
                if now - topmost_check > 2.0 {
                    topmost_check = now;
                    window::keep_on_top(self.cat);
                }
                let fps = self.motion.desired_fps().max(1) as f64;
                self.clock.wait(1.0 / fps);
            } else {
                self.clock.wait(0.25);
            }
        }
        window::destroy(self.cat);
        window::destroy(self.owner);
    }
}