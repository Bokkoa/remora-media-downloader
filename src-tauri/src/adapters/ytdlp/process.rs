//! Starting external tools, reading their output and ending them.
//!
//! Tools are run by absolute path, never from `PATH` (research R1), with output piped and
//! no console window. Cancelling ends the **whole process tree** with `taskkill /T /F`,
//! because yt-dlp starts ffmpeg and killing only the parent would leave ffmpeg running
//! (research R3). The constitution forbids `unsafe`, so a Job Object is not used.

use crate::adapters::ytdlp::error::ToolError;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

/// Windows flag: do not open a console window for the child.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Where the bundled tools live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolPaths {
    /// Path to yt-dlp.
    pub ytdlp: PathBuf,
    /// Path to ffmpeg.
    pub ffmpeg: PathBuf,
}

impl ToolPaths {
    /// Looks beside the running executable, where Tauri places sidecars.
    /// Fails with [`ToolError::Missing`] when either file is absent.
    pub fn beside_current_exe() -> Result<Self, ToolError> {
        let exe = std::env::current_exe()?;
        let folder = exe.parent().ok_or_else(|| ToolError::Missing {
            detail: "the application folder could not be determined".to_owned(),
        })?;
        let paths = Self {
            ytdlp: folder.join("yt-dlp.exe"),
            ffmpeg: folder.join("ffmpeg.exe"),
        };
        for tool in [&paths.ytdlp, &paths.ffmpeg] {
            if !tool.is_file() {
                return Err(ToolError::Missing {
                    detail: format!("{} was not found", tool.display()),
                });
            }
        }
        Ok(paths)
    }
}

/// One line of tool output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolLine {
    /// A line from standard output.
    Stdout(String),
    /// A line from standard error.
    Stderr(String),
}

/// A running tool process.
#[derive(Debug)]
pub struct ToolProcess {
    child: Child,
    pid: Option<u32>,
}

impl ToolProcess {
    /// Starts `program` with `args` and extra environment variables.
    ///
    /// Returns the process and a channel of output lines. The channel closes when the tool
    /// has closed both output streams.
    pub fn spawn(
        program: &Path,
        args: &[OsString],
        envs: &[(String, String)],
    ) -> Result<(Self, mpsc::Receiver<ToolLine>), ToolError> {
        if !program.is_file() {
            return Err(ToolError::Missing {
                detail: format!("{} was not found", program.display()),
            });
        }
        let mut command = Command::new(program);
        command
            .args(args)
            .envs(envs.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(CREATE_NO_WINDOW);

        let mut child = command.spawn().map_err(|error| ToolError::CannotStart {
            detail: format!("{}: {error}", program.display()),
        })?;
        let pid = child.id();
        let (sender, receiver) = mpsc::channel(256);
        if let Some(stdout) = child.stdout.take() {
            tokio::spawn(forward_lines(stdout, sender.clone(), ToolLine::Stdout));
        }
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(forward_lines(stderr, sender, ToolLine::Stderr));
        }
        Ok((Self { child, pid }, receiver))
    }

    /// The operating system process id, while the process is alive.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Waits for the tool to exit and returns its exit code, if it had one.
    pub async fn wait(&mut self) -> Result<Option<i32>, ToolError> {
        let status = self.child.wait().await?;
        Ok(status.code())
    }

    /// Ends the tool and every process it started, then waits until it is gone.
    pub async fn kill_tree(&mut self) -> Result<(), ToolError> {
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        if let Some(pid) = self.pid {
            kill_process_tree(pid).await;
        }
        // If taskkill could not run, fall back to ending the direct child.
        if self.child.try_wait()?.is_none() {
            self.child.start_kill()?;
        }
        self.child.wait().await?;
        Ok(())
    }
}

/// Runs `taskkill /PID <pid> /T /F` with fixed arguments from the system folder.
#[cfg(windows)]
async fn kill_process_tree(pid: u32) {
    let system_root =
        std::env::var_os("SystemRoot").unwrap_or_else(|| OsString::from(r"C:\Windows"));
    let taskkill = Path::new(&system_root)
        .join("System32")
        .join("taskkill.exe");
    let mut command = Command::new(taskkill);
    command
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.creation_flags(CREATE_NO_WINDOW);
    // Failure is handled by the caller's fallback; the exit status is not needed.
    let _ = command.status().await;
}

/// Remora supports Windows only; elsewhere the caller's fallback ends the direct child.
#[cfg(not(windows))]
async fn kill_process_tree(_pid: u32) {}

/// Reads lines from `stream` and sends them, wrapped by `wrap`, until the stream closes.
async fn forward_lines<R, F>(stream: R, sender: mpsc::Sender<ToolLine>, wrap: F)
where
    R: AsyncRead + Unpin,
    F: Fn(String) -> ToolLine,
{
    let mut lines = BufReader::new(stream).lines();
    // A read error or a closed channel simply ends forwarding.
    while let Ok(Some(line)) = lines.next_line().await {
        if sender.send(wrap(line)).await.is_err() {
            break;
        }
    }
}
