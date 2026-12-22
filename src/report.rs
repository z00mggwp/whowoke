//! Sentences for people, JSON for programs.

use crate::cause::Cause;
use crate::chart;
use crate::event::Wake;
use crate::time;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Tr,
    De,
}

impl Lang {
    fn pick<'a>(self, en: &'a str, tr: &'a str, de: &'a str) -> &'a str {
        match self {
            Lang::En => en,
            Lang::Tr => tr,
            Lang::De => de,
        }
    }
}

pub fn sentence(cause: &Cause, lang: Lang) -> String {
    let name = cause.name();
    let with = |en: &str, tr: &str, de: &str| lang.pick(en, tr, de).replace("{}", name);
    match cause {
        Cause::PowerButton => with("the power button", "güç düğmesi", "die Ein/Aus-Taste"),
        Cause::SleepButton => with("the sleep button", "uyku düğmesi", "die Energiespartaste"),
        Cause::Lid => with("the lid was opened", "kapak açıldı", "der Deckel wurde geöffnet"),
        Cause::Keyboard => with("the keyboard", "klavye", "die Tastatur"),
        Cause::Mouse => with("the mouse", "fare", "die Maus"),
        Cause::Person => with("a person at the computer", "bilgisayarın başındaki biri", "jemand am Computer"),
        Cause::Charger => with("the charger was plugged in or out", "şarj aleti takıldı ya da çıkarıldı", "das Netzteil wurde angeschlossen oder abgezogen"),
        Cause::Remote => with("a remote connection", "uzak bağlantı", "eine Remoteverbindung"),
        Cause::Network(_) => with("the network adapter: {}", "ağ kartı: {}", "der Netzwerkadapter: {}"),
        Cause::Usb(_) => with("something on USB: {}", "USB'deki bir aygıt: {}", "ein USB-Gerät: {}"),
        Cause::Device(_) => with("a device: {}", "bir aygıt: {}", "ein Gerät: {}"),
        Cause::Update(_) => "Windows Update".to_string(),
        Cause::Task(_) => with("the scheduled task {}", "zamanlanmış görev {}", "die geplante Aufgabe {}"),
        Cause::Timer(_) if name.is_empty() => {
            with("a timer, its owner is not recorded", "bir zamanlayıcı, sahibi kayıtlı değil", "ein Zeitgeber, dessen Besitzer nicht aufgezeichnet wurde")
        }
        Cause::Timer(_) => with("a timer of {}", "{} programının zamanlayıcısı", "ein Zeitgeber von {}"),
        Cause::Hibernate => with("only to go on into hibernation", "yalnızca hazırda bekletmeye geçmek için", "nur zum Wechsel in den Ruhezustand"),
        Cause::Other(_) => with("Windows calls it \"{}\"", "Windows'un verdiği ad: \"{}\"", "Windows nennt es „{}“"),
        Cause::Unknown => with("Windows did not record it", "Windows nedenini kaydetmemiş", "Windows hat die Ursache nicht aufgezeichnet"),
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
                "Legen Sie die Nutzungszeit in den erweiterten Einstellungen von Windows Update fest. Wenn Sie das Aufwecken durch alle Zeitgeber unterbinden möchten, auch durch Ihre eigenen Alarme, verwenden Sie diese Befehle:",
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
                    "Entziehen Sie dieser Aufgabe die Berechtigung, den Computer aufzuwecken. Wenn er eingeschaltet ist, läuft die Aufgabe weiterhin. In PowerShell als Administrator:",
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
                "Prüfen Sie zuerst die Einstellungen des Programms. Dieser Befehl listet die derzeit aktiven Zeitgeber auf (als Administrator):",
            ),
            vec!["powercfg /waketimers".to_string()],
        ),
        Cause::Network(name) => (
            lang.pick(
                "Device Manager > this adapter > Power Management > only a magic packet may wake the computer. Or forbid it completely (as administrator):",
                "Aygıt Yöneticisi > bu kart > Güç Yönetimi > yalnızca sihirli paket uyandırabilsin. Ya da tümden kapat (yönetici olarak):",
                "Im Geräte-Manager können Sie in der Energieverwaltung dieses Adapters festlegen, dass nur ein Magic Packet den Computer aufwecken darf. Oder deaktivieren Sie das Aufwecken ganz (als Administrator):",
            ),
            vec![disable(name)],
        ),
        Cause::Mouse | Cause::Usb(_) => (
            lang.pick(
                "The first command lists what may wake the computer, the second forbids it for one of them (as administrator):",
                "İlk komut neyin uyandırabildiğini listeler, ikincisi seçtiğin aygıta bunu yasaklar (yönetici olarak):",
                "Der erste Befehl listet Geräte auf, die den Computer aufwecken dürfen. Der zweite entzieht einem Gerät diese Berechtigung (als Administrator):",
            ),
            vec!["powercfg /devicequery wake_armed".to_string(), disable("NAME")],
        ),
        Cause::Device(name) => (
            lang.pick(
                "Forbid it for this device (as administrator):",
                "Bu aygıta yasakla (yönetici olarak):",
                "Entziehen Sie diesem Gerät die Berechtigung zum Aufwecken (als Administrator):",
            ),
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
    let (hour, minute) = (lang.pick("h", "sa", "Std."), lang.pick("min", "dk", "Min."));
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} {minute}"),
        (h, 0) => format!("{h} {hour}"),
        (h, m) => format!("{h} {hour} {m} {minute}"),
    }
}

