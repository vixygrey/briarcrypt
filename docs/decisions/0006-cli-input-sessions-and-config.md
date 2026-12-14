# CLI input, sessions, and configuration

Status: Accepted Date: 2026-12-10 Issue: [#12](https://github.com/vixygrey/briarcrypt/issues/12) Requirements: 7, 8.4, 15, 18

## Context

Requirement 7.2 forbids secrets in command-line arguments, because arguments are visible to other local users in process listings and shell history.
Each CLI invocation is a new process, so each one would run Argon2id (about the cost set in ADR 0002) to unlock.
That is acceptable for scripts but slow for repeated interactive use.
Requirement 18 needs a resolved configuration model, including a default vault location.

## Options considered

### Secret input

1. Prompt on the terminal, with echo off, plus standard input and an inherited file descriptor for scripts.
2. Environment variables.
   Rejected: they leak through process inspection and child processes.
3. A password file path.
   Allowed only as a file descriptor or `-` for stdin, not a stored path, to avoid long-lived plaintext files.

### Sessions

1. No session.
   Every command unlocks.
   Simple, no resident secret.
2. A background agent that holds the DEK, like `ssh-agent`.
   Removes repeated password typing, but a resident secret process needs socket permissions, timeouts, and peer verification, and widens the attack surface.
3. TUI only keeps its own session in process.

### Default vault path

Use a platform data directory (`$XDG_DATA_HOME/briarcrypt` or `~/.local/share/briarcrypt` on Linux, `~/Library/Application Support/briarcrypt` on macOS), overridden by `--vault`, `BRIARCRYPT_VAULT`, or Config.

## Decision

- Secret input: option 1 with option 3's file-descriptor form.
  `--password-fd N` and `--password-stdin` are the scripted forms.
  There is no `--password VALUE` flag.
  At most one input per CLI invocation may read from standard input (`stdin`): combining `--password-stdin` with reading a secret value, JSON payload, or import export from `stdin` is rejected with a usage error (exit code 2) naming `--password-fd N` as the remedy.
- Sessions: options 1 and 3 in the MLP.
  An opt-in agent, off by default, is planned after the beta and specified in [ADR 0014](0014-unlock-agent.md).
  Nothing in the MLP starts or connects to an agent.
- Record addressing: commands that target a record (`get`, `edit`, `rm`, `copy`, `otp`) prefer a matching exact 32-character hex ID.
  Otherwise they consider hex ID prefixes of at least 4 characters and case-insensitive record names together.
  If more than one distinct record matches, the command fails with a conflict error (exit code 13) listing each matching record's full ID, kind, name, and `updated_at` (never secret values).
  Shell completions are generated statically from flag and subcommand definitions and never unlock the vault or complete record names or IDs.
- Child-process environment injection (`briarcrypt exec`): `briarcrypt exec --env VAR=RECORD[:FIELD] ... -- <command> [args...]` unlocks the vault once, injects the requested secrets as environment variables into that single child process (spawned directly without a shell), zeroizes its own buffers before waiting, and exits with the child's status.
  The threat model documents the exposure of environment variables within the child's process tree.
- Precedence: command line, then environment (`BRIARCRYPT_VAULT`, `BRIARCRYPT_CLIPBOARD_SECONDS`, `BRIARCRYPT_AUTOLOCK_SECONDS`), then the Config file (TOML in the platform config directory, mode 0600), then defaults.
- The TUI auto-lock timeout defaults to 300 seconds, and the clipboard interval to 45 seconds.
  Both are configurable within fixed bounds: clipboard 5 to 600 seconds, auto-lock 10 to 3,600 seconds.
- Exit codes: as in the design (0, 2, 10 to 15).
- Default field: `get` prints the `password` field of a `login` record, the `token` of an `api_key`, the `body` of a `note`, and the `private_key` of an `ssh_key`.
  `--field NAME` selects another built-in or custom field.
  OTP codes come from `briarcrypt otp` (which works for `otp` records and `login` records with an attached `otp`), never from `get`.
- Output and TTY guard: when standard output is a terminal (TTY) and `--json` is not used, `get` refuses to print a raw secret unless `--reveal` is passed, pointing the user to `briarcrypt copy` or `--reveal` so secrets do not land in terminal scrollback by accident.
  When standard output is not a TTY (piped or redirected) or `--reveal` is passed, `get` prints only the requested field and a trailing newline to stdout, unless `--no-newline`.
  `--json` outputs a versioned document that omits secret values unless `--reveal` is given, and `briarcrypt get --json [--reveal] <record>...` accepts multiple record selectors in one call to amortize key derivation in scripts.
- The CLI refuses to read a password from a terminal when stdin is not a terminal and no password option is given, and exits with a usage error.

## Consequences

Scripts are safe by construction but each call pays the KDF cost.
Users who want fewer password prompts get no agent until ADR 0014 is accepted and implemented.
Documentation must show the stdin and file-descriptor forms.

## Verification

CLI integration tests assert that no command accepts a secret in argv, that stdout and stderr are separated, and that exit codes are distinct (Requirements 7.2, 7.3, 7.5).
Properties 17 and 19.

## Scope notes

Windows paths are out of scope (Requirement 17.1).
