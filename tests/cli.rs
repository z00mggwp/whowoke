use std::process::{Command, Output};

fn whowoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_whowoke")).current_dir(env!("CARGO_MANIFEST_DIR")).args(args).output().unwrap()
}

fn text(args: &[&str]) -> String {
    let out = whowoke(args);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

const WEEK: [&str; 3] = ["--file", "tests/data/week.xml", "--utc"];

#[test]
fn explains_a_week() {
    let out = text(&[&WEEK[..], &["--lang", "en"]].concat());
    for part in [
        "! 2026-12-15 03:12  Windows Update (after 4 h 32 min of sleep)",
        "  2026-12-15 07:30  the power button (after 3 h 45 min of sleep)",
        r"! 2026-12-16 02:00  the scheduled task \Backup\Nightly",
        "  2026-12-16 08:05  the keyboard",
        "! 2026-12-17 04:21  the mouse",
        "  2026-12-18 07:00  the lid was opened (after 9 h of sleep)",
        "! 2026-12-19 01:40  the network adapter: Intel(R) Ethernet Connection (7) I219-V",
        "  2026-12-19 10:00  Windows did not record it",
        "5 of 10 wake-ups happened by themselves.",
        r"2x the scheduled task \Backup\Nightly",
        r"$t = Get-ScheduledTask -TaskPath '\Backup\' -TaskName 'Nightly'",
    ] {
        assert!(out.contains(part), "missing {part:?} in\n{out}");
    }
    // the group that happened most often comes first
    assert!(out.find("2x the scheduled").unwrap() < out.find("1x Windows Update").unwrap());
    assert!(!out.contains("may wake the computer now"), "devices of this computer in a report about a file");
}

#[test]
fn draws_the_night() {
    let out = text(&[&WEEK[..], &["--lang", "en"]].concat());
    let row = out.lines().find(|line| line.starts_with("2026-12-16")).unwrap();
    let cells: Vec<char> = row.chars().skip(12).collect();
    assert_eq!(cells.len(), 48);
    let start: String = cells[..18].iter().collect();
    assert_eq!(start, "░░░░!░░░░░░░░░░░●·");
}

#[test]
fn speaks_turkish() {
    let out = text(&[&WEEK[..], &["--lang", "tr"]].concat());
    assert!(out.contains("! 15.12.2026 03:12  Windows Update (4 sa 32 dk uykudan sonra)"), "{out}");
    assert!(out.contains("10 uyanmanın 5 tanesi kendi kendine oldu."), "{out}");
}

#[test]
fn speaks_german() {
    let out = text(&[&WEEK[..], &["--lang", "de"]].concat());
    for part in [
        "! 15.12.2026 03:12  Windows Update (nach 4 Std. 32 Min. Schlaf)",
        "  15.12.2026 07:30  die Ein/Aus-Taste (nach 3 Std. 45 Min. Schlaf)",
        "Von selbst aufgewacht: 5 von 10 Mal.",
        "Entziehen Sie dieser Aufgabe die Berechtigung",
        "░ im Schlafmodus",
    ] {
        assert!(out.contains(part), "missing {part:?} in\n{out}");
    }
    let row = out.lines().find(|line| line.starts_with("16.12.2026")).unwrap();
    assert_eq!(row.chars().skip(12).count(), 48);
}

#[test]
fn german_does_not_localize_json() {
    let en = text(&[&WEEK[..], &["--json", "--lang", "en"]].concat());
    let de = text(&[&WEEK[..], &["--json", "--lang", "de"]].concat());
    assert_eq!(de, en);
}

#[test]
fn writes_json() {
    let out = text(&[&WEEK[..], &["--json"]].concat());
    assert!(out.contains(
        r#"{"woke": "2026-12-16T02:00:00", "slept": "2026-12-15T23:10:00", "cause": "task", "name": "\\Backup\\Nightly", "by_itself": true, "modern_standby": false}"#
    ), "{out}");
    assert_eq!(out.matches("\"woke\"").count(), 10);
}

#[test]
fn mistakes_get_an_answer() {
    for args in [&["--days", "0"][..], &["--days"], &["--lang", "xx"], &["--nonsense"], &["--file", "no-such-file.xml"]] {
        let out = whowoke(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("whowoke: "), "{args:?}");
    }
}

#[cfg(windows)]
#[test]
fn reads_this_computer() {
    let out = whowoke(&["--days", "30", "--lang", "en"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!out.stdout.is_empty());
}
