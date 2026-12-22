---
status: planned
decisions: [clipboard-clearing]
areas: [clipboard]
---

# Clipboard_Service

> **Target design, not built:** #14.

```rust
pub trait ClipboardBackend { fn read(&self) -> Result<Option<Secret<String>>, ClipError>; fn write(&mut self, v: &Secret<String>) -> Result<(), ClipError>; fn clear(&mut self) -> Result<(), ClipError>; }
```

`copy(value, interval)` writes the value and schedules a clear.
The TUI schedules in-process.
For the short-lived CLI, `copy` starts a detached watcher receiving its input over standard input, never through argv: on macOS, the system pasteboard holds the bytes and the watcher receives only the SHA-256 hash and deadline, clearing at the deadline if the pasteboard hash still matches; on Linux (X11 and Wayland), selections require a live owner, so the watcher holds the secret in a zeroizing buffer (core dumps disabled, best-effort `mlock`), serves paste requests, exits immediately if another application takes selection ownership, and clears and zeroizes at the deadline.
If clearing cannot be guaranteed, the CLI tells the user (CLIP-4) and, when non-interactive without `--allow-no-clear`, refuses to copy (CLIP-9).

## Clipboard rules

- **Platform-specific watcher behavior:**
  - **macOS:** the system pasteboard stores the copied bytes outside the process.
    The CLI passes only the SHA-256 hash of the copied value and the deadline to the detached watcher over standard input.
    At the deadline, the watcher reads the pasteboard, hashes it, and clears it only if the hashes match (CLIP-2, CLIP-3).
  - **Linux (X11 and Wayland):** clipboard selections are owned and served on demand by a live process; a watcher holding only a hash would leave nothing to paste after the CLI exits.
    On Linux, the CLI passes the secret and deadline to the detached watcher over standard input.
    The watcher holds the secret in a zeroizing buffer (with core dumps disabled and best-effort `mlock`), serves paste requests while it owns the selection, zeroizes its buffer and exits immediately if another application takes selection ownership before the deadline, and otherwise clears the selection, zeroizes its buffer, and exits at the deadline.
- On platforms that support a concealed or transient marker (such as `org.nspasteboard.ConcealedType` on macOS or the password-manager hint mime type on X11/Wayland), set it when copying.
- If clearing cannot be guaranteed (the watcher cannot start, or the platform forbids verifying ownership or clearing from the watcher), the CLI says so (CLIP-4).
  In interactive mode it asks the user to confirm.
  In non-interactive mode it refuses to copy unless `--allow-no-clear` is given (CLIP-9).
- The watcher survives the terminal closing.
  Its hard maximum lifetime is the interval plus 5 seconds, after which it zeroizes its state and exits whether or not it cleared.
- The copy and clear logic is one `ClipboardBackend` trait, so both Frontends share it and tests can inject a fake (CLIP-8).
- Backends: macOS via the system pasteboard.
  Linux X11 and Wayland via a maintained crate or the platform's clipboard tools, chosen in issue #14 under the [dependency rules](vault.md#dependencies); the behavior above holds whichever is chosen, and a backend that cannot read back the clipboard reports that clearing cannot be guaranteed.
  Document per-platform limits in the README (BUILD-6).

The macOS watcher is designed but not built for the MLP ([linux-first](../decisions/linux-first.md)).
