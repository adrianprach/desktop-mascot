use rune::{PopupItem, PopupMenu, TrayItem};

use crate::core::company::{Countdown, CountdownKind};
use crate::core::habits::Habit;
use crate::core::mascot::Mascot;
use crate::core::pose::Mode;
use crate::core::prefs::{Preferences, SIZES};
use crate::core::style::{Closet, Gender, Look, Preset, Style};

/// User-initiated actions coming from the system tray menu, context menu, or secondary windows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppAction {
    CallOver,
    PickCharacter(usize),
    Customise,
    Settings,
    OpenWelcome,
    StopDancing,
    AskMove(Mode),
    AskClimb,
    AskHabit(Habit),
    Dance(usize),
    StopCounting,
    StartTimer(u32),
    OtherTimer,
    Focus,
    ToggleNotices,
    ToggleActivities,
    ToggleNudges,
    ToggleClimbs,
    ToggleChat,
    SetSize(usize),
    Quit,
}

/// Standing and seated movements offered in the "Ask Her/Him To" submenu.
/// Matches `App.moves` in `mac/App/main.swift:120` verbatim.
pub const MOVES: [(&str, Mode); 12] = [
    ("Sit on a Chair", Mode::Chair),
    ("Sit on the Floor", Mode::Sit),
    ("Yawn", Mode::Yawn),
    ("Dance", Mode::Dance),
    ("Wave", Mode::Wave),
    ("Stretch", Mode::Stretch),
    ("Spin", Mode::Spin),
    ("Bow", Mode::Bow),
    ("Think", Mode::Think),
    ("Put Hands on Hips", Mode::Hips),
    ("Put Hands Behind Back", Mode::Behind),
    ("Do Her Own Pose", Mode::Own),
];

const ALL_MODES: [Mode; 23] = [
    Mode::Idle,
    Mode::Walk,
    Mode::Held,
    Mode::Fall,
    Mode::Wave,
    Mode::Stretch,
    Mode::Spin,
    Mode::Sulk,
    Mode::Sleep,
    Mode::Sit,
    Mode::Chair,
    Mode::Yawn,
    Mode::Dance,
    Mode::Routine,
    Mode::Bow,
    Mode::Think,
    Mode::Hips,
    Mode::Behind,
    Mode::Own,
    Mode::Habit,
    Mode::Leap,
    Mode::Hang,
    Mode::Ledge,
];

/// Preference flags read when building the tray and context menus.
#[derive(Clone, Debug, PartialEq)]
pub struct PrefsFlags {
    pub notices: bool,
    pub activities: bool,
    pub nudges: bool,
    pub climbs: bool,
    pub chatty: bool,
    pub focus_mins: u32,
    pub rest_mins: u32,
    pub height: f32,
}

impl From<&Preferences> for PrefsFlags {
    fn from(p: &Preferences) -> Self {
        Self {
            notices: p.notices,
            activities: p.activities,
            nudges: p.nudges,
            climbs: p.climbs,
            chatty: p.chatty,
            focus_mins: p.focus,
            rest_mins: p.rest,
            height: p.height,
        }
    }
}

/// Lock-free snapshot of app state used to build both the native tray menu and context menu.
#[derive(Clone, Debug)]
pub struct MenuSnapshot {
    pub style: Style,
    pub presets: Vec<Preset>,
    pub mode: Mode,
    pub seated: bool,
    pub on_chair: bool,
    pub aloft: bool,
    /// `(title, credit)` pairs for available dances.
    pub dances: Vec<(String, String)>,
    /// Active countdown kind and formatted remaining time (`Countdown::words(left)`).
    pub countdown: Option<(CountdownKind, String)>,
    pub prefs_flags: PrefsFlags,
}

