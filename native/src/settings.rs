use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub size: u32,
    pub enabled: bool,
    pub auto_rest: bool,
    pub bed_on_left: bool,
    pub nap: f64,
    /// `-1` = all monitors (follow mouse). `0..` = only show on that display.
    pub monitor: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            size: 78,
            enabled: true,
            auto_rest: true,
            bed_on_left: false,
            nap: -1.0,
            monitor: -1,
        }
    }
}

fn luna_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Luna").join("settings.ini"))
}

fn legacy_mona_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Mona").join("settings.ini"))
}

fn read_ini(text: &str, s: &mut Settings) {
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "size" => {
                if let Ok(v) = value.parse::<u32>() {
                    s.size = v.clamp(42, 128);
                }
            }
            "enabled" => s.enabled = value == "1",
            "autoRest" => s.auto_rest = value == "1",
            "bedOnLeft" => s.bed_on_left = value == "1",
            "nap" => {
                if let Ok(v) = value.parse::<f64>() {
                    s.nap = v;
                }
            }
            "monitor" => {
                if let Ok(v) = value.parse::<i32>() {
                    s.monitor = v;
                }
            }
            _ => {}
        }
    }
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        if let Some(file) = luna_path() {
            if let Ok(text) = fs::read_to_string(&file) {
                read_ini(&text, &mut s);
                return s;
            }
        }
        if let Some(legacy) = legacy_mona_path() {
            if let Ok(text) = fs::read_to_string(&legacy) {
                read_ini(&text, &mut s);
                s.save();
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(file) = luna_path() else { return };
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let text = format!(
            "size={}\nenabled={}\nautoRest={}\nbedOnLeft={}\nnap={}\nmonitor={}\n",
            self.size,
            self.enabled as u8,
            self.auto_rest as u8,
            self.bed_on_left as u8,
            self.nap,
            self.monitor
        );
        let _ = fs::write(file, text);
    }
}