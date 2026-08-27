//! Child process supervision with a hard wall clock deadline.

use std::io::{self, BufRead, BufReader, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Exit code reported when the deadline expires before the child finishes.
pub const TIMEOUT_EXIT_CODE: i32 = 124;

/// How a supervised command finished.
#[derive(Debug)]
pub enum Outcome {
    /// The child exited on its own.
    Exited { status: ExitStatus, elapsed: Duration },
    /// The child was still running at the deadline and was killed.
    TimedOut { elapsed: Duration },
}

impl Outcome {
    /// Shell friendly exit code for this outcome.
    pub fn exit_code(&self) -> i32 {
        match self {
            Outcome::Exited { status, .. } => status.code().unwrap_or(1),
            Outcome::TimedOut { .. } => TIMEOUT_EXIT_CODE,
        }
    }
}

/// Captured output plus the outcome of a supervised run.
#[derive(Debug)]
pub struct Report {
    pub outcome: Outcome,
    pub stdout: String,
    pub stderr: String,
}

/// Run `argv` and kill it once `limit` has passed.
///
/// Output is drained on background threads so a chatty child cannot fill a pipe
/// buffer and stall while the supervisor is watching the clock.
pub fn run(argv: &[String], limit: Duration, poll: Duration) -> io::Result<Report> {
    let program = argv
        .first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no command to run"))?;
    let mut command = Command::new(program);
    command
        .args(&argv[1..])
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child: Child = command.spawn()?;
    let stdout_reader = child.stdout.take().map(drain);
    let stderr_reader = child.stderr.take().map(drain);
    let started = Instant::now();
    let poll = if poll.is_zero() {
        Duration::from_millis(10)
    } else {
        poll
    };
    let outcome = loop {
        if let Some(status) = child.try_wait()? {
            break Outcome::Exited {
                status,
                elapsed: started.elapsed(),
            };
        }
        if started.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            break Outcome::TimedOut {
                elapsed: started.elapsed(),
            };
        }
        thread::sleep(poll);
    };
    Ok(Report {
        outcome,
        stdout: join(stdout_reader),
        stderr: join(stderr_reader),
    })
}

fn drain<R>(stream: R) -> thread::JoinHandle<String>
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let mut collected = String::new();
        for line in BufReader::new(stream).lines() {
            match line {
                Ok(line) => {
                    collected.push_str(&line);
                    collected.push('\n');
                }
                Err(_) => break,
            }
        }
        collected
    })
}

fn join(handle: Option<thread::JoinHandle<String>>) -> String {
    match handle {
        Some(handle) => handle.join().unwrap_or_default(),
        None => String::new(),
    }
}
