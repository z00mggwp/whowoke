//! What the numbers and texts in the events mean.
//!
//! The numbers come from the tables inside `pots.dll` and
//! `microsoft-windows-kernel-power-events.dll` of Windows.

#[derive(Debug, Clone, PartialEq)]
pub enum Cause {
    PowerButton,
    SleepButton,
    Lid,
    Keyboard,
    Mouse,
    /// Touch, pen, touchpad, fingerprint, or a person in front of the sensor.
    Person,
    /// Something was plugged in or out at the charger.
    Charger,
    Remote,
    Network(String),
    /// A USB port or hub: the device behind it is not named by Windows.
    Usb(String),
    Device(String),
    Update(Option<String>),
    Task(String),
    /// A timer of a program or service.
    Timer(String),
    /// Woke only for a moment, to go from sleep into hibernation.
    Hibernate,
    /// A reason that has a name but no advice, such as `Policy Change`.
    Other(&'static str),
    Unknown,
}

impl Cause {
    /// One word for programs that read the JSON.
    pub fn key(&self) -> &'static str {
        match self {
            Cause::PowerButton => "power-button",
            Cause::SleepButton => "sleep-button",
            Cause::Lid => "lid",
            Cause::Keyboard => "keyboard",
            Cause::Mouse => "mouse",
            Cause::Person => "person",
            Cause::Charger => "charger",
            Cause::Remote => "remote",
            Cause::Network(_) => "network",
            Cause::Usb(_) => "usb",
            Cause::Device(_) => "device",
            Cause::Update(_) => "windows-update",
            Cause::Task(_) => "task",
            Cause::Timer(_) => "timer",
            Cause::Hibernate => "hibernate",
            Cause::Other(_) => "other",
            Cause::Unknown => "unknown",
        }
    }

    /// The name of the device, task or program, if there is one.
    pub fn name(&self) -> &str {
        match self {
            Cause::Network(name)
            | Cause::Usb(name)
            | Cause::Device(name)
            | Cause::Task(name)
            | Cause::Timer(name)
            | Cause::Update(Some(name)) => name,
            Cause::Other(name) => name,
            _ => "",
        }
    }
}

/// Event 1 of Power-Troubleshooter: sleep (S3) and hibernation.
pub fn from_sleep(kind: u32, text: &str, owner: &str, context: &str) -> Cause {
    match kind {
        1 => Cause::PowerButton,
        2 => Cause::SleepButton,
        3 => Cause::Hibernate,
        4 => Cause::Person,
        5 => device(text),
        6..=8 => timer(text, owner, context),
        _ => Cause::Unknown,
    }
}

fn device(name: &str) -> Cause {
    let lower = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    let name = name.to_string();
    if name.is_empty() {
        Cause::Unknown
    } else if has(&["keyboard", "klavye", "tastatur", "clavier", "teclado"]) {
        Cause::Keyboard
    } else if has(&["mouse", "fare", "maus", "souris", "touchpad"]) {
        Cause::Mouse
    } else if has(&["ethernet", "wi-fi", "wifi", "wireless", "network", "gbe", "lan ", "ağ bağdaştırıcı"]) {
        Cause::Network(name)
    } else if has(&["usb"]) {
        Cause::Usb(name)
    } else {
        Cause::Device(name)
    }
}

fn timer(text: &str, owner: &str, context: &str) -> Cause {
    let all = format!("{text}\n{context}");
    if let Some(task) = task(&all) {
        let lower = task.to_lowercase();
        return if lower.contains("updateorchestrator") || lower.contains("windowsupdate") {
            Cause::Update(Some(task))
        } else {
            Cause::Task(task)
        };
    }
    let program = file_name(owner).or_else(|| all.split(['\'', '"', ' ', '\n']).find_map(file_name));
    match program {
        Some(name) if ["mousocoreworker.exe", "usoclient.exe", "wuauclt.exe"].contains(&name.to_lowercase().as_str()) => {
            Cause::Update(None)
        }
        Some(name) => Cause::Timer(name),
        None => Cause::Timer(String::new()),
    }
}

/// Finds `\Microsoft\Windows\...` in "Windows will execute 'NT TASK\Microsoft\...' scheduled task".
/// The sentence is translated in other languages, `NT TASK` is not.
fn task(text: &str) -> Option<String> {
    let rest = &text[text.find("NT TASK\\")? + "NT TASK".len()..];
    let end = rest.find(['\'', '"', '\u{201d}', '\u{2019}', '\n']).unwrap_or(rest.len());
    let name = rest[..end].trim_end();
    (name.len() > 1).then(|| name.to_string())
}

fn file_name(path: &str) -> Option<String> {
    let name = path.trim().rsplit(['\\', '/']).next()?;
    (name.len() > 4 && name.to_lowercase().ends_with(".exe")).then(|| name.to_string())
}

