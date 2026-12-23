> **Note:** This project is no longer actively developed. The code and releases stay available.

# whowoke

Your computer was asleep. At three in the morning it is on, with the fans running. `whowoke` tells you what woke it up and how to stop that.

```
> whowoke
            00          06          12          18
2026-12-14  ·············································░░░
2026-12-15  ░░░░░░!░░░░░░░░●······························░░
2026-12-16  ░░░░!░░░░░░░░░░░●··························░░░░░
2026-12-17  ░░░░!░░░!·░░░░░░░░●·························░░░░
2026-12-18  ░░░░░░░░░░░░░░●·······························░░
2026-12-19  ░░░!░░░░░░░░░░░░░░░░●···························

░ asleep   ● woke up   ! woke up by itself

! 2026-12-15 03:12  Windows Update (after 4 h 32 min of sleep)
  2026-12-15 07:30  the power button (after 3 h 45 min of sleep)
! 2026-12-16 02:00  the scheduled task \Backup\Nightly (after 2 h 50 min of sleep)
  2026-12-16 08:05  the keyboard (after 5 h 34 min of sleep)
! 2026-12-17 02:00  the scheduled task \Backup\Nightly (after 4 h 5 min of sleep)
! 2026-12-17 04:21  the mouse (after 1 h 51 min of sleep)
  2026-12-17 09:15  the power button (after 4 h 15 min of sleep)
  2026-12-18 07:00  the lid was opened (after 9 h of sleep)
! 2026-12-19 01:40  the network adapter: Intel(R) Ethernet Connection (7) I219-V (after 2 h 40 min of sleep)
  2026-12-19 10:00  Windows did not record it (after 7 h 50 min of sleep)

5 of 10 wake-ups happened by themselves.

2x the scheduled task \Backup\Nightly
   Take the right to wake the computer away from this task. It still runs when the computer is on. In PowerShell as administrator:
     $t = Get-ScheduledTask -TaskPath '\Backup\' -TaskName 'Nightly'
     $t.Settings.WakeToRun = $false
     $t | Set-ScheduledTask

1x Windows Update
   Set the active hours in Settings > Windows Update > Advanced options. To stop all timers from waking the computer, your own alarms included:
     powercfg /setacvalueindex scheme_current sub_sleep rtcwake 0
     powercfg /setdcvalueindex scheme_current sub_sleep rtcwake 0
     powercfg /setactive scheme_current

1x the mouse
   The first command lists what may wake the computer, the second forbids it for one of them (as administrator):
     powercfg /devicequery wake_armed
     powercfg /devicedisablewake "NAME"

1x the network adapter: Intel(R) Ethernet Connection (7) I219-V
   Device Manager > this adapter > Power Management > only a magic packet may wake the computer. Or forbid it completely (as administrator):
     powercfg /devicedisablewake "Intel(R) Ethernet Connection (7) I219-V"
```

This is the made-up week from `tests/data`. One file of a few hundred kilobytes for Windows 10 and 11, no installation, no administrator. It only reads the event log and changes nothing: the commands it prints are for you to run, or not.

With [Scoop](https://scoop.sh):

```
scoop bucket add z00 https://github.com/z00mggwp/scoop-bucket
scoop install z00/whowoke
```

## Use

Download `whowoke.exe` from [Releases](https://github.com/z00mggwp/whowoke/releases) and run it in a terminal.

| | |
|---|---|
| `whowoke` | the last 14 days |
| `whowoke --days 60` | further back |
| `whowoke --json` | for scripts |
| `whowoke --lang tr` | Turkish, chosen by itself on a Turkish Windows |
| `whowoke --lang de` | German text report, with dates such as `22.12.2026` |
| `whowoke --file events.xml` | the log of another computer |

To save the log of another computer:

```
wevtutil qe System /f:xml /uni:true > events.xml
```

## What it can tell

- Scheduled tasks by name, in every language of Windows
- Windows Update
- Programs that set a timer
- Network adapters, USB, mouse, keyboard, power button, lid, charger, remote connections
- Classic sleep, hibernation and modern standby (S0)

"By itself" means: a task, a timer, an update, the network or a remote connection. Mouse and USB count only between midnight and six, because in the daytime it was probably you.

## What it cannot tell

- Windows often records nothing. Then `whowoke` says so and does not guess.
- For USB, Windows names the port or hub, not the thing that is plugged in.
- In modern standby Windows records only a kind of reason, no names of programs.
- A computer that was shut down and started again did not wake up. That is another matter, often a setting of the BIOS.

## Build

```
cargo build --release
```

No dependencies. The tests also run on Linux with a made-up week in `tests/data`.

MIT