/// `wakes` in local time, oldest first.
pub fn text(wakes: &[Wake], armed: &[String], lang: Lang) -> String {
    let dotted_date = lang != Lang::En;
    let mut out = String::new();
    if wakes.is_empty() {
        out.push_str(lang.pick(
            "No wake-ups are recorded in this time. A computer that is shut down or never sleeps has none.\n",
            "Bu sürede kayıtlı uyanma yok. Kapatılan ya da hiç uyumayan bilgisayarda kayıt olmaz.\n",
            "Für diesen Zeitraum sind keine Aufwachvorgänge aufgezeichnet. Ein ausgeschalteter oder nie in den Schlafmodus versetzter Computer wacht nicht auf.\n",
        ));
    } else {
        out.push_str(&chart::draw(wakes, dotted_date));
        out.push_str(&format!(
            "\n{} {}   {} {}   {} {}\n\n",
            chart::ASLEEP,
            lang.pick("asleep", "uykuda", "im Schlafmodus"),
            chart::BY_HAND,
            lang.pick("woke up", "uyandı", "aufgewacht"),
            chart::ALONE,
            lang.pick("woke up by itself", "kendi kendine uyandı", "von selbst aufgewacht"),
        ));
        for wake in wakes {
            let slept = wake.slept.map(|slept| wake.woke - slept).filter(|&s| s >= 0);
            let after = slept.map_or(String::new(), |s| {
                let s = length(s, lang);
                match lang {
                    Lang::En => format!(" (after {s} of sleep)"),
                    Lang::Tr => format!(" ({s} uykudan sonra)"),
                    Lang::De => format!(" (nach {s} Schlaf)"),
                }
            });
            out.push_str(&format!(
                "{} {} {}  {}{after}\n",
                if wake.alone() { chart::ALONE } else { ' ' },
                time::day(wake.woke, dotted_date),
                time::clock(wake.woke),
                sentence(&wake.cause, lang),
            ));
        }
        out.push('\n');
        out.push_str(&verdict(wakes, lang));
    }
    if !armed.is_empty() {
        out.push_str(lang.pick(
            "\nThese devices may wake the computer now:\n",
            "\nŞu anda bilgisayarı uyandırabilen aygıtlar:\n",
            "\nDiese Geräte dürfen den Computer derzeit aufwecken:\n",
        ));
        for name in armed {
            out.push_str(&format!("  {name}\n"));
        }
    }
    out
}

fn verdict(wakes: &[Wake], lang: Lang) -> String {
    let alone: Vec<&Wake> = wakes.iter().filter(|wake| wake.alone()).collect();
    if alone.is_empty() {
        return lang
            .pick(
                "It never woke up by itself in this time.\n",
                "Bu sürede hiç kendi kendine uyanmadı.\n",
                "Der Computer ist in diesem Zeitraum nie von selbst aufgewacht.\n",
            )
            .to_string();
    }
    let mut groups: Vec<(&Cause, usize)> = Vec::new();
    for wake in &alone {
        match groups.iter_mut().find(|(cause, _)| **cause == wake.cause) {
            Some(group) => group.1 += 1,
            None => groups.push((&wake.cause, 1)),
        }
    }
    groups.sort_by_key(|group| std::cmp::Reverse(group.1));
    let mut out = match lang {
        Lang::En => format!("{} of {} wake-ups happened by themselves.\n", alone.len(), wakes.len()),
        Lang::Tr => format!("{} uyanmanın {} tanesi kendi kendine oldu.\n", wakes.len(), alone.len()),
        Lang::De => format!("Von selbst aufgewacht: {} von {} Mal.\n", alone.len(), wakes.len()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_empty_report_and_armed_devices() {
        let out = text(&[], &["Beispielgerät".to_string()], Lang::De);
        assert!(out.starts_with("Für diesen Zeitraum sind keine Aufwachvorgänge aufgezeichnet."));
        assert!(out.contains("Diese Geräte dürfen den Computer derzeit aufwecken:\n  Beispielgerät\n"));
    }
}
