//! Integration tests for the process helper, run against the fake tools in `examples/`.
//!
//! `cargo test` builds the examples first. Running only `cargo test --test process` needs
//! `cargo build --examples` beforehand.

use media_downloader_lib::adapters::ytdlp::error::ToolError;
use media_downloader_lib::adapters::ytdlp::process::{ToolLine, ToolProcess};
use std::error::Error;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc::Receiver;

type TestResult = Result<(), Box<dyn Error>>;

/// Path of a compiled example program.
///
/// Cargo may place test executables in a separate build folder, so the examples are looked up
/// from the package's own `target` folder first and from the test executable's folder second.
fn example(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let file = format!("{name}.exe");
    let mut candidates = vec![
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("debug")
            .join("examples")
            .join(&file),
    ];
    if let Some(debug) = std::env::current_exe()?
        .parent()
        .and_then(|deps| deps.parent())
    {
        candidates.push(debug.join("examples").join(&file));
    }
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| format!("{file} is missing; run `cargo build --examples`").into())
}

fn scenario(name: &str) -> Vec<(String, String)> {
    vec![("FAKE_SCENARIO".to_owned(), name.to_owned())]
}

/// Collects every line until the tool closes its output, or fails after ten seconds.
async fn drain(mut lines: Receiver<ToolLine>) -> Result<Vec<ToolLine>, Box<dyn Error>> {
    let mut all = Vec::new();
    loop {
        match tokio::time::timeout(Duration::from_secs(10), lines.recv()).await? {
            Some(line) => all.push(line),
            None => return Ok(all),
        }
    }
}

/// True while a process with this id exists.
fn is_running(pid: u32) -> bool {
    let output = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output();
    match output {
        Ok(output) => String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\"")),
        Err(_) => false,
    }
}

/// Polls `condition` every 100 ms for up to `seconds`.
async fn becomes_true(seconds: u64, mut condition: impl FnMut() -> bool) -> bool {
    for _ in 0..seconds * 10 {
        if condition() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    condition()
}

#[tokio::test]
async fn a_normal_run_streams_tagged_lines_and_exits_zero() -> TestResult {
    let folder = tempfile::tempdir()?;
    let args = [
        OsString::from("--paths"),
        OsString::from(format!("home:{}", folder.path().display())),
    ];
    let (mut process, lines) =
        ToolProcess::spawn(&example("fake_ytdlp")?, &args, &scenario("success"))?;
    let lines = drain(lines).await?;
    assert_eq!(process.wait().await?, Some(0));
    assert!(
        lines.contains(&ToolLine::Stdout(
            "REMORA_PROGRESS\t100\t1.0MiB/s\t00:00".to_owned()
        )) || lines
            .iter()
            .any(|l| matches!(l, ToolLine::Stdout(t) if t.starts_with("REMORA_PROGRESS\t100")))
    );
    assert!(
        lines
            .iter()
            .any(|l| matches!(l, ToolLine::Stdout(t) if t.starts_with("REMORA_DONE\t")))
    );
    assert!(folder.path().join("fake-video.mp4").is_file());
    Ok(())
}

#[tokio::test]
async fn a_failing_run_reports_stderr_and_a_nonzero_exit() -> TestResult {
    let (mut process, lines) =
        ToolProcess::spawn(&example("fake_ytdlp")?, &[], &scenario("private-video"))?;
    let lines = drain(lines).await?;
    assert_eq!(process.wait().await?, Some(1));
    assert!(
        lines
            .iter()
            .any(|l| matches!(l, ToolLine::Stderr(t) if t.contains("Private video")))
    );
    assert!(!lines.iter().any(|l| matches!(l, ToolLine::Stdout(_))));
    Ok(())
}

#[tokio::test]
async fn a_missing_tool_is_reported_as_missing() -> TestResult {
    let missing = std::env::temp_dir().join("remora-no-such-tool.exe");
    let result = ToolProcess::spawn(&missing, &[], &[]);
    assert!(matches!(result, Err(ToolError::Missing { .. })));
    Ok(())
}

#[tokio::test]
async fn killing_a_hanging_tool_ends_it() -> TestResult {
    let (mut process, _lines) =
        ToolProcess::spawn(&example("fake_ytdlp")?, &[], &scenario("hang"))?;
    let pid = process.pid().ok_or("no pid")?;
    assert!(is_running(pid));
    tokio::time::timeout(Duration::from_secs(10), process.kill_tree()).await??;
    assert!(
        becomes_true(5, || !is_running(pid)).await,
        "the tool is still running"
    );
    Ok(())
}

#[tokio::test]
async fn cancel_kills_the_tool_and_its_grandchild() -> TestResult {
    let folder = tempfile::tempdir()?;
    let pidfile = folder.path().join("grandchild.pid");
    let mut envs = scenario("grandchild");
    envs.push(("FAKE_PIDFILE".to_owned(), pidfile.display().to_string()));
    let (mut process, mut lines) = ToolProcess::spawn(&example("fake_ytdlp")?, &[], &envs)?;
    // The fake writes the pid file before its first output line.
    tokio::time::timeout(Duration::from_secs(10), lines.recv()).await?;
    let parent = process.pid().ok_or("no pid")?;
    let grandchild: u32 = std::fs::read_to_string(&pidfile)?.trim().parse()?;
    assert!(
        is_running(parent) && is_running(grandchild),
        "both must run before the cancel"
    );

    tokio::time::timeout(Duration::from_secs(10), process.kill_tree()).await??;

    assert!(
        becomes_true(5, || !is_running(parent)).await,
        "the tool is still running"
    );
    assert!(
        becomes_true(5, || !is_running(grandchild)).await,
        "the grandchild is still running"
    );
    Ok(())
}

#[tokio::test]
async fn killing_a_tool_that_already_exited_is_not_an_error() -> TestResult {
    let (mut process, lines) =
        ToolProcess::spawn(&example("fake_ytdlp")?, &[], &scenario("network-loss"))?;
    drain(lines).await?;
    process.wait().await?;
    process.kill_tree().await?;
    Ok(())
}
