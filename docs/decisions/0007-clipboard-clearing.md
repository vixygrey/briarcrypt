# Clipboard copying and clearing

Status: Accepted Date: 2026-12-10 Issue: [#14](https://github.com/vixygrey/briarcrypt/issues/14) Requirements: 9
Amended by [ADR 0020](0020-linux-first.md) (macOS waits, so its backend and checks do too).

## Context

Requirement 9 asks Briarcrypt to clear a copied secret after 45 seconds by default, and not to clear a newer value that another application placed on the clipboard.
The TUI is long-lived and can schedule the clear in-process.
A CLI `copy` command exits immediately, so something else must clear the clipboard.
Clipboard behavior differs by platform: macOS has a single pasteboard that Briarcrypt can read and write; X11 has selections owned by a live process; Wayland restricts background clipboard access in many compositors.
Clipboard history managers can retain values regardless.

## Options considered

1. **Block the CLI until the deadline.**
   Simple and reliable, but the user's terminal is held for 45 seconds.
2. **Detached watcher process.**
   The CLI starts a small background process that waits and then clears.
   The process needs the expected value or its hash without exposing either in argv.
3. **No clearing from the CLI, TUI only.**
   Leaves a gap that Requirement 9.4 allows only if the user is told.
4. **Rely on the OS clipboard's "expiring" or "concealed" hints** (for example macOS's `org.nspasteboard.ConcealedType` convention that history managers may honor).
   Helps against history managers but does not clear.

## Decision

Use options 2 and 4 together, with option 3's explicit notice as the fallback.

- **Platform-specific watcher behavior:**
  - **macOS:** the system pasteboard stores the copied bytes outside the process.
    The CLI passes only the SHA-256 hash of the copied value and the deadline to the detached watcher over standard input.
    At the deadline, the watcher reads the pasteboard, hashes it, and clears it only if the hashes match (Requirements 9.2, 9.3).
  - **Linux (X11 and Wayland):** clipboard selections are owned and served on demand by a live process; a watcher holding only a hash would leave nothing to paste after the CLI exits.
    On Linux, the CLI passes the secret and deadline to the detached watcher over standard input.
    The watcher holds the secret in a zeroizing buffer (with core dumps disabled and best-effort `mlock`), serves paste requests while it owns the selection, zeroizes its buffer and exits immediately if another application takes selection ownership before the deadline, and otherwise clears the selection, zeroizes its buffer, and exits at the deadline.
- On platforms that support a concealed or transient marker (such as `org.nspasteboard.ConcealedType` on macOS or the password-manager hint mime type on X11/Wayland), set it when copying.
- If clearing cannot be guaranteed (the watcher cannot start, or the platform forbids verifying ownership or clearing from the watcher), the CLI says so (Requirement 9.4).
  In interactive mode it asks the user to confirm.
  In non-interactive mode it refuses to copy unless `--allow-no-clear` is given (Requirement 9.9).
- The watcher survives the terminal closing.
  Its hard maximum lifetime is the interval plus 5 seconds, after which it zeroizes its state and exits whether or not it cleared.
- The copy and clear logic is one `ClipboardBackend` trait, so both Frontends share it and tests can inject a fake (Requirement 9.8).
- Backends: macOS via the system pasteboard.
  Linux X11 and Wayland via a maintained crate or the platform's clipboard tools, chosen in issue #14 under ADR 0004's dependency rules; the behavior above holds whichever is chosen, and a backend that cannot read back the clipboard reports that clearing cannot be guaranteed.
  Document per-platform limits in the README (Requirement 17.2).

## Consequences

On macOS the watcher process holds only a hash and a deadline; on Linux it holds the copied secret in a hardened, zeroizing buffer only while it owns the selection, up to the deadline.
In both cases an attacker who can read the watcher's memory could already read the live clipboard selection.
The platform limit table becomes a documented feature.

## Verification

Property 15 and 16 with a fake backend.
Platform integration tests on macOS and Linux CI for copy, clear, and external overwrite.
Manual Wayland check recorded in issue #14.
