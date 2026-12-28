use std::collections::{HashMap, HashSet};

use crate::core::style::Look;

/// What an app is for, told from its executable name (or bundle ID). Nothing here sees what is inside an app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppKind {
    Music,
    Video,
    Browser,
    Work,
    Slides,
    Call,
    #[default]
    Other,
}

impl AppKind {
    const WIN_SLIDES: &'static [&'static str] = &["powerpnt", "obs64", "obs32", "obs"];
    const WIN_CALL: &'static [&'static str] = &[
        "zoom",
        "teams",
        "ms-teams",
        "discord",
        "discordptb",
        "discordcanary",
        "slack",
        "webex",
        "ciscocollabhost",
        "telegram",
        "whatsapp",
        "signal",
        "skype",
        "skypeapp",
    ];
    const WIN_WORK: &'static [&'static str] = &[
        "code",
        "code - insiders",
        "cursor",
        "devenv",
        "idea64",
        "idea",
        "clion64",
        "clion",
        "rustrover64",
        "rustrover",
        "pycharm64",
        "pycharm",
        "goland64",
        "goland",
        "webstorm64",
        "webstorm",
        "rider64",
        "rider",
        "datagrip64",
        "phpstorm64",
        "rubymine64",
        "studio64",
        "sublime_text",
        "zed",
        "windowsterminal",
        "wt",
        "powershell",
        "pwsh",
        "cmd",
        "wezterm-gui",
        "alacritty",
        "kitty",
        "winword",
        "excel",
        "onenote",
        "obsidian",
        "notion",
        "anki",
        "figma",
        "blender",
        "fl64",
        "fl",
        "resolve",
        "photoshop",
        "afterfx",
        "audition",
        "illustrator",
        "indesign",
    ];
    const WIN_BROWSER: &'static [&'static str] = &[
        "chrome",
        "msedge",
        "brave",
        "firefox",
        "zen",
        "opera",
        "vivaldi",
        "arc",
        "duckduckgo",
        "chromium",
        "waterfox",
        "librewolf",
        "floorp",
    ];
    const WIN_MUSIC: &'static [&'static str] = &[
        "spotify",
        "itunes",
        "applemusic",
        "foobar2000",
        "musicbee",
        "tidal",
        "aimp",
        "amazonmusic",
        "amazon music",
        "deezer",
        "music.ui",
    ];
    const WIN_VIDEO: &'static [&'static str] = &[
        "vlc",
        "mpv",
        "potplayermini64",
        "potplayermini",
        "mpc-hc64",
        "mpc-hc",
        "mpc-be64",
        "mpc-be",
        "netflix",
        "plex",
        "wmplayer",
        "video.ui",
        "kodi",
    ];

    const MAC_KNOWN: &'static [(AppKind, &'static [&'static str])] = &[
        (
            AppKind::Slides,
            &[
                "com.apple.iwork.keynote",
                "com.apple.keynote",
                "com.microsoft.powerpoint",
            ],
        ),
        (
            AppKind::Call,
            &[
                "us.zoom",
                "com.microsoft.teams",
                "com.microsoft.teams2",
                "com.apple.facetime",
                "com.apple.avconferenced",
                "com.cisco.webexmeetingsapp",
                "cisco-systems.spark",
                "com.hnc.discord",
                "com.tinyspeck.slackmacgap",
                "net.whatsapp.whatsapp",
                "com.skype.skype",
                "ru.keepcoder.telegram",
                "org.whispersystems.signal-desktop",
            ],
        ),
        // These would count as music or video by their category, but people make things with them.
        (
            AppKind::Work,
            &[
                "com.apple.logic10",
                "com.apple.garageband10",
                "com.ableton.live",
                "com.image-line.flstudio",
                "com.apple.finalcut",
                "com.apple.imovieapp",
                "com.blackmagic-design",
                "com.adobe",
            ],
        ),
        (
            AppKind::Work,
            &[
                "com.microsoft.word",
                "com.microsoft.excel",
                "com.microsoft.onenote.mac",
                "com.apple.iwork",
                "com.apple.pages",
                "com.apple.numbers",
                "com.apple.preview",
                "com.apple.notes",
                "net.sourceforge.skim-app.skim",
                "com.apple.dt.xcode",
                "com.microsoft.vscode",
                "com.jetbrains",
                "com.sublimetext",
                "dev.zed.zed",
                "com.apple.terminal",
                "com.googlecode.iterm2",
                "com.mitchellh.ghostty",
                "md.obsidian",
                "notion.id",
                "net.ankiweb.dtop",
            ],
        ),
        (
            AppKind::Browser,
            &[
                "com.apple.safari",
                "com.apple.webkit",
                "com.google.chrome",
                "org.chromium.chromium",
                "org.mozilla",
                "com.microsoft.edgemac",
                "company.thebrowser",
                "com.brave.browser",
                "com.operasoftware",
                "com.vivaldi.vivaldi",
                "com.duckduckgo.macos.browser",
                "app.zen-browser.zen",
                "com.kagi.kagimacos",
            ],
        ),
        (
            AppKind::Music,
            &[
                "com.apple.music",
                "com.spotify.client",
                "com.tidal.desktop",
                "com.amazon.music",
                "com.deezer.deezer-desktop",
            ],
        ),
        (
            AppKind::Video,
            &[
                "com.apple.tv",
                "com.apple.quicktimeplayerx",
                "org.videolan.vlc",
                "com.colliderli.iina",
                "io.mpv",
                "com.netflix.netflix",
                "tv.plex",
                "com.firecore.infuse",
                "com.amazon.aiv.aivapp",
            ],
        ),
    ];

    /// Classifies a Windows `.exe` name (with or without path / `.exe`, case-insensitive)
    /// or falls back to macOS bundle-ID prefix matching.
    pub fn of(id: &str) -> AppKind {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            return AppKind::Other;
        }
        let base = trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed)
            .to_ascii_lowercase();
        let stem = base.strip_suffix(".exe").unwrap_or(&base);

        if Self::WIN_SLIDES.contains(&stem) {
            return AppKind::Slides;
        }
        if Self::WIN_CALL.contains(&stem) {
            return AppKind::Call;
        }
        if Self::WIN_WORK.contains(&stem)
            || stem.starts_with("ableton live")
            || stem.contains("premiere")
        {
            return AppKind::Work;
        }
        if Self::WIN_BROWSER.contains(&stem) {
            return AppKind::Browser;
        }
        if Self::WIN_MUSIC.contains(&stem) {
            return AppKind::Music;
        }
        if Self::WIN_VIDEO.contains(&stem) {
            return AppKind::Video;
        }

        // Fallback: macOS bundle-id exact or dotted-prefix match.
        for &(kind, names) in Self::MAC_KNOWN {
            if names.iter().any(|&n| {
                base == n || (base.starts_with(n) && base.as_bytes().get(n.len()) == Some(&b'.'))
            }) {
                return kind;
            }
        }
        AppKind::Other
    }
}

