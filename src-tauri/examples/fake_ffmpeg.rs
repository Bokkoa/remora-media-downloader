//! Test double for ffmpeg (constitution section 7, research R20).
//!
//! Scenario from `FAKE_SCENARIO`: `success` (default), `fail`, `slow`.
//! - Reading tags (`-f ffmetadata -`) prints a small ffmetadata block.
//! - Anything else copies the `-i` input to the last argument (the output file).

use std::time::Duration;

fn main() {
    let scenario = std::env::var("FAKE_SCENARIO").unwrap_or_else(|_| "success".to_owned());
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match scenario.as_str() {
        "success" => succeed(&args),
        "fail" => {
            eprintln!("Error: fake ffmpeg failure");
            1
        }
        "slow" => {
            std::thread::sleep(Duration::from_secs(3600));
            0
        }
        other => {
            eprintln!("fake_ffmpeg: unknown scenario {other}");
            2
        }
    };
    std::process::exit(code);
}

fn succeed(args: &[String]) -> i32 {
    if args
        .windows(2)
        .any(|pair| pair[0] == "-f" && pair[1] == "ffmetadata")
    {
        println!(";FFMETADATA1\ntitle=Fake title\nartist=Fake artist");
        return 0;
    }
    let input = args
        .windows(2)
        .find(|pair| pair[0] == "-i")
        .map(|pair| pair[1].clone());
    match (input, args.last()) {
        (Some(input), Some(output)) if std::fs::copy(&input, output).is_ok() => 0,
        _ => {
            eprintln!("Error: fake ffmpeg could not copy the input");
            1
        }
    }
}
