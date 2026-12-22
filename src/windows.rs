//! Everything that asks Windows. Only reads, changes nothing.

use std::io;
use std::path::PathBuf;
use std::process::Command;

#[repr(C)]
#[derive(Default)]
struct FileTime {
    low: u32,
    high: u32,
}

#[repr(C)]
#[derive(Default)]
struct SystemTime {
    parts: [u16; 8],
}

#[link(name = "kernel32")]
extern "system" {
    fn FileTimeToSystemTime(from: *const FileTime, to: *mut SystemTime) -> i32;
    fn SystemTimeToFileTime(from: *const SystemTime, to: *mut FileTime) -> i32;
    fn SystemTimeToTzSpecificLocalTime(zone: *const u8, from: *const SystemTime, to: *mut SystemTime) -> i32;
    fn GetUserDefaultUILanguage() -> u16;
    fn MultiByteToWideChar(page: u32, flags: u32, from: *const u8, from_len: i32, to: *mut u16, to_len: i32) -> i32;
}

/// Seconds between 1601 and 1970.
const EPOCH: i64 = 11_644_473_600;

/// Local time with the summer time rule of that day, not of today.
pub fn local(utc: i64) -> i64 {
    let Ok(ticks) = u64::try_from((utc + EPOCH).saturating_mul(10_000_000)) else { return utc };
    let from = FileTime { low: ticks as u32, high: (ticks >> 32) as u32 };
    let (mut a, mut b, mut to) = (SystemTime::default(), SystemTime::default(), FileTime::default());
    // SAFETY: all pointers are to living values with the layout of the Windows headers
    let ok = unsafe {
        FileTimeToSystemTime(&from, &mut a) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &a, &mut b) != 0
            && SystemTimeToFileTime(&b, &mut to) != 0
    };
    if !ok {
        return utc;
    }
    ((u64::from(to.high) << 32 | u64::from(to.low)) / 10_000_000) as i64 - EPOCH
}

pub fn turkish() -> bool {
    // SAFETY: takes nothing, returns a number
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x1f }
}

/// The full path, so that a program of the same name in the current folder is not started.
fn system(program: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    PathBuf::from(root).join("System32").join(program)
}

pub fn events(days: u32) -> io::Result<String> {
    let milliseconds = u64::from(days) * 86_400_000;
    let query = format!(
        "*[System[((Provider[@Name='Microsoft-Windows-Power-Troubleshooter'] and EventID=1) or \
         (Provider[@Name='Microsoft-Windows-Kernel-Power'] and (EventID=506 or EventID=507))) and \
         TimeCreated[timediff(@SystemTime) <= {milliseconds}]]]"
    );
    let out = Command::new(system("wevtutil.exe")).args(["qe", "System", &format!("/q:{query}"), "/f:xml", "/uni:true"]).output()?;
    if !out.status.success() {
        return Err(io::Error::other(console(&out.stderr).trim().to_string()));
    }
    Ok(crate::event::decode(&out.stdout))
}

/// Devices that are allowed to wake the computer.
pub fn armed() -> Vec<String> {
    let Ok(out) = Command::new(system("powercfg.exe")).args(["/devicequery", "wake_armed"]).output() else { return Vec::new() };
    if !out.status.success() {
        return Vec::new();
    }
    let lines: Vec<String> = console(&out.stdout).lines().map(|line| line.trim().to_string()).filter(|line| !line.is_empty()).collect();
    // a single word is "NONE" in the language of Windows
    if lines.len() == 1 && !lines[0].contains(' ') {
        return Vec::new();
    }
    lines
}

/// Console programs write in the old code page of the console.
fn console(bytes: &[u8]) -> String {
    let Ok(len) = i32::try_from(bytes.len()) else { return String::new() };
    if len == 0 {
        return String::new();
    }
    let mut wide = vec![0u16; bytes.len()];
    // SAFETY: both lengths are those of the buffers, one byte never gives more than one unit
    let n = unsafe { MultiByteToWideChar(1, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), len) };
    String::from_utf16_lossy(&wide[..usize::try_from(n).unwrap_or(0)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_time_is_near_utc() {
        for utc in [0, 1_700_000_000, 1_790_000_000] {
            let away = local(utc) - utc;
            assert!(away.abs() <= 14 * 3600 && away % 900 == 0, "{away}");
        }
    }

    #[test]
    fn reads_the_real_log() {
        let text = events(3650).expect("wevtutil");
        crate::event::read(&text);
        armed();
    }
}