/// One look at the PC: which kind of app is in front, and which kinds are making sound, using a microphone or keeping the screen awake.
#[derive(Clone, Debug, Default)]
pub struct Sight {
    pub front: AppKind,
    pub sounding: HashSet<AppKind>,
    pub microphone: HashSet<AppKind>,
    pub awake: HashSet<AppKind>,
    pub away: f64,
}

/// What you seem to be doing, the most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Activity {
    Presenting,
    Watching,
    Working,
    Music,
}

impl Activity {
    pub const ALL: [Activity; 4] = [
        Activity::Presenting,
        Activity::Watching,
        Activity::Working,
        Activity::Music,
    ];

    pub fn shows(self, s: &Sight) -> bool {
        match self {
            Activity::Presenting => {
                (s.front == AppKind::Slides && s.awake.contains(&AppKind::Slides))
                    || s.microphone.contains(&AppKind::Call)
                    || s.microphone.contains(&AppKind::Browser)
            }
            Activity::Watching => {
                !matches!(s.front, AppKind::Work | AppKind::Slides)
                    && [AppKind::Video, AppKind::Browser]
                        .iter()
                        .any(|k| s.sounding.contains(k) && s.awake.contains(k))
            }
            Activity::Working => {
                matches!(s.front, AppKind::Work | AppKind::Slides) && s.away < 300.0
            }
            Activity::Music => s.sounding.contains(&AppKind::Music),
        }
    }

