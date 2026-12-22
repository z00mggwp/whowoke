//! Draws one line per day, half an hour per character.

use crate::event::Wake;
use crate::time;

const HALF: i64 = 1800;
const DAY: i64 = 86_400;

pub const ASLEEP: char = '\u{2591}';
pub const BY_HAND: char = '\u{25cf}';
pub const ALONE: char = '!';
const NOTHING: char = '\u{b7}';

/// `wakes` in local time. Days without any sleep are left out.
pub fn draw(wakes: &[Wake], dotted_date: bool) -> String {
    let mut days: std::collections::BTreeMap<i64, [char; 48]> = std::collections::BTreeMap::new();
    let mut put = |second: i64, mark: char| {
        let row = days.entry(second.div_euclid(DAY)).or_insert([NOTHING; 48]);
        let cell = &mut row[(second.rem_euclid(DAY) / HALF) as usize];
        // a wake must stay visible, above all one that nobody asked for
        if *cell != ALONE && (*cell != BY_HAND || mark == ALONE) {
            *cell = mark;
        }
    };
    for wake in wakes {
        if let Some(slept) = wake.slept.filter(|&slept| slept <= wake.woke) {
            // a computer that slept for a year does not need 365 lines
            let mut at = slept.max(wake.woke - 31 * DAY);
            while at < wake.woke {
                put(at, ASLEEP);
                at += HALF;
            }
        }
    }
    for wake in wakes {
        put(wake.woke, if wake.alone() { ALONE } else { BY_HAND });
    }
    let mut out = String::new();
    if days.is_empty() {
        return out;
    }
    out.push_str(&format!("{:12}{:<12}{:<12}{:<12}{}\n", "", "00", "06", "12", "18"));
    for (day, row) in &days {
        out.push_str(&format!("{:12}{}\n", time::day(day * DAY, dotted_date), row.iter().collect::<String>()));
    }
    out
}
