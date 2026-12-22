//! Sentences for people, JSON for programs.

use crate::cause::Cause;
use crate::chart;
use crate::event::Wake;
use crate::time;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    fn pick<'a>(self, en: &'a str, tr: &'a str) -> &'a str {
        if self == Lang::Tr {
            tr
        } else {
            en
        }
    }
}

pub fn sentence(cause: &Cause, lang: Lang) -> String {
    let name = cause.name();
    let with = |en: &str, tr: &str| lang.pick(en, tr).replace("{}", name);
    match cause {
        Cause::PowerButton => with("the power button", "güç düğmesi"),
        Cause::SleepButton => with("the sleep button", "uyku düğmesi"),
        Cause::Lid => with("the lid was opened", "kapak açıldı"),
        Cause::Keyboard => with("the keyboard", "klavye"),
        Cause::Mouse => with("the mouse", "fare"),
        Cause::Person => with("a person at the computer", "bilgisayarın başındaki biri"),
        Cause::Charger => with("the charger was plugged in or out", "şarj aleti takıldı ya da çıkarıldı"),
        Cause::Remote => with("a remote connection", "uzak bağlantı"),
        Cause::Network(_) => with("the network adapter: {}", "ağ kartı: {}"),
        Cause::Usb(_) => with("something on USB: {}", "USB'deki bir aygıt: {}"),
        Cause::Device(_) => with("a device: {}", "bir aygıt: {}"),
        Cause::Update(_) => with("Windows Update", "Windows Update"),
        Cause::Task(_) => with("the scheduled task {}", "zamanlanmış görev {}"),
        Cause::Timer(_) if name.is_empty() => with("a timer, its owner is not recorded", "bir zamanlayıcı, sahibi kayıtlı değil"),
        Cause::Timer(_) => with("a timer of {}", "{} programının zamanlayıcısı"),
        Cause::Hibernate => with("only to go on into hibernation", "yalnızca hazırda bekletmeye geçmek için"),
        Cause::Other(_) => with("Windows calls it \"{}\"", "Windows'un verdiği ad: \"{}\""),
        Cause::Unknown => with("Windows did not record it", "Windows nedenini kaydetmemiş"),
    }
}

/// What to do about it. Commands stand on lines of their own.
pub fn advice(cause: &Cause, lang: Lang) -> Option<(String, Vec<String>)> {
    let timers = || {
        vec![
            "powercfg /setacvalueindex scheme_current sub_sleep rtcwake 0".to_string(),
            "powercfg /setdcvalueindex scheme_current sub_sleep rtcwake 0".to_string(),
            "powercfg /setactive scheme_current".to_string(),
        ]
    };
    let (text, commands) = match cause {
        Cause::Update(_) => (
            lang.pick(
                "Set the active hours in Settings > Windows Update > Advanced options. To stop all timers from waking the computer, your own alarms included:",
                "Ayarlar > Windows Update > Gelişmiş seçenekler bölümünden etkin saatleri ayarla. Kendi alarmların dahil bütün zamanlayıcıların uyandırmasını kapatmak için:",
            ),
            timers(),
        ),
        Cause::Task(path) => {
            let (folder, name) = path.rsplit_once('\\').unwrap_or(("", path));
            let quote = |text: &str| format!("'{}'", text.replace('\'', "''"));
            (
                lang.pick(
                    "Take the right to wake the computer away from this task. It still runs when the computer is on. In PowerShell as administrator:",
                    "Bu görevin bilgisayarı uyandırma iznini kaldır. Bilgisayar açıkken yine çalışır. Yönetici PowerShell'de:",
                ),
                vec![
                    format!("$t = Get-ScheduledTask -TaskPath {} -TaskName {}", quote(&format!("{folder}\\")), quote(name)),
                    "$t.Settings.WakeToRun = $false".to_string(),
                    "$t | Set-ScheduledTask".to_string(),
                ],
            )
        }
        Cause::Timer(_) => (
            lang.pick(
                "Look in the settings of that program first. This lists the timers that are set now (as administrator):",
                "Önce o programın ayarlarına bak. Şu anda kurulu zamanlayıcıları bu komut listeler (yönetici olarak):",
            ),
            vec!["powercfg /waketimers".to_string()],
        ),
        Cause::Network(name) => (
            lang.pick(
                "Device Manager > this adapter > Power Management > only a magic packet may wake the computer. Or forbid it completely (as administrator):",
                "Aygıt Yöneticisi > bu kart > Güç Yönetimi > yalnızca sihirli paket uyandırabilsin. Ya da tümden kapat (yönetici olarak):",
            ),
            vec![disable(name)],
        ),
        Cause::Mouse | Cause::Usb(_) => (
            lang.pick(
                "The first command lists what may wake the computer, the second forbids it for one of them (as administrator):",
                "İlk komut neyin uyandırabildiğini listeler, ikincisi seçtiğin aygıta bunu yasaklar (yönetici olarak):",
            ),
            vec!["powercfg /devicequery wake_armed".to_string(), disable("NAME")],
        ),
        Cause::Device(name) => (
            lang.pick("Forbid it for this device (as administrator):", "Bu aygıta yasakla (yönetici olarak):"),
            vec![disable(name)],
        ),
        _ => return None,
    };
    Some((text.to_string(), commands))
}