    /// Seconds an activity has to go on before she believes it.
    pub fn wait(self) -> f64 {
        match self {
            Activity::Presenting => 5.0,
            Activity::Working => 180.0,
            Activity::Watching | Activity::Music => 20.0,
        }
    }

    /// Seconds without an activity before she lets it go.
    pub fn linger(self) -> f64 {
        if self == Activity::Working {
            60.0
        } else {
            20.0
        }
    }
}

/// Makes up her mind slowly, so changing apps for a moment does not send her running about.
#[derive(Clone, Debug, Default)]
pub struct Attention {
    began: HashMap<Activity, f64>,
    seen: HashMap<Activity, f64>,
    last: Option<f64>,
    pub now: HashSet<Activity>,
}

impl Attention {
    pub fn first(&self) -> Option<Activity> {
        Activity::ALL.into_iter().find(|a| self.now.contains(a))
    }

    /// `None` forgets everything, as does a gap when the PC was asleep.
    pub fn see(&mut self, sight: Option<&Sight>, time: f64) {
        let Some(sight) = sight else {
            *self = Self::default();
            return;
        };
        if let Some(last) = self.last {
            let gap = time - last;
            if !(0.0..=60.0).contains(&gap) {
                *self = Self::default();
            }
        }
        self.last = Some(time);
        for a in Activity::ALL {
            if a.shows(sight) {
                self.seen.insert(a, time);
                self.began.entry(a).or_insert(time);
            } else if let Some(&s) = self.seen.get(&a) {
                if time - s >= a.linger() {
                    self.began.remove(&a);
                    self.seen.remove(&a);
                    self.now.remove(&a);
                }
            }
            if let Some(&b) = self.began.get(&a) {
                if time - b >= a.wait() {
                    self.now.insert(a);
                }
            }
        }
    }
}

