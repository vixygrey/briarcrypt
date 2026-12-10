# Clipboard copying and clearing

Status: Accepted
Date: 2026-12-10
Issue: [#14](https://github.com/vixygrey/ruskey/issues/14)
Requirements: 9

## Context

Requirement 9 asks Ruskey to clear a copied secret after 45 seconds by default, and not to clear a newer value that another application placed on the clipboard. The TUI is long-lived and can schedule the clear in-process. A CLI `copy` command exits immediately, so something else must clear the clipboard. Clipboard behavior differs by platform: macOS has a single pasteboard that Ruskey can read and write; X11 has selections owned by a live process; Wayland restricts background clipboard access in many compositors. Clipboard history managers can retain values regardless.

## Options considered

1. **Block the CLI until the deadline.** Simple and reliable, but the user's terminal is held for 45 seconds.
2. **Detached watcher process.** The CLI starts a small background process that waits and then clears. The process needs the expected value or its hash without exposing either in argv.
3. **No clearing from the CLI, TUI only.** Leaves a gap that Requirement 9.4 allows only if the user is told.
4. **Rely on the OS clipboard's "expiring" or "concealed" hints** (for example macOS's `org.nspasteboard.ConcealedType` convention that history managers may honor). Helps against history managers but does not clear.

## Decision

Use options 2 and 4 together, with option 3's explicit notice as the fallback.

- The Clipboard_Service stores a SHA-256 hash of the copied value, not the value, in the watcher. The CLI passes the hash and deadline to the watcher over its standard input.
- At the deadline, the watcher reads the clipboard, hashes it, and clears only if the hashes match (Requirements 9.2, 9.3). If reading is not permitted on the platform, the watcher does not clear, and the CLI said so at copy time.
- On platforms that support a concealed or transient marker, set it when copying.
- If clearing cannot be guaranteed (the watcher cannot start, or the platform forbids reading the clipboard from a background process), the CLI says so (Requirement 9.4). In interactive mode it asks the user to confirm. In non-interactive mode it refuses to copy unless `--allow-no-clear` is given (Requirement 9.9).
- The watcher survives the terminal closing. Its hard maximum lifetime is the interval plus 5 seconds, after which it exits whether or not it cleared.
- The copy and clear logic is one `ClipboardBackend` trait, so both Frontends share it and tests can inject a fake (Requirement 9.8).
- Backends: macOS via the system pasteboard. Linux X11 and Wayland via a maintained crate or the platform's clipboard tools, chosen in issue #14 under ADR 0004's dependency rules; the behavior above holds whichever is chosen, and a backend that cannot read back the clipboard reports that clearing cannot be guaranteed. Document per-platform limits in the README (Requirement 17.2).

## Consequences

A watcher process is a short-lived extra process that holds only a hash and a deadline. A hash of a low-entropy secret could be guessed offline by someone who can read that process's memory, but that attacker could already read the clipboard. The platform limit table becomes a documented feature.

## Verification

Property 15 and 16 with a fake backend. Platform integration tests on macOS and Linux CI for copy, clear, and external overwrite. Manual Wayland check recorded in issue #14.