fn disable(name: &str) -> String {
    format!("powercfg /devicedisablewake \"{}\"", name.replace('"', ""))
}

fn length(seconds: i64, lang: Lang) -> String {
    let minutes = seconds / 60;
    let (hour, minute) = (lang.pick("h", "sa"), lang.pick("min", "dk"));
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} {minute}"),
        (h, 0) => format!("{h} {hour}"),
        (h, m) => format!("{h} {hour} {m} {minute}"),
    }
}

/// `wakes` in local time, oldest first.
pub fn text(wakes: &[Wake], armed: &[String], lang: Lang) -> String {
    let turkish = lang == Lang::Tr;
    let mut out = String::new();
    if wakes.is_empty() {
        out.push_str(lang.pick(
            "No wake-ups are recorded in this time. A computer that is shut down or never sleeps has none.\n",
            "Bu sürede kayıtlı uyanma yok. Kapatılan ya da hiç uyumayan bilgisayarda kayıt olmaz.\n",
        ));
    } else {
        out.push_str(&chart::draw(wakes, turkish));
        out.push_str(&format!(
            "\n{} {}   {} {}   {} {}\n\n",
            chart::ASLEEP,
            lang.pick("asleep", "uykuda"),
            chart::BY_HAND,
            lang.pick("woke up", "uyandı"),
            chart::ALONE,
            lang.pick("woke up by itself", "kendi kendine uyandı"),
        ));
        for wake in wakes {
            let slept = wake.slept.map(|slept| wake.woke - slept).filter(|&s| s >= 0);
            let after = slept.map_or(String::new(), |s| {
                let s = length(s, lang);
                if turkish {
                    format!(" ({s} uykudan sonra)")
                } else {
                    format!(" (after {s} of sleep)")
                }
            });
            out.push_str(&format!(
                "{} {} {}  {}{after}\n",
                if wake.alone() { chart::ALONE } else { ' ' },
                time::day(wake.woke, turkish),
                time::clock(wake.woke),
                sentence(&wake.cause, lang),
            ));
        }
        out.push('\n');
        out.push_str(&verdict(wakes, lang));
    }
    if !armed.is_empty() {
        out.push_str(lang.pick("\nThese devices may wake the computer now:\n", "\nŞu anda bilgisayarı uyandırabilen aygıtlar:\n"));
        for name in armed {
            out.push_str(&format!("  {name}\n"));
        }
    }
    out
}

fn verdict(wakes: &[Wake], lang: Lang) -> String {
    let alone: Vec<&Wake> = wakes.iter().filter(|wake| wake.alone()).collect();
    if alone.is_empty() {
        return lang.pick("It never woke up by itself in this time.\n", "Bu sürede hiç kendi kendine uyanmadı.\n").to_string();
    }
    let mut groups: Vec<(&Cause, usize)> = Vec::new();
    for wake in &alone {
        match groups.iter_mut().find(|(cause, _)| **cause == wake.cause) {
            Some(group) => group.1 += 1,
            None => groups.push((&wake.cause, 1)),
        }
    }
    groups.sort_by_key(|group| std::cmp::Reverse(group.1));
    let mut out = if lang == Lang::Tr {
        format!("{} uyanmanın {} tanesi kendi kendine oldu.\n", wakes.len(), alone.len())
    } else {
        format!("{} of {} wake-ups happened by themselves.\n", alone.len(), wakes.len())
    };
    for (cause, count) in groups {
        out.push_str(&format!("\n{count}x {}\n", sentence(cause, lang)));
        if let Some((text, commands)) = advice(cause, lang) {
            out.push_str(&format!("   {text}\n"));
            for command in commands {
                out.push_str(&format!("     {command}\n"));
            }
        }
    }
    out
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn stamp(seconds: i64) -> String {
    let s = seconds.rem_euclid(60);
    quoted(&format!("{}T{}:{s:02}", time::day(seconds, false), time::clock(seconds)))
}

pub fn json(wakes: &[Wake]) -> String {
    let rows: Vec<String> = wakes
        .iter()
        .map(|wake| {
            format!(
                "  {{\"woke\": {}, \"slept\": {}, \"cause\": {}, \"name\": {}, \"by_itself\": {}, \"modern_standby\": {}}}",
                stamp(wake.woke),
                wake.slept.map_or("null".to_string(), stamp),
                quoted(wake.cause.key()),
                quoted(wake.cause.name()),
                wake.alone(),
                wake.standby,
            )
        })
        .collect();
    if rows.is_empty() {
        "[]\n".to_string()
    } else {
        format!("[\n{}\n]\n", rows.join(",\n"))
    }
}