/// Event 507 of Kernel-Power: the end of modern standby.
pub fn from_standby(reason: u32) -> Cause {
    match reason {
        1 => Cause::PowerButton,
        2 => Cause::Remote,
        5 | 28 => Cause::Charger,
        14 => Cause::SleepButton,
        15 => Cause::Lid,
        31 => Cause::Keyboard,
        32 | 33 => Cause::Mouse,
        4 | 22 | 34 | 36 | 37 | 44 | 54 => Cause::Person,
        0 => Cause::Unknown,
        n => OTHER.iter().find(|(number, _)| *number == n).map_or(Cause::Unknown, |(_, name)| Cause::Other(name)),
    }
}

const OTHER: &[(u32, &str)] = &[
    (3, "SC_MONITORPOWER"),
    (6, "User Display Burst"),
    (7, "PoSetSystemState"),
    (8, "SetThreadExecutionState"),
    (9, "Full Wake"),
    (10, "Session Unlock"),
    (11, "Screen Off Request"),
    (12, "Idle Timeout"),
    (13, "Policy Change"),
    (16, "Battery Count Change"),
    (17, "Grace Period"),
    (18, "Graphics PnP Operation"),
    (19, "Dynamic Partitioning"),
    (20, "Sleep, Hibernate, or Shutdown"),
    (21, "System Idle Timeout"),
    (23, "Thermal Standby"),
    (24, "Resume PDC"),
    (25, "Resume from Hibernate"),
    (26, "Terminal Arrival/Departure"),
    (27, "PDC Signal"),
    (29, "Transition to System Sleep State S4/S5"),
    (30, "Winrt"),
    (35, "Input Accelerometer"),
    (38, "Input Session Switch"),
    (39, "Input Initialization"),
    (40, "Windows Mobile Power Notification"),
    (41, "Windows Mobile Shell"),
    (42, "Hey Cortana"),
    (43, "Holographic Shell"),
    (45, "Directed DRIPS"),
    (46, "Monitor Dim"),
    (47, "Builtin Panel"),
    (48, "Display Required Undim"),
    (49, "Battery Count Change Suppressed"),
    (50, "Transition From Sleep"),
    (51, "Terminal Initialization"),
    (55, "Austerity Battery Drain Budget Exceeded"),
];

#[cfg(test)]
mod tests {
    use super::*;

    const REBOOT: &str = r"Windows will execute 'NT TASK\Microsoft\Windows\UpdateOrchestrator\Reboot_AC' scheduled task that requested waking the computer.";

    #[test]
    fn names_the_task_in_any_language() {
        let update = r"\Microsoft\Windows\UpdateOrchestrator\Reboot_AC".to_string();
        assert_eq!(from_sleep(6, REBOOT, "", ""), Cause::Update(Some(update)));
        let turkish = "Windows, bilgisayarın uyandırılmasını isteyen 'NT TASK\\Yedek Al' zamanlanmış görevini yürütecek.";
        assert_eq!(from_sleep(6, "", "", turkish), Cause::Task("\\Yedek Al".into()));
        assert_eq!(from_sleep(6, "NT TASK\\", "", ""), Cause::Timer(String::new()));
    }

    #[test]
    fn names_the_program_of_a_timer() {
        let owner = r"\Device\HarddiskVolume3\Program Files\Steam\steam.exe";
        assert_eq!(from_sleep(6, "", owner, ""), Cause::Timer("steam.exe".into()));
        let owner = r"\Device\HarddiskVolume3\Windows\UUS\amd64\MoUsoCoreWorker.exe";
        assert_eq!(from_sleep(6, "", owner, ""), Cause::Update(None));
        assert_eq!(from_sleep(7, "", "", ""), Cause::Timer(String::new()));
    }

    #[test]
    fn sorts_devices() {
        for (name, key) in [
            ("HID Keyboard Device", "keyboard"),
            ("HID uyumlu fare", "mouse"),
            ("Intel(R) Ethernet Connection I219-V", "network"),
            ("Realtek PCIe GbE Family Controller", "network"),
            ("USB Root Hub (USB 3.0)", "usb"),
            ("High Definition Audio Controller", "device"),
            ("", "unknown"),
        ] {
            assert_eq!(from_sleep(5, name, "", "").key(), key, "{name}");
        }
    }

    #[test]
    fn every_standby_number_is_known_once() {
        for n in (1..=51).chain([54, 55]) {
            assert_ne!(from_standby(n), Cause::Unknown, "{n}");
        }
        assert_eq!(from_standby(0), Cause::Unknown);
        assert_eq!(from_standby(4000), Cause::Unknown);
    }
}
