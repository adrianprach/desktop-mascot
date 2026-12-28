use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::style::app_data_dir;

pub const SIZES: [(&str, f32); 3] = [("Small", 200.0), ("Medium", 280.0), ("Large", 380.0)];
pub const FOCUS_CHOICES: [u32; 4] = [15, 25, 45, 60];
pub const REST_CHOICES: [u32; 3] = [5, 10, 15];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PrefsFile {
    height: f32,
    chatty: bool,
    notices: bool,
    activities: bool,
    nudges: bool,
    climbs: bool,
    #[serde(rename = "focusMinutes", alias = "focus")]
    focus: u32,
    #[serde(rename = "restMinutes", alias = "rest")]
    rest: u32,
    chime: bool,
    #[serde(rename = "motions", alias = "motionsDir", alias = "motions_dir")]
    motions_dir: Option<PathBuf>,
    welcomed: bool,
}

impl Default for PrefsFile {
    fn default() -> Self {
        Self {
            height: 280.0,
            chatty: true,
            notices: true,
            activities: false,
            nudges: false,
            climbs: true,
            focus: 25,
            rest: 5,
            chime: true,
            motions_dir: None,
            welcomed: false,
        }
    }
}

/// The user's choices, kept in `settings.json`. The menu, settings window and welcome window all change them here.
#[derive(Clone, Debug)]
pub struct Preferences {
    path: PathBuf,
    pub height: f32,
    pub chatty: bool,
    pub notices: bool,
    pub activities: bool,
    pub nudges: bool,
    pub climbs: bool,
    pub focus: u32,
    pub rest: u32,
    pub chime: bool,
    pub motions_dir: Option<PathBuf>,
    pub welcomed: bool,
    /// Transient startup state read from Windows Startup settings, not persisted.
    pub login: bool,
    /// What to tell the user when Windows does not simply agree.
    pub login_note: Option<String>,
    /// Transient count of discovered dance files.
    pub dances_count: usize,
}

impl Preferences {
    pub fn load_default() -> Self {
        Self::load(&app_data_dir())
    }

    pub fn load(dir: &Path) -> Self {
        let path = dir.join("settings.json");
        let file = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<PrefsFile>(&text).ok())
            .unwrap_or_default();

        Self {
            path,
            height: if file.height > 0.0 { file.height } else { 280.0 },
            chatty: file.chatty,
            notices: file.notices,
            activities: file.activities,
            nudges: file.nudges,
            climbs: file.climbs,
            focus: file.focus.max(1),
            rest: file.rest.max(1),
            chime: file.chime,
            motions_dir: file.motions_dir,
            welcomed: file.welcomed,
            login: false,
            login_note: None,
            dances_count: 0,
        }
    }

    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let data = PrefsFile {
            height: self.height,
            chatty: self.chatty,
            notices: self.notices,
            activities: self.activities,
            nudges: self.nudges,
            climbs: self.climbs,
            focus: self.focus.max(1),
            rest: self.rest.max(1),
            chime: self.chime,
            motions_dir: self.motions_dir.clone(),
            welcomed: self.welcomed,
        };
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = std::fs::write(&self.path, json);
        }
    }

    /// Someone who already chose a character before the welcome window existed is not new.
    pub fn is_new(&self, has_saved_style: bool) -> bool {
        !self.welcomed && !has_saved_style
    }

    pub fn mark_welcomed(&mut self) {
        self.welcomed = true;
        self.save();
    }

    pub fn set_dances_dir(&mut self, dir: PathBuf) {
        self.motions_dir = Some(dir);
        self.save();
    }

    pub fn set_login_state(&mut self, on: bool, waiting: bool, err: Option<String>) {
        self.login = on;
        self.login_note = if let Some(e) = err {
            Some(format!("Windows did not allow that. {e}"))
        } else if waiting {
            Some("Allow openwaifu in Settings > Apps > Startup.".to_string())
        } else {
            None
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip_and_login_state() {
        let dir = std::env::temp_dir().join(format!(
            "openwaifu_prefs_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let mut p = Preferences::load(&dir);
        assert_eq!(p.height, 280.0);
        assert!(p.chatty);
        assert!(p.notices);
        assert!(!p.activities);
        assert!(!p.nudges);
        assert!(p.climbs);
        assert_eq!(p.focus, 25);
        assert_eq!(p.rest, 5);
        assert!(p.chime);
        assert!(p.is_new(false));
        assert!(!p.is_new(true));

        p.height = 380.0;
        p.activities = true;
        p.nudges = true;
        p.focus = 45;
        p.rest = 10;
        p.set_dances_dir(PathBuf::from("C:\\dances"));
        p.mark_welcomed();

        let reloaded = Preferences::load(&dir);
        assert_eq!(reloaded.height, 380.0);
        assert!(reloaded.activities);
        assert!(reloaded.nudges);
        assert_eq!(reloaded.focus, 45);
        assert_eq!(reloaded.rest, 10);
        assert_eq!(reloaded.motions_dir, Some(PathBuf::from("C:\\dances")));
        assert!(!reloaded.is_new(false));

        let mut p2 = reloaded;
        p2.set_login_state(true, true, None);
        assert!(p2.login);
        assert_eq!(
            p2.login_note.as_deref(),
            Some("Allow openwaifu in Settings > Apps > Startup.")
        );
        p2.set_login_state(false, false, Some("Access denied".to_string()));
        assert!(!p2.login);
        assert!(p2.login_note.as_deref().unwrap().contains("Access denied"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