impl MenuSnapshot {
    pub fn capture(
        mascot: &Mascot,
        closet: &Closet,
        prefs: &Preferences,
        dances: Vec<(String, String)>,
    ) -> Self {
        let now = (mascot.now)();
        let countdown = mascot
            .countdown
            .as_ref()
            .map(|c| (c.kind, Countdown::words(c.left(now))));
        Self {
            style: mascot.stage.style().clone(),
            presets: closet.all(),
            mode: mascot.mode,
            seated: mascot.seated,
            on_chair: mascot.on_chair,
            aloft: mascot.aloft(),
            dances,
            countdown,
            prefs_flags: PrefsFlags::from(prefs),
        }
    }
}

/// Encodes an [`AppAction`] into a unique, non-empty menu item identifier.
pub fn encode_action(a: &AppAction) -> String {
    match a {
        AppAction::CallOver => "call-over".to_string(),
        AppAction::PickCharacter(i) => format!("pick:{i}"),
        AppAction::Customise => "customise".to_string(),
        AppAction::Settings => "settings".to_string(),
        AppAction::OpenWelcome => "open-welcome".to_string(),
        AppAction::StopDancing => "stop-dancing".to_string(),
        AppAction::AskMove(m) => format!("move:{}", m.as_str()),
        AppAction::AskClimb => "climb".to_string(),
        AppAction::AskHabit(h) => format!("habit:{}", h.as_str()),
        AppAction::Dance(i) => format!("dance:{i}"),
        AppAction::StopCounting => "stop-counting".to_string(),
        AppAction::StartTimer(mins) => format!("timer:{mins}"),
        AppAction::OtherTimer => "timer-other".to_string(),
        AppAction::Focus => "focus".to_string(),
        AppAction::ToggleNotices => "toggle-notices".to_string(),
        AppAction::ToggleActivities => "toggle-activities".to_string(),
        AppAction::ToggleNudges => "toggle-nudges".to_string(),
        AppAction::ToggleClimbs => "toggle-climbs".to_string(),
        AppAction::ToggleChat => "toggle-chat".to_string(),
        AppAction::SetSize(i) => format!("size:{i}"),
        AppAction::Quit => "quit".to_string(),
    }
}

/// Decodes a menu item identifier back into an [`AppAction`].
pub fn decode_action(id: &str) -> Option<AppAction> {
    match id {
        "call-over" => Some(AppAction::CallOver),
        "customise" => Some(AppAction::Customise),
        "settings" => Some(AppAction::Settings),
        "open-welcome" => Some(AppAction::OpenWelcome),
        "stop-dancing" => Some(AppAction::StopDancing),
        "climb" => Some(AppAction::AskClimb),
        "stop-counting" => Some(AppAction::StopCounting),
        "timer-other" => Some(AppAction::OtherTimer),
        "focus" => Some(AppAction::Focus),
        "toggle-notices" => Some(AppAction::ToggleNotices),
        "toggle-activities" => Some(AppAction::ToggleActivities),
        "toggle-nudges" => Some(AppAction::ToggleNudges),
        "toggle-climbs" => Some(AppAction::ToggleClimbs),
        "toggle-chat" => Some(AppAction::ToggleChat),
        "quit" => Some(AppAction::Quit),
        _ => {
            if let Some(rest) = id.strip_prefix("pick:") {
                rest.parse::<usize>().ok().map(AppAction::PickCharacter)
            } else if let Some(rest) = id.strip_prefix("move:") {
                ALL_MODES
                    .iter()
                    .copied()
                    .find(|m| m.as_str() == rest)
                    .map(AppAction::AskMove)
            } else if let Some(rest) = id.strip_prefix("habit:") {
                Habit::ALL
                    .iter()
                    .copied()
                    .find(|h| h.as_str() == rest)
                    .map(AppAction::AskHabit)
            } else if let Some(rest) = id.strip_prefix("dance:") {
                rest.parse::<usize>().ok().map(AppAction::Dance)
            } else if let Some(rest) = id.strip_prefix("timer:") {
                rest.parse::<u32>().ok().map(AppAction::StartTimer)
            } else if let Some(rest) = id.strip_prefix("size:") {
                rest.parse::<usize>().ok().map(AppAction::SetSize)
            } else {
                None
            }
        }
    }
}

