use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub size: u32,
    pub enabled: bool,
    pub auto_rest: bool,
    pub bed_on_left: bool,
    pub nap: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            size: 78,
            enabled: true,
            auto_rest: true,
            bed_on_left: false,
            nap: -1.0,
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(base).join("Mona").join("settings.ini"))
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Some(file) = path() else { return s };
        let Ok(text) = fs::read_to_string(file) else {
            return s;
        };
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
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(file) = path() else { return };
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let text = format!(
            "size={}\nenabled={}\nautoRest={}\nbedOnLeft={}\nnap={}\n",
            self.size,
            self.enabled as u8,
            self.auto_rest as u8,
            self.bed_on_left as u8,
            self.nap
        );
        let _ = fs::write(file, text);
    }
}