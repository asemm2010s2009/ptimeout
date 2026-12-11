use std::time::Duration;

use ptimeout::duration;
use ptimeout::runner::{self, Outcome};

fn sh(script: &str) -> Vec<String> {
    vec!["sh".to_string(), "-c".to_string(), script.to_string()]
}

fn quick() -> Duration {
    Duration::from_millis(5)
}

#[test]
fn parses_compound_timeouts() {
    assert_eq!(duration::parse("250ms").unwrap(), Duration::from_millis(250));
    assert_eq!(duration::parse("1m30s").unwrap(), Duration::from_secs(90));
    assert_eq!(duration::parse("2h").unwrap(), Duration::from_secs(7200));
    assert!(duration::parse("5").is_err());
    assert!(duration::parse("5x").is_err());
    assert!(duration::parse("").is_err());
}

#[test]
fn captures_output_of_a_fast_command() {
    let report = runner::run(&sh("echo ready; echo warn >&2"), Duration::from_secs(5), quick())
        .expect("supervisor should start the child");
    assert!(matches!(report.outcome, Outcome::Exited { .. }));
    assert_eq!(report.stdout, "ready\n");
    assert_eq!(report.stderr, "warn\n");
}

#[test]
fn reports_the_child_exit_status() {
    let report = runner::run(&sh("exit 3"), Duration::from_secs(5), quick())
        .expect("supervisor should start the child");
    assert_eq!(report.outcome.exit_code(), 3);
}

#[test]
fn kills_a_command_that_overruns() {
    let report = runner::run(&sh("sleep 5"), Duration::from_millis(150), quick())
        .expect("supervisor should start the child");
    assert!(matches!(report.outcome, Outcome::TimedOut { .. }));
    assert_eq!(report.outcome.exit_code(), 124);
}

#[test]
fn timeout_exit_code_matches_the_documented_value() {
    assert_eq!(runner::TIMEOUT_EXIT_CODE, 124);
}