enum MenuEntry {
    Header {
        id: &'static str,
        label: String,
    },
    Action {
        id: String,
        label: String,
    },
    Check {
        id: String,
        label: String,
        checked: bool,
    },
    Submenu {
        label: String,
        entries: Vec<MenuEntry>,
    },
    Separator,
}

fn build_entries(snap: &MenuSnapshot) -> Vec<MenuEntry> {
    let words = snap.style.gender;
    let mut root = Vec::new();

    root.push(MenuEntry::Action {
        id: encode_action(&AppAction::CallOver),
        label: format!("Call {} Over", words.them_cap()),
    });

    // Character submenu with Female / Male / Companion / Outfits / Your Presets sections.
    let male_idx = Look::ALL.iter().position(|l| l.gender() == Gender::Male);
    let comp_idx = Look::ALL
        .iter()
        .position(|l| l.gender() == Gender::Companion);
    let outfits_idx = Look::ALL.len();
    let user_idx = Closet::starters().len();

    let mut cast = Vec::new();
    for (i, preset) in snap.presets.iter().enumerate() {
        if i == 0 {
            cast.push(MenuEntry::Header {
                id: "hdr:female",
                label: "Female".to_string(),
            });
        }
        if Some(i) == male_idx {
            cast.push(MenuEntry::Separator);
            cast.push(MenuEntry::Header {
                id: "hdr:male",
                label: "Male".to_string(),
            });
        }
        if Some(i) == comp_idx {
            cast.push(MenuEntry::Separator);
            cast.push(MenuEntry::Header {
                id: "hdr:companion",
                label: "Companion".to_string(),
            });
        }
        if i == outfits_idx {
            cast.push(MenuEntry::Separator);
            cast.push(MenuEntry::Header {
                id: "hdr:outfits",
                label: "Outfits".to_string(),
            });
        }
        if i == user_idx {
            cast.push(MenuEntry::Separator);
            cast.push(MenuEntry::Header {
                id: "hdr:presets",
                label: "Your Presets".to_string(),
            });
        }
        cast.push(MenuEntry::Check {
            id: encode_action(&AppAction::PickCharacter(i)),
            label: preset.name.clone(),
            checked: preset.style == snap.style,
        });
    }
    root.push(MenuEntry::Submenu {
        label: "Character".to_string(),
        entries: cast,
    });

    root.push(MenuEntry::Action {
        id: encode_action(&AppAction::Customise),
        label: "Customise…".to_string(),
    });
    root.push(MenuEntry::Action {
        id: encode_action(&AppAction::Settings),
        label: "Settings…".to_string(),
    });

    if snap.mode == Mode::Routine {
        root.push(MenuEntry::Action {
            id: encode_action(&AppAction::StopDancing),
            label: "Stop Dancing".to_string(),
        });
    }

    // "Ask Her/Him To" submenu.
    let mut moves = Vec::new();
    let seated_mode = if snap.on_chair {
        Mode::Chair
    } else {
        Mode::Sit
    };
    for &(label, mode) in &MOVES {
        if !words.does(mode) {
            continue;
        }
        let title = if snap.seated && mode == seated_mode {
            "Stand Up".to_string()
        } else if words == Gender::Companion && mode == Mode::Chair {
            "Sit on a Stump".to_string()
        } else if words == Gender::Companion && mode == Mode::Own {
            "Give a Hug".to_string()
        } else if mode == Mode::Own {
            format!("Do {} Own Pose", words.their_cap())
        } else {
            label.to_string()
        };
        moves.push(MenuEntry::Action {
            id: encode_action(&AppAction::AskMove(mode)),
            label: title,
        });
    }

    if snap.prefs_flags.climbs {
        moves.push(MenuEntry::Action {
            id: encode_action(&AppAction::AskClimb),
            label: if snap.aloft {
                "Come Down".to_string()
            } else {
                "Climb a Window".to_string()
            },
        });
    }

    let habits: Vec<MenuEntry> = Habit::ALL
        .iter()
        .copied()
        .filter(|h| h.suits(words))
        .map(|h| MenuEntry::Action {
            id: encode_action(&AppAction::AskHabit(h)),
            label: h.label(words).to_string(),
        })
        .collect();
    moves.push(MenuEntry::Submenu {
        label: "Little Habits".to_string(),
        entries: habits,
    });

    // Borrowed dances are made for people, never shown for companions.
    if words != Gender::Companion && !snap.dances.is_empty() {
        moves.push(MenuEntry::Separator);
        for (i, (title, credit)) in snap.dances.iter().enumerate() {
            moves.push(MenuEntry::Action {
                id: encode_action(&AppAction::Dance(i)),
                label: format!("{title} ({credit})"),
            });
        }
    }

    root.push(MenuEntry::Submenu {
        label: format!("Ask {} To", words.them_cap()),
        entries: moves,
    });

    // Timer / Focus Sessions submenu.
    let mut clock = Vec::new();
    let timer_title = match &snap.countdown {
        Some((kind, left)) => {
            let kind_label = match kind {
                CountdownKind::Timer => "Timer",
                CountdownKind::Focus => "Focus",
                CountdownKind::Rest => "Break",
            };
            clock.push(MenuEntry::Header {
                id: "info:countdown",
                label: format!("{kind_label}: {left} left"),
            });
            clock.push(MenuEntry::Action {
                id: encode_action(&AppAction::StopCounting),
                label: if *kind == CountdownKind::Timer {
                    "Stop Timer".to_string()
                } else {
                    "Stop Focus Sessions".to_string()
                },
            });
            clock.push(MenuEntry::Separator);
            if *kind == CountdownKind::Timer {
                "Timer"
            } else {
                "Focus Sessions"
            }
        }
        None => "Timer",
    };

    for n in [5u32, 15, 25] {
        clock.push(MenuEntry::Action {
            id: encode_action(&AppAction::StartTimer(n)),
            label: format!("{n} Minutes"),
        });
    }
    clock.push(MenuEntry::Action {
        id: encode_action(&AppAction::OtherTimer),
        label: "Other…".to_string(),
    });
    clock.push(MenuEntry::Separator);
    clock.push(MenuEntry::Action {
        id: encode_action(&AppAction::Focus),
        label: format!(
            "Focus Sessions ({} Minutes, Then a {} Minute Break)",
            snap.prefs_flags.focus_mins, snap.prefs_flags.rest_mins
        ),
    });

    root.push(MenuEntry::Submenu {
        label: timer_title.to_string(),
        entries: clock,
    });

    // Quick toggles.
    root.push(MenuEntry::Check {
        id: encode_action(&AppAction::ToggleNotices),
        label: "Notice My Day".to_string(),
        checked: snap.prefs_flags.notices,
    });
    root.push(MenuEntry::Check {
        id: encode_action(&AppAction::ToggleActivities),
        label: "Join In with What I'm Doing".to_string(),
        checked: snap.prefs_flags.activities,
    });
    root.push(MenuEntry::Check {
        id: encode_action(&AppAction::ToggleNudges),
        label: "Nudge Me Off Social Media".to_string(),
        checked: snap.prefs_flags.nudges,
    });
    root.push(MenuEntry::Check {
        id: encode_action(&AppAction::ToggleClimbs),
        label: "Climb on Windows".to_string(),
        checked: snap.prefs_flags.climbs,
    });
    root.push(MenuEntry::Check {
        id: encode_action(&AppAction::ToggleChat),
        label: "Speech Bubbles".to_string(),
        checked: snap.prefs_flags.chatty,
    });

    root.push(MenuEntry::Separator);

    for (i, &(name, height)) in SIZES.iter().enumerate() {
        root.push(MenuEntry::Check {
            id: encode_action(&AppAction::SetSize(i)),
            label: name.to_string(),
            checked: (snap.prefs_flags.height - height).abs() < 0.5,
        });
    }

    root.push(MenuEntry::Separator);
    root.push(MenuEntry::Action {
        id: encode_action(&AppAction::Quit),
        label: "Quit openwaifu".to_string(),
    });

    root
}

