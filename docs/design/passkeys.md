---
status: planned
decisions: [passkey-scope]
areas: [passkeys]
---

# Passkey_Manager

> **Target design, not built:** #17.

Stores and lists passkey records and deletes them through `apply`.
It exposes no accessor that returns private key bytes to a Frontend.
A user adds a passkey record from a JSON document on a file or standard input (`briarcrypt add --kind passkey --from-json -`), validated like any other record.
An import adapter brings one in only where a provider's export holds the private key, and otherwise reports it as unsupported.
Acting as an authenticator is outside the MLP ([passkey-scope](../decisions/passkey-scope.md)).
