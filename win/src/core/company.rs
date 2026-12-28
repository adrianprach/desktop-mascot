use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::style::Look;

/// Kind of countdown the companion is keeping for you.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountdownKind {
    Timer,
    Focus,
    Rest,
}

/// Time she keeps for you: a plain timer, or focus sessions with breaks between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Countdown {
    pub kind: CountdownKind,
    pub length: f64,
    pub ends: f64,
}

impl Countdown {
    pub const FOCUS: f64 = 25.0 * 60.0;
    pub const REST: f64 = 5.0 * 60.0;

    pub fn new(kind: CountdownKind, length: f64, from: f64) -> Self {
        Self {
            kind,
            length,
            ends: from + length,
        }
    }

    /// Counted from the clock on the wall, so it stays right when the PC has been asleep.
    pub fn left(&self, now: f64) -> f64 {
        (self.ends - now).max(0.0)
    }

    /// Formats remaining seconds as `m:ss` or `h:mm:ss`, rounding up like `Company.swift`.
    pub fn words(seconds: f64) -> String {
        let s = seconds.max(0.0).ceil() as u64;
        let m = (s / 60) % 60;
        if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, m, s % 60)
        } else {
            format!("{}:{:02}", m, s % 60)
        }
    }

    /// `"10"` is ten minutes and `"1:30"` a minute and a half. Nothing over ten hours.
    pub fn read(text: &str) -> Option<f64> {
        let parts: Vec<&str> = text.trim().split(':').collect();
        if parts.is_empty() || parts.len() >= 3 {
            return None;
        }
        if !parts
            .iter()
            .all(|p| !p.is_empty() && p.len() < 5 && p.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        let n0: f64 = parts[0].parse().ok()?;
        let n1: f64 = if parts.len() == 2 {
            let v: f64 = parts[1].parse().ok()?;
            if v >= 60.0 {
                return None;
            }
            v
        } else {
            0.0
        };
        let s = n0 * 60.0 + n1;
        if s > 0.0 && s <= 36000.0 {
            Some(s)
        } else {
            None
        }
    }
}

/// Current wall-clock time as seconds since the Unix epoch.
pub fn now_unix_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// What she can tell about your day. No keys, windows or files: only the time, the battery and how long the PC has been left alone.
#[derive(Clone, Debug)]
pub struct Senses {
    pub now: f64,
    pub away: f64,
    pub battery: Option<i32>,
    pub plugged: bool,
    pub utc_offset_secs: i64,
}

impl Senses {
    fn local_secs(&self) -> i64 {
        (self.now.floor() as i64).saturating_add(self.utc_offset_secs)
    }

    pub fn local_hour(&self) -> u32 {
        (self.local_secs().rem_euclid(86_400) / 3_600) as u32
    }

    pub fn local_minute(&self) -> u32 {
        (self.local_secs().rem_euclid(3_600) / 60) as u32
    }

    pub fn day_key(&self) -> i64 {
        self.local_secs().div_euclid(86_400)
    }

    /// One night runs past midnight (23:00 through 04:59 share one `night_key`).
    pub fn night_key(&self) -> i64 {
        self.local_secs().saturating_sub(5 * 3_600).div_euclid(86_400)
    }

    pub fn late(&self) -> bool {
        let h = self.local_hour();
        h >= 23 || h < 5
    }
}

/// What she has already remarked on, so she says each thing once.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    pub last: Option<f64>,
    pub gone: bool,
    pub morning: Option<i64>,
    pub night: Option<i64>,
    pub hungry: bool,
}

/// What each character says about time and your day.
#[derive(Clone, Copy, Debug)]
pub struct Notes {
    pub timer: &'static [&'static str],
    pub ring: &'static [&'static str],
    pub focus: &'static [&'static str],
    pub rest: &'static [&'static str],
    pub again: &'static [&'static str],
    pub morning: &'static [&'static str],
    pub night: &'static [&'static str],
    pub back: &'static [&'static str],
    pub battery: &'static [&'static str],
    pub charged: &'static [&'static str],
}