fn to_tray_items(entries: Vec<MenuEntry>) -> Vec<TrayItem> {
    entries
        .into_iter()
        .map(|e| match e {
            MenuEntry::Header { id, label } => TrayItem::action(id, label).enabled(false),
            MenuEntry::Action { id, label } => TrayItem::action(id, label),
            MenuEntry::Check { id, label, checked } => TrayItem::check(id, label, checked),
            MenuEntry::Submenu { label, entries } => {
                TrayItem::submenu(label, to_tray_items(entries))
            }
            MenuEntry::Separator => TrayItem::Separator,
        })
        .collect()
}

fn to_popup_menu(entries: Vec<MenuEntry>) -> PopupMenu {
    let mut menu = PopupMenu::new();
    for entry in entries {
        menu = match entry {
            MenuEntry::Header { id, label } => menu.item(PopupItem::new(id, label).enabled(false)),
            MenuEntry::Action { id, label } => menu.item(PopupItem::new(id, label)),
            MenuEntry::Check { id, label, checked } => {
                menu.item(PopupItem::new(id, label).checked(checked))
            }
            MenuEntry::Submenu { label, entries } => menu.submenu(label, to_popup_menu(entries)),
            MenuEntry::Separator => menu.separator(),
        };
    }
    menu
}

/// Builds the native system tray menu matching `mac/App/main.swift:62-115`.
pub fn build_tray_menu(snap: &MenuSnapshot) -> Vec<TrayItem> {
    to_tray_items(build_entries(snap))
}

