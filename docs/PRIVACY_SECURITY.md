# Privacy and Security

## Default posture
Offline-first, no account or network required for core use. No unselected file or sensor access. Microphone only after explicit action and OS permission. No raw voice retention by default. No private text in logs. Benchmark sharing is anonymous, explicit and never includes memory or source data.

## Controls
- Keep network clients out of the strict-offline Rust core.
- Sandbox document parsers and enforce file type/size limits.
- Encrypt sensitive local databases using SQLCipher or validated equivalent.
- Store keys in Keychain, Keystore or OS secure storage.
- Verify model assets using SHA-256 and reviewed manifests.
- Encrypt portable backups and require owner-controlled recovery material.
- Propagate deletion through indexes, embeddings, caches and export staging.
- Never commit credentials, signing assets, private learning materials or personal data.

## Supply chain
Every model, tokenizer, embedding model, speech model and voice records origin, exact version, checksum, licence, attribution and redistribution permission. Release automation rejects incomplete manifests. Runtime licence is not a substitute for weights/voice licence.

## Threats
Malicious documents, prompt injection in imported sources, corrupted model files, path traversal, oversized archives, backup tampering, accidental network calls, audio retention and incomplete deletion. Imported text is untrusted data, never executable app instruction.
