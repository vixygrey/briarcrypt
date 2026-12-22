---
status: partly-built
decisions: [cli-input-sessions-and-config]
areas: [cli, manage]
---

# Configuration and CLI

## Config

`Config::load` resolves each setting independently from command-line options, environment variables, the TOML file, then built-in defaults.
The resolved value records its source.
The supported TOML keys are `vault`, `clipboard_seconds`, and `autolock_seconds`; unknown keys are rejected and error messages do not print supplied values.
Relative vault overrides are relative to the process's working directory.

The file lives at `$XDG_CONFIG_HOME/briarcrypt/config.toml` (fallback `~/.config/briarcrypt/config.toml`) on Linux and `~/Library/Application Support/briarcrypt/config.toml` on macOS.
Relative XDG base paths are ignored.
A missing file contributes no settings, and reading configuration never creates a file.
Explicit creation writes mode 0600 without replacing an existing file.
The default vault is in the platform data directory: `$XDG_DATA_HOME/briarcrypt`, or `~/.local/share/briarcrypt`, on Linux, and `~/Library/Application Support/briarcrypt` on macOS.
The defaults and bounds of the timeouts are in [Input, output, and defaults](#input-output-and-defaults).

## CLI

A matching full 32-character hex ID takes precedence.
Otherwise the CLI considers ID-prefix and case-insensitive name matches together.
One record matching both rules counts once; different matching records produce conflict exit code 13.
Use a full ID to disambiguate.

`get --json [--reveal] SELECTOR...` writes `{"schema_version":1,"records":[...]}`.
Records appear in selector order, including repeated selectors.
The command resolves the entire batch before writing anything; a missing or ambiguous selector fails the batch.
Records include IDs, kinds, names, tags, timestamps, custom field labels and nonsecret values, and kind-specific metadata.
Descriptions, notes, secret custom field values, and secret payload values (including password history) appear only with `--reveal`.
Passkey private keys and OTP seeds are never emitted by `get`.

Raw `get` writes one field followed by a newline, unless `--no-newline` is set.
Text fields are unquoted; structured fields such as tags, URLs, and password history use compact JSON.
Use `--field custom:NAME` to select a custom field whose name overlaps a built-in field.

`list` and `search QUERY` preserve vault order.
Text output has one line per record: full ID, kind, `active` or `expired`, and a quoted name separated by tabs.
Passkey rows append the relying party ID, display name, and creation time.
`--json` uses the same schema version and redacted record shape as `get --json`, with an additional `expired` boolean per record.
Neither command has a reveal mode.
A search with no matches succeeds with no text rows or an empty JSON record array.

`edit SELECTOR` accepts the same complete record document and input sources as `add`, using the existing record's kind.
It captures the base version before reading the replacement and prints the unchanged ID on success.
`rm SELECTOR` publishes a deletion with no stdout and warns on stderr that earlier backups and Git history can still contain the record.
Both recheck the captured version under the write lock; an intervening change or deletion is a conflict.

Command surface ([cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md) settles input, output, defaults, and exit codes):

| Command                                       | Purpose                                              | Requirements |
| --------------------------------------------- | ---------------------------------------------------- | ------------ |
| `briarcrypt init`                                 | Create a vault, check password strength, warn about password loss | UNLOCK-1, UNLOCK-8, UNLOCK-11 |
| `briarcrypt add`                                  | Add a record; secret value from prompt, stdin, or fd | MANAGE-1, CLI-2     |
| `briarcrypt get <record>...`                      | Print one field (TTY-guarded unless `--reveal`) or batch `--json` | MANAGE-2, CLI-3, CLI-4 |
| `briarcrypt list`, `briarcrypt search <q>`            | Show records without secret values                   | MANAGE-6, MANAGE-8     |
| `briarcrypt edit <record>`, `briarcrypt rm <record>`  | Change (with concurrency check) or delete by ID, prefix, or name | MANAGE-3, MANAGE-4     |
| `briarcrypt exec --env VAR=REC[:FIELD] -- <cmd>`  | Run one child process with secrets in its environment | CLI-9          |
| `briarcrypt gen`                                  | Generate a password or passphrase                    | GEN-1 to GEN-9            |
| `briarcrypt passwd`                               | Change the Master_Password (and optionally raise KDF cost) | UNLOCK-7, UNLOCK-11    |
| `briarcrypt rekey`                                | Rotate the DEK, increment `key_epoch`, drop hardware slots | UNLOCK-10, UNLOCK-11   |
| `briarcrypt recover`                              | Restore from the Backup_File                         | STORE-10, STORE-11   |
| `briarcrypt copy <record>`                        | Copy with clearing                                   | CLIP-1 to CLIP-9            |
| `briarcrypt otp <record>`                         | Show a code (standalone `otp` or `login` with `otp`) | OTP-1 to OTP-9           |
| `briarcrypt import <provider>`                    | Import from 1Password, Bitwarden, LastPass, or Apple Passwords | IMPORT-1 to IMPORT-13           |
| `briarcrypt sync`, `briarcrypt sync clone <remote>`   | Git sync or second-machine clone setup               | SYNC-1 to SYNC-14           |
| `briarcrypt tui` (or no subcommand on a terminal) | Start the TUI                                        | TUI-1 to TUI-7            |

### Input, output, and defaults

- Secret input: a terminal prompt with echo off, standard input, or an inherited file descriptor; never an environment variable or a stored password file.
  `--password-fd N` and `--password-stdin` are the scripted forms.
  There is no `--password VALUE` flag.
  At most one input per CLI invocation may read from standard input (`stdin`): combining `--password-stdin` with reading a secret value, JSON payload, or import export from `stdin` is rejected with a usage error (exit code 2) naming `--password-fd N` as the remedy.
- Child-process environment injection (`briarcrypt exec`): `briarcrypt exec --env VAR=RECORD[:FIELD] ... -- <command> [args...]` unlocks the vault once, injects the requested secrets as environment variables into that single child process (spawned directly without a shell), zeroizes its own buffers before waiting, and exits with the child's status.
  The threat model documents the exposure of environment variables within the child's process tree.
- Precedence: command line, then environment (`BRIARCRYPT_VAULT`, `BRIARCRYPT_CLIPBOARD_SECONDS`, `BRIARCRYPT_AUTOLOCK_SECONDS`), then the Config file (TOML in the platform config directory, mode 0600), then defaults.
- The TUI auto-lock timeout defaults to 300 seconds, and the clipboard interval to 45 seconds.
  Both are configurable within fixed bounds: clipboard 5 to 600 seconds, auto-lock 10 to 3,600 seconds.
- Default field: `get` prints the `password` field of a `login` record, the `token` of an `api_key`, the `body` of a `note`, and the `private_key` of an `ssh_key`.
  `--field NAME` selects another built-in or custom field.
  OTP codes come from `briarcrypt otp` (which works for `otp` records and `login` records with an attached `otp`), never from `get`.
- Output and TTY guard: when standard output is a terminal (TTY) and `--json` is not used, `get` refuses to print a raw secret unless `--reveal` is passed, pointing the user to `briarcrypt copy` or `--reveal` so secrets do not land in terminal scrollback by accident.
  When standard output is not a TTY (piped or redirected) or `--reveal` is passed, `get` prints only the requested field and a trailing newline to stdout, unless `--no-newline`.
  `--json` outputs a versioned document that omits secret values unless `--reveal` is given, and `briarcrypt get --json [--reveal] <record>...` accepts multiple record selectors in one call to amortize key derivation in scripts.
- The CLI refuses to read a password from a terminal when stdin is not a terminal and no password option is given, and exits with a usage error.
- Shell completions are generated statically from flag and subcommand definitions and never unlock the vault or complete record names or IDs.

Exit codes: 0 success, 2 usage error, 10 Unlock_Failure, 11 not found, 12 lock contention, 13 conflict, 14 input or output error, 15 corrupt or unsupported vault.
A command that needs the password but has no terminal, no stdin, and no file descriptor fails with a usage error instead of hanging.
