use std::io::Write;
use std::process::ExitCode;

use whowoke::event::{self, Wake};
use whowoke::report::{self, Lang};

const HELP: &str = "\
whowoke: tells what woke this computer up

  whowoke [--days N] [--json] [--lang en|tr|de]
  whowoke --file events.xml [--utc]

  --days N     how far to look back, 14 if not given
  --file F     read a file that was saved with wevtutil or the Event Viewer (XML)
  --utc        show times in UTC
  --json       for programs
  --lang L     en, tr or de; default: tr on Turkish Windows, otherwise en
  --version

It only reads. Nothing is changed, and it needs no administrator.
";

struct Options {
    days: u32,
    file: Option<String>,
    json: bool,
    utc: bool,
    lang: Option<Lang>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut options = Options { days: 14, file: None, json: false, utc: false, lang: None };
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--days" | "-d" => {
                let text = value()?;
                options.days = text.parse().ok().filter(|n| (1..=3650).contains(n)).ok_or(format!("--days: {text} is not a number from 1 to 3650"))?;
            }
            "--file" | "-f" => options.file = Some(value()?),
            "--lang" => {
                options.lang = Some(match value()?.as_str() {
                    "en" => Lang::En,
                    "tr" => Lang::Tr,
                    "de" => Lang::De,
                    other => return Err(format!("--lang: {other} is not en, tr or de")),
                })
            }
            "--json" => options.json = true,
            "--utc" => options.utc = true,
            "--help" | "-h" | "/?" => {
                print!("{HELP}");
                return Ok(None);
            }
            "--version" | "-V" => {
                println!("whowoke {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            other => return Err(format!("unknown option {other}, see --help")),
        }
    }
    Ok(Some(options))
}

#[cfg(windows)]
fn from_here(days: u32) -> Result<String, String> {
    whowoke::windows::events(days).map_err(|error| format!("cannot read the event log: {error}"))
}

#[cfg(not(windows))]
fn from_here(_: u32) -> Result<String, String> {
    Err("this is not Windows, give a saved log with --file".into())
}

#[cfg(windows)]
use whowoke::windows::{armed, local, turkish};

#[cfg(not(windows))]
fn armed() -> Vec<String> {
    Vec::new()
}
#[cfg(not(windows))]
fn local(utc: i64) -> i64 {
    utc
}
#[cfg(not(windows))]
fn turkish() -> bool {
    false
}

fn run() -> Result<(), String> {
    let Some(options) = options(std::env::args().skip(1))? else { return Ok(()) };
    let xml = match &options.file {
        Some(file) => event::decode(&std::fs::read(file).map_err(|error| format!("{file}: {error}"))?),
        None => from_here(options.days)?,
    };
    let mut wakes: Vec<Wake> = event::read(&xml);
    if !options.utc {
        event::localize(&mut wakes, local);
    }
    let lang = options.lang.unwrap_or(if turkish() { Lang::Tr } else { Lang::En });
    let out = if options.json {
        report::json(&wakes)
    } else {
        // the devices of this computer say nothing about the log of another one
        let armed = if options.file.is_some() { Vec::new() } else { armed() };
        report::text(&wakes, &armed, lang)
    };
    // a closed pipe, as with `| more`, is no reason to panic
    let _ = std::io::stdout().write_all(out.as_bytes());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("whowoke: {message}");
            ExitCode::from(2)
        }
    }
}
