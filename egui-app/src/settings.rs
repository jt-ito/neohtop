use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

/// A config folder chosen by the user instead of the system one:
/// `SQUIRRELDISK_CONFIG_DIR`, or a `portable` folder next to the executable
/// (next to the AppImage file, not inside its mount).
pub fn portable_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("SQUIRRELDISK_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    let exe = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()).or_else(|| std::env::current_exe().ok())?;
    exe.parent().map(|d| d.join("portable")).filter(|d| d.is_dir())
}

pub fn config_dir() -> Option<PathBuf> {
    if let Some(d) = portable_dir() {
        return Some(d);
    }
    #[cfg(target_os = "macos")]
    {
        home_dir().map(|h| h.join("Library/Application Support/NeoHtop"))
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("NeoHtop"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join(".config")))
            .map(|c| c.join("neohtop"))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    /// "auto" (follow the system) or a language code.
    pub language: String,
    pub sound: bool,
    pub volume: f32,
    pub shader_fx: bool,
    pub rings: usize,
    /// "sunburst" (default) or "treemap".
    pub chart_style: String,
    pub watch_fs: bool,
    pub ssh_history: Vec<String>,
    pub backup_folder: Option<String>,
    pub backup_remote: Option<String>,
    /// "Scan with NeoHtop" in the file manager's menu for folders.
    pub folder_menu: bool,
    /// The `neohtop` command was set up (or tried) at first launch.
    pub cli_offered: bool,
    /// Processes tab: one row per app, which opens to its processes.
    pub group_apps: bool,
    /// Startup tab: what it was last sorted by ("name", "on" or "used").
    pub startup_sort: String,
    pub startup_reverse: bool,
    /// Windows: ask for administrator rights when the app opens.
    pub run_as_admin: bool,
    /// The processor's temperature was asked for: read it from the start.
    pub show_cpu_temp: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "Catppuccin".into(),
            language: "auto".into(),
            sound: false,
            volume: 0.6,
            shader_fx: true,
            rings: 6,
            chart_style: "sunburst".into(),
            watch_fs: true,
            ssh_history: Vec::new(),
            backup_folder: None,
            backup_remote: None,
            folder_menu: false,
            cli_offered: false,
            group_apps: true,
            startup_sort: "name".into(),
            startup_reverse: false,
            run_as_admin: false,
            show_cpu_temp: false,
        }
    }
}

impl Settings {
    fn path() -> Option<PathBuf> {
        config_dir().map(|d| d.join("settings.json"))
    }

    pub fn load() -> Settings {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }

    /// Edited by hand, a file may hold a value that makes no sense: only that
    /// one goes back to its default.
    fn parse(text: &str) -> Settings {
        let mut out = Settings::default();
        let Ok(serde_json::Value::Object(file)) = serde_json::from_str(text.trim_start_matches('\u{feff}')) else { return out };
        for (k, v) in file {
            let Ok(mut all) = serde_json::to_value(&out) else { break };
            all[k] = v;
            if let Ok(s) = serde_json::from_value(all) {
                out = s;
            }
        }
        out
    }

    pub fn save(&self) {
        if crate::scan::demo::enabled() {
            return; // demo recordings must not touch the user's settings
        }
        if let Some(p) = Self::path() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                // never leaves half a file behind
                let tmp = p.with_extension("json.tmp");
                if std::fs::write(&tmp, s).is_ok() {
                    let _ = std::fs::rename(&tmp, p);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_bad_value_does_not_lose_the_rest() {
        let s = super::Settings::parse("\u{feff}{\"theme\":\"Nord\",\"rings\":-5,\"sound\":true,\"gone\":1}");
        assert_eq!((s.theme.as_str(), s.rings, s.sound), ("Nord", 6, true));
        assert_eq!(super::Settings::parse("{{{").theme, "Catppuccin");
    }
}
