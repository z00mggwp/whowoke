//! Reads the events that Windows writes when it goes to sleep and wakes up.

use crate::cause::{self, Cause};
use crate::time;

/// One sleep and what ended it.
#[derive(Debug, Clone, PartialEq)]
pub struct Wake {
    /// Seconds since 1970 in UTC, until `localize` is called.
    pub slept: Option<i64>,
    pub woke: i64,
    pub cause: Cause,
    /// Modern standby, where the computer is never fully off.
    pub standby: bool,
}

impl Wake {
    /// Nobody at the computer wanted this. Needs local time: a mouse that moves
    /// at three in the morning was more likely the cat or the desk.
    pub fn alone(&self) -> bool {
        let night = self.woke.rem_euclid(86_400) < 6 * 3600;
        match self.cause {
            Cause::Remote | Cause::Network(_) | Cause::Update(_) | Cause::Task(_) | Cause::Timer(_) => true,
            Cause::Mouse | Cause::Usb(_) | Cause::Device(_) => night,
            _ => false,
        }
    }
}

/// The text between `<Data Name="...">` and `</Data>`.
fn data(event: &str, name: &str) -> Option<String> {
    for quote in ['\'', '"'] {
        let start = format!("<Data Name={quote}{name}{quote}>");
        if let Some(at) = event.find(&start) {
            let rest = &event[at + start.len()..];
            return Some(unescape(rest[..rest.find("</Data>")?].trim()));
        }
    }
    None
}

fn tag(event: &str, name: &str) -> Option<String> {
    let at = event.find(&format!("<{name}"))?;
    let rest = &event[at..];
    let from = rest.find('>')? + 1;
    let to = rest.find(&format!("</{name}>"))?;
    rest.get(from..to).map(|text| text.trim().to_string())
}

fn attribute(event: &str, name: &str) -> Option<String> {
    for quote in ['\'', '"'] {
        let start = format!("{name}={quote}");
        if let Some(at) = event.find(&start) {
            let rest = &event[at + start.len()..];
            return Some(unescape(&rest[..rest.find(quote)?]));
        }
    }
    None
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|&end| end < 10);
        let found = end.and_then(|end| match &rest[1..end] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            code => {
                let code = code.strip_prefix('#')?;
                let number = match code.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => code.parse().ok()?,
                };
                char::from_u32(number)
            }
        });
        match (found, end) {
            (Some(c), Some(end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Splits the output of `wevtutil`, or a file saved from the Event Viewer.
pub fn read(xml: &str) -> Vec<Wake> {
    let mut events: Vec<(i64, &str)> = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<Event ").or_else(|| rest.find("<Event>")) {
        rest = &rest[at..];
        let Some(end) = rest.find("</Event>") else { break };
        let event = &rest[..end];
        if let Some(when) = attribute(event, "SystemTime").and_then(|t| time::parse(&t)) {
            events.push((when, event));
        }
        rest = &rest[end + "</Event>".len()..];
    }
    // pairs only make sense in the order in which things happened
    events.sort_by_key(|event| event.0);

    let mut wakes: Vec<Wake> = Vec::new();
    let mut standby_since = None;
    for (when, event) in events {
        let provider = attribute(event, "Provider Name").unwrap_or_default();
        let id: u32 = tag(event, "EventID").and_then(|t| t.parse().ok()).unwrap_or(0);
        let number = |name: &str| data(event, name).and_then(|t| t.parse::<u32>().ok());
        match (provider.as_str(), id) {
            ("Microsoft-Windows-Power-Troubleshooter", 1) => {
                let text = |name: &str| data(event, name).unwrap_or_default();
                wakes.push(Wake {
                    slept: data(event, "SleepTime").and_then(|t| time::parse(&t)),
                    woke: data(event, "WakeTime").and_then(|t| time::parse(&t)).unwrap_or(when),
                    cause: cause::from_sleep(
                        number("WakeSourceType").unwrap_or(0),
                        &text("WakeSourceText"),
                        &text("WakeTimerOwner"),
                        &text("WakeTimerContext"),
                    ),
                    standby: false,
                });
            }
            ("Microsoft-Windows-Kernel-Power", 506) => standby_since = Some(when),
            ("Microsoft-Windows-Kernel-Power", 507) => wakes.push(Wake {
                slept: standby_since.take(),
                woke: when,
                cause: cause::from_standby(number("Reason").unwrap_or(0)),
                standby: true,
            }),
            _ => {}
        }
    }
    wakes.sort_by_key(|wake| wake.woke);
    wakes
}

/// Windows writes UTF-16 or UTF-8, depending on who saved the file.
pub fn decode(bytes: &[u8]) -> String {
    let wide = |bytes: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes.chunks_exact(2).map(|pair| unit([pair[0], pair[1]])).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [b'<', 0, ..] => wide(bytes, u16::from_le_bytes),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Turns UTC into the clock on the wall.
pub fn localize(wakes: &mut [Wake], local: impl Fn(i64) -> i64) {
    for wake in wakes {
        wake.woke = local(wake.woke);
        wake.slept = wake.slept.map(&local);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_entities_back_into_text() {
        assert_eq!(unescape("a &amp; b &#39;c&#x27; &lt;"), "a & b 'c' <");
        assert_eq!(unescape("R&D &unknown; & &#xFFFFFFFF; é&"), "R&D &unknown; & &#xFFFFFFFF; é&");
    }

    #[test]
    fn broken_files_do_not_stop_it() {
        for text in ["", "<Event ", "<Event ></Event>", "<Event x='1'><System></Event>", "é<Event>é</Event>"] {
            assert!(read(text).is_empty(), "{text}");
        }
    }
}
