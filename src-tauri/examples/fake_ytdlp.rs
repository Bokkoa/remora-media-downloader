//! Test double for yt-dlp (constitution section 7, research R20).
//!
//! It mimics only what Remora *believes* yt-dlp does; it cannot detect changes in the real
//! tool. The scenario comes from the `FAKE_SCENARIO` environment variable:
//!
//! | Scenario | Behaviour |
//! |---|---|
//! | `success` (default) | progress lines, one finished file, exit 0 |
//! | `playlist-one-failure` | item 1 ok, item 2 fails on stderr, item 3 ok, exit 1 |
//! | `private-video` | private-video error on stderr, exit 1 |
//! | `network-loss` | network error on stderr, exit 1 |
//! | `hang` | prints nothing and sleeps |
//! | `silent` | one progress line, then silence for `FAKE_SILENT_SECONDS` (default 3600) |
//! | `slow-output` | 50 progress lines, one every 200 ms, exit 0 |
//! | `grandchild` | starts a hanging child, writes its pid to `FAKE_PIDFILE`, then hangs |
//!
//! Tagged output lines (the format the adapter will parse):
//! `REMORA_PROGRESS<TAB>percent<TAB>speed<TAB>eta` and `REMORA_DONE<TAB>file path`.
//! The output folder is taken from a `--paths home:<folder>` argument when present.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

fn main() {
    let scenario = std::env::var("FAKE_SCENARIO").unwrap_or_else(|_| "success".to_owned());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = run(&scenario, &args);
    std::process::exit(code);
}

fn run(scenario: &str, args: &[String]) -> i32 {
    match scenario {
        "success" => {
            progress(10);
            progress(50);
            progress(100);
            done(args, "fake-video.mp4");
            0
        }
        "playlist-one-failure" => {
            progress(100);
            done(args, "item-1.mp4");
            eprintln!("ERROR: [youtube] abc123: Video unavailable");
            progress(100);
            done(args, "item-3.mp4");
            1
        }
        "private-video" => {
            eprintln!(
                "ERROR: [youtube] abc123: Private video. Sign in if you've been granted access to this video"
            );
            1
        }
        "network-loss" => {
            eprintln!(
                "ERROR: Unable to download webpage: <urlopen error [Errno 11001] getaddrinfo failed>"
            );
            1
        }
        "hang" => sleep_seconds(3600),
        "silent" => {
            progress(5);
            let seconds = std::env::var("FAKE_SILENT_SECONDS")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(3600);
            sleep_seconds(seconds)
        }
        "slow-output" => {
            for percent in 1..=50 {
                progress(percent * 2);
                std::thread::sleep(Duration::from_millis(200));
            }
            0
        }
        "grandchild" => {
            let child = std::env::current_exe().ok().and_then(|exe| {
                Command::new(exe)
                    .env("FAKE_SCENARIO", "hang")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .ok()
            });
            if let (Some(child), Ok(pidfile)) = (child, std::env::var("FAKE_PIDFILE")) {
                // The test reads this file to learn the grandchild's process id.
                let _ = std::fs::write(pidfile, child.id().to_string());
            }
            progress(1);
            sleep_seconds(3600)
        }
        other => {
            eprintln!("fake_ytdlp: unknown scenario {other}");
            2
        }
    }
}

fn progress(percent: u32) {
    let mut out = std::io::stdout();
    let _ = writeln!(
        out,
        "REMORA_PROGRESS\t{percent}\t1.0MiB/s\t00:0{}",
        9 - percent.min(90) / 10
    );
    let _ = out.flush();
}

fn done(args: &[String], file_name: &str) {
    let folder = args
        .windows(2)
        .find(|pair| pair[0] == "--paths")
        .and_then(|pair| pair[1].strip_prefix("home:").map(PathBuf::from));
    let path = match folder {
        Some(folder) => {
            let path = folder.join(file_name);
            let _ = std::fs::write(&path, b"fake media bytes");
            path
        }
        None => PathBuf::from(file_name),
    };
    let mut out = std::io::stdout();
    let _ = writeln!(out, "REMORA_DONE\t{}", path.display());
    let _ = out.flush();
}

fn sleep_seconds(seconds: u64) -> i32 {
    std::thread::sleep(Duration::from_secs(seconds));
    0
}
