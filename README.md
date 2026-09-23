# ptimeout

`ptimeout` runs a command under a hard wall-clock deadline. When the deadline
passes the child is killed and `ptimeout` exits `124`, so shell scripts can
handle timeouts with the same `case` they already use for failures.

```console
$ ptimeout 2s -- sleep 10
ptimeout: timed out after 2.0s
$ echo $?
124
```

Commands that finish in time keep their own exit status and output:

```console
$ ptimeout 5s -- sh -c 'echo building; exit 3'
building
$ echo $?
3
```

## Options

| Flag | Meaning |
| --- | --- |
| `<duration>` | Required. `250ms`, `5s`, `2m`, `1m30s`, `1h`. |
| `--poll <ms>` | How often the supervisor checks the child. Default `10`. |
| `-q`, `--quiet` | Suppress child output and the timeout notice. |
| `-h`, `--help` | Print the usage line and exit `0`. |

The duration parser accepts compound values, so `1m30s` is ninety seconds.
Units are `ms`, `s`, `m` and `h`; a bare number without a unit is rejected.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0..=123`, `125..=255` | Exit status of the child command. |
| `124` | The deadline expired and the child was killed. |
| `2` | Bad arguments, such as a missing duration or command. |
| `1` | The command could not be started at all. |

## How it works

`ptimeout` spawns the child with piped stdout and stderr, then polls
`Child::try_wait` on a short interval. Two reader threads drain the pipes with
`BufReader` so a chatty command cannot fill a pipe buffer and stall while the
supervisor is watching the clock. When the deadline passes the child is killed,
reaped, and the readers are joined before the report is returned.

## Project layout

```text
src/lib.rs        crate root, re-exports the modules below
src/duration.rs   duration string parser
src/runner.rs     spawn, poll, kill, capture
src/main.rs       argument parsing and exit codes
tests/cli.rs      integration tests for both modules
```

## Development

```console
cargo fmt --check
cargo check --all-targets
cargo test
```

The integration tests spawn `sh`, so they expect a POSIX shell on `PATH`.

## Limitations

Output is collected in memory and only printed once the command finishes, so
`ptimeout` is not a streaming wrapper for long builds. Killing the child does
not kill grandchildren that left the process group.

Released under the MIT license; see `LICENSE`.