impl Look {
    /// What each character says on joining you, at most once an hour. While you present she says nothing.
    pub fn remarks(self, a: Activity) -> &'static [&'static str] {
        let (music, watching, working): (&'static [&'static str], &'static [&'static str], &'static [&'static str]) = match self {
            Look::Original => (
                &["...I like this one."],
                &["...Is it a long one?"],
                &["...I'll work here too."],
            ),
            Look::Blazer => (
                &["Good taste. Turn it up."],
                &["Movie? Scoot over."],
                &["Work, huh. I'll keep you company."],
            ),
            Look::Buns => (
                &["Mm. Cosy song."],
                &["I brought popcorn. It's mine."],
                &["I'll sit with you. Quietly."],
            ),
            Look::Bob => (
                &["Ooh! I love this one!"],
                &["Movie time! Movie time!"],
                &["Working? Me too! Me too!"],
            ),
            Look::Ponytail => (
                &["Acceptable. Good rhythm."],
                &["One film. Then back to it."],
                &["Good. I'll study as well."],
            ),
            Look::Pip => (
                &["Theme music for my plan!"],
                &["Taking notes on the villain."],
                &["I'm working too. On what? Secret."],
            ),
            Look::Mira => (
                &["Hm. You do have taste."],
                &["I already guessed the ending."],
                &["Working? I'll finish first."],
            ),
            Look::Rei => (
                &["Good bass line."],
                &["I know who did it. I'll wait."],
                &["I'll read. You work."],
            ),
            Look::Sora => (
                &["A fine choice."],
                &["Shall I dim the lights?"],
                &["I'll keep you company. Quietly."],
            ),
            Look::Zephyr => (
                &["My battle hymn!"],
                &["I root for the villain."],
                &["We toil together. In darkness."],
            ),
            Look::Kaelen => (
                &["Now that's a record."],
                &["Seen it. Go on, though."],
                &["Paperwork. I know the feeling."],
            ),
            Look::Bram => (
                &["My belly knows this one."],
                &["A story! I brought honey."],
                &["You work. I'll read by you."],
            ),
        };
        match a {
            Activity::Music => music,
            Activity::Watching => watching,
            Activity::Working => working,
            Activity::Presenting => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_exe_and_macos_bundle_classification() {
        assert_eq!(AppKind::of("chrome.exe"), AppKind::Browser);
        assert_eq!(AppKind::of("C:\\Program Files\\Mozilla Firefox\\FIREFOX.EXE"), AppKind::Browser);
        assert_eq!(AppKind::of("msedge"), AppKind::Browser);
        assert_eq!(AppKind::of("vlc.exe"), AppKind::Video);
        assert_eq!(AppKind::of("Video.UI.exe"), AppKind::Video);
        assert_eq!(AppKind::of("Spotify.exe"), AppKind::Music);
        assert_eq!(AppKind::of("Code.exe"), AppKind::Work);
        assert_eq!(AppKind::of("Code - Insiders.exe"), AppKind::Work);
        assert_eq!(AppKind::of("Ableton Live 12 Suite.exe"), AppKind::Work);
        assert_eq!(AppKind::of("Adobe Premiere Pro.exe"), AppKind::Work);
        assert_eq!(AppKind::of("POWERPNT.EXE"), AppKind::Slides);
        assert_eq!(AppKind::of("obs64.exe"), AppKind::Slides);
        assert_eq!(AppKind::of("ms-teams.exe"), AppKind::Call);
        assert_eq!(AppKind::of("Discord.exe"), AppKind::Call);
        assert_eq!(AppKind::of("notepad.exe"), AppKind::Other);
        // macOS bundle ID fallback
        assert_eq!(AppKind::of("com.google.Chrome.helper"), AppKind::Browser);
        assert_eq!(AppKind::of("com.apple.iWork.Keynote"), AppKind::Slides);
    }

    #[test]
    fn attention_hysteresis_and_priority() {
        let mut att = Attention::default();
        let mut music = Sight::default();
        music.sounding.insert(AppKind::Music);

        // Music needs 20s before it activates
        att.see(Some(&music), 0.0);
        assert_eq!(att.first(), None);
        att.see(Some(&music), 19.0);
        assert_eq!(att.first(), None);
        att.see(Some(&music), 20.0);
        assert_eq!(att.first(), Some(Activity::Music));

        // Presenting (5s wait) takes priority over Music
        let mut call_and_music = music.clone();
        call_and_music.microphone.insert(AppKind::Call);
        att.see(Some(&call_and_music), 25.0);
        assert_eq!(att.first(), Some(Activity::Music));
        att.see(Some(&call_and_music), 30.0);
        assert_eq!(att.first(), Some(Activity::Presenting));

        // Lingers for 20s after stopping
        let quiet = Sight::default();
        att.see(Some(&quiet), 45.0);
        assert_eq!(att.first(), Some(Activity::Presenting));
        att.see(Some(&quiet), 50.0);
        assert_eq!(att.first(), None);

        // Sleep gap (>60s) resets state
        att.see(Some(&music), 100.0);
        att.see(Some(&music), 120.0);
        assert_eq!(att.first(), Some(Activity::Music));
        att.see(Some(&music), 200.0);
        assert_eq!(att.first(), None);
    }

    #[test]
    fn all_looks_have_remarks() {
        for look in Look::ALL {
            assert!(!look.remarks(Activity::Music).is_empty());
            assert!(!look.remarks(Activity::Watching).is_empty());
            assert!(!look.remarks(Activity::Working).is_empty());
            assert!(look.remarks(Activity::Presenting).is_empty());
        }
    }
}