impl Look {
    pub fn notes(self) -> Notes {
        match self {
            Look::Original => Notes {
                timer: &["...I'll watch the clock."],
                ring: &["...Time's up.", "It's done. ...Hey."],
                focus: &["...Let's be quiet together."],
                rest: &["...Break. Stand up a bit."],
                again: &["...Okay. Back to it."],
                morning: &["...Morning. Already?"],
                night: &["...It's late. We should sleep."],
                back: &["...Oh. You came back."],
                battery: &["...The battery's low. Like me."],
                charged: &["...Mm. Better."],
            },
            Look::Blazer => Notes {
                timer: &["Clock's running. No pressure."],
                ring: &["Ding. Time's up.", "And that's time. Heh."],
                focus: &["Heads down. I'll cover for you."],
                rest: &["Break. Coffee's calling."],
                again: &["Round two. Let's go."],
                morning: &["Morning. You look how I feel."],
                night: &["Still up? Same. Bad idea, though."],
                back: &["Heh. Knew you'd be back."],
                battery: &["Battery's running on spite. Plug it in."],
                charged: &["Ahh. Power."],
            },
            Look::Buns => Notes {
                timer: &["I'll hold the clock. You do the thing."],
                ring: &["It's done! Is it food?", "Time's up."],
                focus: &["Fine, we study. Then snacks."],
                rest: &["Snack break. Finally."],
                again: &["Aw. Back to the desk."],
                morning: &["Morning. Breakfast first."],
                night: &["It's blanket time, you know."],
                back: &["There you are. Bring snacks?"],
                battery: &["The computer's hungry too. Charger?"],
                charged: &["Yum. Electricity."],
            },
            Look::Bob => Notes {
                timer: &["Go go go! It's ticking!"],
                ring: &["TIME! Did we win?", "Ding ding ding!"],
                focus: &["Study mode! I can sit still! Watch!"],
                rest: &["Recess! Up, up, up!"],
                again: &["Back to it! Race you!"],
                morning: &["Good morning! What are we doing?!"],
                night: &["It's so late! Hehe. Bed, though."],
                back: &["You're back! You're back!"],
                battery: &["Uh-oh, low battery! Find the charger!"],
                charged: &["Full speed! Hehe!"],
            },
            Look::Ponytail => Notes {
                timer: &["I'm timing you. Precisely."],
                ring: &["Time. Pencils down.", "That's time."],
                focus: &["Sit straight. We begin now."],
                rest: &["You earned a break. Take it."],
                again: &["Break's over. Focus."],
                morning: &["Good morning. You're on time. Good."],
                night: &["Go to bed. That's an order."],
                back: &["You took your time."],
                battery: &["Your battery is low. Plan ahead."],
                charged: &["Good. Was that so hard?"],
            },
            Look::Pip => Notes {
                timer: &["The countdown to my plan begins."],
                ring: &["Time's up! All part of the plan.", "Aha! Time."],
                focus: &["Secret project time. Shh."],
                rest: &["Break! Snacks, phase one."],
                again: &["Phase two. To the desk!"],
                morning: &["Morning! I've been plotting for hours."],
                night: &["Even masterminds sleep, you know."],
                back: &["You're back! I touched nothing. Why?"],
                battery: &["Low battery. I suspect sabotage."],
                charged: &["Power! More power!"],
            },
            Look::Mira => Notes {
                timer: &["I'll time you. Impress me."],
                ring: &["Time. Did you win?", "Time's up. I was counting."],
                focus: &["We focus now. First to fidget loses."],
                rest: &["Break. You kept up. Mostly."],
                again: &["Rematch. To the desk."],
                morning: &["Good morning. I was up first."],
                night: &["Sleep. You can try to beat me tomorrow."],
                back: &["You're back. I kept your place."],
                battery: &["Low battery. Even you can fix that."],
                charged: &["See? You can be taught."],
            },
            Look::Rei => Notes {
                timer: &["I'll count. I count anyway."],
                ring: &["Time. To the second.", "That's it. Done."],
                focus: &["Focus. My favourite part."],
                rest: &["Break. Look out of a window."],
                again: &["Again. You know how."],
                morning: &["Morning. I never went to bed."],
                night: &["It's late. Take it from me."],
                back: &["You were gone a while. I noticed."],
                battery: &["Battery's low. I did the maths."],
                charged: &["Good. More hours."],
            },
            Look::Sora => Notes {
                timer: &["I'll keep time. You needn't look."],
                ring: &["Your time, as requested.", "That would be all."],
                focus: &["Let us begin. Calmly."],
                rest: &["A pause. You've earned it."],
                again: &["Shall we continue?"],
                morning: &["Good morning. You look well."],
                night: &["It is rather late. Do rest."],
                back: &["Welcome back."],
                battery: &["The battery is low. When convenient."],
                charged: &["Splendid. All is in order."],
            },
            Look::Zephyr => Notes {
                timer: &["The hourglass turns!"],
                ring: &["The hour has come!", "Time falls. Rise!"],
                focus: &["Into the shadows. We focus."],
                rest: &["Retreat! Seek snacks."],
                again: &["Once more, into the dark!"],
                morning: &["The sun. We meet again."],
                night: &["My hour. Not yours. Sleep."],
                back: &["The chosen one returns!"],
                battery: &["Its power fades. The charger!"],
                charged: &["Unlimited... well. Some power."],
            },
            Look::Kaelen => Notes {
                timer: &["Clock's ticking. Always is."],
                ring: &["Time's up, kid.", "That's the bell."],
                focus: &["Eyes down. I'll watch the door."],
                rest: &["Take five. Stretch those knees."],
                again: &["Back on the case."],
                morning: &["Morning. Allegedly."],
                night: &["Nothing good happens this late. Bed."],
                back: &["Knew you'd show."],
                battery: &["Running on fumes. Like me."],
                charged: &["Good as new. Lucky machine."],
            },
            Look::Bram => Notes {
                timer: &["I'll hold the clock. Big paws."],
                ring: &["It's time! I think.", "The clock did its thing."],
                focus: &["You do yours. I have a book."],
                rest: &["Stretch like a bear. Like this."],
                again: &["Back to our page."],
                morning: &["Morning. The dew was good today."],
                night: &["Even the owls say it's late."],
                back: &["You're back! The moss missed you."],
                battery: &["Your machine wants its honey."],
                charged: &["Mm. Full belly."],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_read_and_words() {
        assert_eq!(Countdown::read("10"), Some(600.0));
        assert_eq!(Countdown::read("1:30"), Some(90.0));
        assert_eq!(Countdown::read(" 0:45 "), Some(45.0));
        assert_eq!(Countdown::read("600"), Some(36000.0));
        assert_eq!(Countdown::read("601"), None);
        assert_eq!(Countdown::read("1:60"), None);
        assert_eq!(Countdown::read("0"), None);
        assert_eq!(Countdown::read("1:2:3"), None);
        assert_eq!(Countdown::read("abc"), None);

        assert_eq!(Countdown::words(0.0), "0:00");
        assert_eq!(Countdown::words(0.2), "0:01");
        assert_eq!(Countdown::words(90.0), "1:30");
        assert_eq!(Countdown::words(3600.0), "1:00:00");
        assert_eq!(Countdown::words(3661.0), "1:01:01");

        let c = Countdown::new(CountdownKind::Timer, 60.0, 1000.0);
        assert_eq!(c.left(1015.0), 45.0);
        assert_eq!(c.left(1100.0), 0.0);
    }

    #[test]
    fn senses_local_time_and_night_key() {
        // Day 10 at 23:30 UTC, offset 0
        let late_evening = Senses {
            now: (10 * 86_400 + 23 * 3_600 + 30 * 60) as f64,
            away: 0.0,
            battery: Some(80),
            plugged: false,
            utc_offset_secs: 0,
        };
        assert_eq!(late_evening.local_hour(), 23);
        assert_eq!(late_evening.local_minute(), 30);
        assert!(late_evening.late());

        // Day 11 at 02:15 UTC -> same night_key as Day 10 at 23:30
        let after_midnight = Senses {
            now: (11 * 86_400 + 2 * 3_600 + 15 * 60) as f64,
            away: 0.0,
            battery: None,
            plugged: true,
            utc_offset_secs: 0,
        };
        assert_eq!(after_midnight.local_hour(), 2);
        assert_eq!(after_midnight.local_minute(), 15);
        assert!(after_midnight.late());
        assert_eq!(late_evening.night_key(), after_midnight.night_key());
        assert_ne!(late_evening.day_key(), after_midnight.day_key());

        // Day 11 at 05:00 UTC -> no longer late, new night_key
        let morning = Senses {
            now: (11 * 86_400 + 5 * 3_600) as f64,
            away: 0.0,
            battery: None,
            plugged: true,
            utc_offset_secs: 0,
        };
        assert!(!morning.late());
        assert_ne!(morning.night_key(), after_midnight.night_key());

        // Offset check: 22:00 UTC with +2h offset is 00:00 local (late)
        let shifted = Senses {
            now: (10 * 86_400 + 22 * 3_600) as f64,
            away: 0.0,
            battery: None,
            plugged: false,
            utc_offset_secs: 2 * 3_600,
        };
        assert_eq!(shifted.local_hour(), 0);
        assert!(shifted.late());
    }

    #[test]
    fn all_looks_have_non_empty_notes() {
        for look in Look::ALL {
            let n = look.notes();
            assert!(!n.timer.is_empty());
            assert!(!n.ring.is_empty());
            assert!(!n.focus.is_empty());
            assert!(!n.rest.is_empty());
            assert!(!n.again.is_empty());
            assert!(!n.morning.is_empty());
            assert!(!n.night.is_empty());
            assert!(!n.back.is_empty());
            assert!(!n.battery.is_empty());
            assert!(!n.charged.is_empty());
        }
    }
}