/// Builds the native right-click context menu matching `mac/App/main.swift:62-115`.
pub fn build_popup_menu(snap: &MenuSnapshot) -> PopupMenu {
    to_popup_menu(build_entries(snap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::PopupEntry;

    fn sample_snapshot(look: Look) -> MenuSnapshot {
        MenuSnapshot {
            style: look.style(),
            presets: Closet::starters(),
            mode: Mode::Idle,
            seated: false,
            on_chair: false,
            aloft: false,
            dances: vec![
                ("UNDEAD".to_string(), "motion by Taro²".to_string()),
                ("Pocky Dance".to_string(), "motion by tktk".to_string()),
            ],
            countdown: None,
            prefs_flags: PrefsFlags {
                notices: true,
                activities: false,
                nudges: false,
                climbs: true,
                chatty: true,
                focus_mins: 25,
                rest_mins: 5,
                height: 280.0,
            },
        }
    }

    #[test]
    fn action_encode_decode_round_trips() {
        let mut actions = vec![
            AppAction::CallOver,
            AppAction::PickCharacter(0),
            AppAction::PickCharacter(24),
            AppAction::Customise,
            AppAction::Settings,
            AppAction::OpenWelcome,
            AppAction::StopDancing,
            AppAction::AskClimb,
            AppAction::Dance(0),
            AppAction::Dance(7),
            AppAction::StopCounting,
            AppAction::StartTimer(5),
            AppAction::StartTimer(25),
            AppAction::OtherTimer,
            AppAction::Focus,
            AppAction::ToggleNotices,
            AppAction::ToggleActivities,
            AppAction::ToggleNudges,
            AppAction::ToggleClimbs,
            AppAction::ToggleChat,
            AppAction::SetSize(0),
            AppAction::SetSize(2),
            AppAction::Quit,
        ];
        for &(_, mode) in &MOVES {
            actions.push(AppAction::AskMove(mode));
        }
        for &habit in &Habit::ALL {
            actions.push(AppAction::AskHabit(habit));
        }
        for action in &actions {
            let encoded = encode_action(action);
            assert!(!encoded.is_empty());
            assert_eq!(decode_action(&encoded).as_ref(), Some(action));
        }
        assert_eq!(decode_action("hdr:female"), None);
        assert_eq!(decode_action("info:countdown"), None);
        assert_eq!(decode_action("unknown"), None);
    }

    #[test]
    fn companion_menu_hides_dances_and_renames_chair_and_own() {
        let snap = sample_snapshot(Look::Bram);
        let popup = build_popup_menu(&snap);

        // Pronouns use "Him" for companion.
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::CallOver))
                .map(|i| i.title()),
            Some("Call Him Over")
        );
        // Chair -> "Sit on a Stump", Own -> "Give a Hug".
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Chair)))
                .map(|i| i.title()),
            Some("Sit on a Stump")
        );
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Own)))
                .map(|i| i.title()),
            Some("Give a Hug")
        );
        // Companion hides Think / Hips / Behind and borrowed dances.
        assert!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Think)))
                .is_none()
        );
        assert!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Hips)))
                .is_none()
        );
        assert!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Behind)))
                .is_none()
        );
        assert!(popup.find(&encode_action(&AppAction::Dance(0))).is_none());

        // Compare with a person (Noa): dances are shown and own pose says "Her".
        let noa_popup = build_popup_menu(&sample_snapshot(Look::Original));
        assert!(
            noa_popup
                .find(&encode_action(&AppAction::Dance(0)))
                .is_some()
        );
        assert_eq!(
            noa_popup
                .find(&encode_action(&AppAction::AskMove(Mode::Own)))
                .map(|i| i.title()),
            Some("Do Her Own Pose")
        );
    }

    #[test]
    fn countdown_switches_timer_and_focus_labels() {
        let mut snap = sample_snapshot(Look::Original);

        // Plain timer.
        snap.countdown = Some((CountdownKind::Timer, "4:59".to_string()));
        let popup = build_popup_menu(&snap);
        let has_timer_sub = popup
            .entries()
            .iter()
            .any(|e| matches!(e, PopupEntry::Submenu { title, .. } if title == "Timer"));
        assert!(has_timer_sub);
        assert_eq!(
            popup.find("info:countdown").map(|i| i.title()),
            Some("Timer: 4:59 left")
        );
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::StopCounting))
                .map(|i| i.title()),
            Some("Stop Timer")
        );

        // Focus session.
        snap.countdown = Some((CountdownKind::Focus, "24:30".to_string()));
        let popup = build_popup_menu(&snap);
        let has_focus_sub = popup
            .entries()
            .iter()
            .any(|e| matches!(e, PopupEntry::Submenu { title, .. } if title == "Focus Sessions"));
        assert!(has_focus_sub);
        assert_eq!(
            popup.find("info:countdown").map(|i| i.title()),
            Some("Focus: 24:30 left")
        );
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::StopCounting))
                .map(|i| i.title()),
            Some("Stop Focus Sessions")
        );

        // Break.
        snap.countdown = Some((CountdownKind::Rest, "5:00".to_string()));
        let tray_items = build_tray_menu(&snap);
        let has_focus_tray = tray_items.iter().any(
            |item| matches!(item, TrayItem::Submenu { label, .. } if label == "Focus Sessions"),
        );
        assert!(has_focus_tray);
    }

    #[test]
    fn seated_and_aloft_titles_update() {
        let mut snap = sample_snapshot(Look::Rei);
        snap.seated = true;
        snap.on_chair = true;
        snap.aloft = true;
        snap.mode = Mode::Routine;
        let popup = build_popup_menu(&snap);
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Chair)))
                .map(|i| i.title()),
            Some("Stand Up")
        );
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::AskClimb))
                .map(|i| i.title()),
            Some("Come Down")
        );
        assert!(
            popup
                .find(&encode_action(&AppAction::StopDancing))
                .is_some()
        );
        assert_eq!(
            popup
                .find(&encode_action(&AppAction::AskMove(Mode::Own)))
                .map(|i| i.title()),
            Some("Do His Own Pose")
        );
    }
}
