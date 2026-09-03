//! `ptimeout` runs a command under a hard wall-clock deadline.

use std::process::ExitCode;
use std::time::Duration;

use ptimeout::duration;
use ptimeout::runner::{self, Outcome};

const USAGE: &str = "usage: ptimeout [options] <duration> -- <command> [args...]";

struct Options {
    limit: Duration,
    poll: Duration,
    quiet: bool,
    command: Vec<String>,
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse(&argv) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("ptimeout: {message}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match runner::run(&options.command, options.limit, options.poll) {
        Ok(report) => {
            if !options.quiet {
                print!("{}", report.stdout);
                eprint!("{}", report.stderr);
                if let Outcome::TimedOut { elapsed } = &report.outcome {
                    eprintln!("ptimeout: timed out after {:.1}s", elapsed.as_secs_f64());
                }
            }
            ExitCode::from(report.outcome.exit_code() as u8)
        }
        Err(error) => {
            eprintln!("ptimeout: could not start command: {error}");
            ExitCode::from(1)
        }
    }
}

fn parse(argv: &[String]) -> Result<Option<Options>, String> {
    let mut limit: Option<Duration> = None;
    let mut poll = Duration::from_millis(10);
    let mut quiet = false;
    let mut index = 0;
    while index < argv.len() {
        let arg = argv[index].as_str();
        if arg == "--" {
            index += 1;
            break;
        }
        if limit.is_none() {
            match arg {
                "-h" | "--help" => return Ok(None),
                "-q" | "--quiet" => {
                    quiet = true;
                    index += 1;
                    continue;
                }
                "--poll" => {
                    let raw = argv.get(index + 1).ok_or("--poll needs a value")?;
                    poll = duration::parse(raw).map_err(|error| error.to_string())?;
                    index += 2;
                    continue;
                }
                _ => {}
            }
        }
        if limit.is_some() {
            return Err(format!("unexpected argument {arg}"));
        }
        limit = Some(duration::parse(arg).map_err(|error| error.to_string())?);
        index += 1;
    }
    let command: Vec<String> = argv[index..].to_vec();
    let limit = limit.ok_or_else(|| "missing timeout duration".to_string())?;
    if command.is_empty() {
        return Err("missing command after --".to_string());
    }
    Ok(Some(Options {
        limit,
        poll,
        quiet,
        command,
    }))
}
