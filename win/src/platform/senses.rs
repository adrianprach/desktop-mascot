//! The time, the battery and how long the computer has been left alone. None of this is stored or leaves it.

use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Time::{
    GetTimeZoneInformation, TIME_ZONE_ID_INVALID, TIME_ZONE_INFORMATION,
};
use windows::core::PCWSTR;

use crate::core::company::{Senses, now_unix_secs};

// Windows' own names for these are in a feature of the `windows` crate that nothing else here needs.
const TIME_ZONE_ID_STANDARD: u32 = 1;
const TIME_ZONE_ID_DAYLIGHT: u32 = 2;

pub fn read_senses() -> Senses {
    let mut power = SYSTEM_POWER_STATUS::default();
    let known = unsafe { GetSystemPowerStatus(&mut power) }.is_ok();
    let percent = power.BatteryLifePercent; // 255 without a battery
    Senses {
        now: now_unix_secs(),
        away: away(),
        battery: (known && percent <= 100).then(|| i32::from(percent)),
        plugged: !known || power.ACLineStatus == 1,
        utc_offset_secs: local_utc_offset_secs(),
    }
}

/// Seconds since any key or pointer was used: only how long ago, never what.
pub(crate) fn away() -> f64 {
    rune::power::system_idle_time()
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Seconds to add to UTC for the time on the wall.
pub fn local_utc_offset_secs() -> i64 {
    let mut zone = TIME_ZONE_INFORMATION::default();
    let season = unsafe { GetTimeZoneInformation(&mut zone) };
    offset(season, zone.Bias, zone.StandardBias, zone.DaylightBias)
}

/// Windows counts the other way round, in minutes: UTC is local time plus the bias.
fn offset(season: u32, bias: i32, standard: i32, daylight: i32) -> i64 {
    let extra = match season {
        TIME_ZONE_ID_INVALID => return 0,
        TIME_ZONE_ID_STANDARD => standard,
        TIME_ZONE_ID_DAYLIGHT => daylight,
        _ => 0, // the clock never changes here
    };
    -(i64::from(bias) + i64::from(extra)) * 60
}

pub fn uses_24h_clock() -> bool {
    let mut buf = [0u16; 80];
    // No name means the user's own settings.
    let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SSHORTTIME, Some(&mut buf)) };
    let end = usize::try_from(n).unwrap_or(0).saturating_sub(1); // it counts the zero at the end
    counts_to_24(&String::from_utf16_lossy(&buf[..end]))
}

/// `H:mm` counts to 24 and `h:mm tt` to 12. Words between quotes are only decoration.
fn counts_to_24(format: &str) -> bool {
    format.split('\'').step_by(2).any(|s| s.contains('H'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_can_be_read() {
        let s = read_senses();
        assert!(s.now > 1.6e9);
        assert!(s.away >= 0.0);
        assert!(s.battery.is_none_or(|b| (0..=100).contains(&b)));
        assert!(s.utc_offset_secs.abs() <= 15 * 3600);
        let _ = uses_24h_clock();
    }

    #[test]
    fn the_offset_has_the_right_sign() {
        assert_eq!(offset(TIME_ZONE_ID_STANDARD, -60, 0, -60), 3600); // Berlin in winter
        assert_eq!(offset(TIME_ZONE_ID_DAYLIGHT, -60, 0, -60), 7200); // and in summer
        assert_eq!(offset(TIME_ZONE_ID_STANDARD, 300, 0, -60), -18_000); // New York
        assert_eq!(offset(0, -330, 0, 0), 19_800); // India, all year
        assert_eq!(offset(TIME_ZONE_ID_INVALID, -60, 0, -60), 0);
    }

    #[test]
    fn clock_formats() {
        assert!(counts_to_24("HH:mm"));
        assert!(counts_to_24("H 'h' mm"));
        assert!(!counts_to_24("h:mm tt"));
        assert!(!counts_to_24("h 'Hours' mm"));
    }
}
