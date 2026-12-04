# Acceptance Tests

Tests marked planned are not implemented yet; their documentation is not evidence of completion.

## Birth and identity
- [ ] First launch with networking disabled. (planned)
- [x] Empty installation has no companion or personal memories. (Rust unit test)
- [x] Birth creates one infant with zeroed development. (Rust unit test)
- [x] Second active companion is rejected. (Rust unit test)
- [x] Blank identity fields are rejected. (Rust unit test)
- [ ] Identity survives restart, upgrade and model replacement. (planned; durable storage absent)

## Learning and memory
- [ ] Local text/PDF import with provenance. (planned)
- [ ] Concepts and relationships trace to source locations. (planned)
- [ ] Unsupported/corrupt files fail without partial memories. (planned)
- [ ] Contradictions and source deletion policies work. (planned)
- [ ] Memory survives restart and is searchable offline. (planned)

## Voice
- [ ] ASR/TTS work offline. (planned)
- [ ] Voice and text share conversation/memory. (planned)
- [ ] No microphone capture without explicit action and OS permission. (planned)
- [ ] Denied microphone leaves text usable. (planned)
- [ ] Raw recordings are not retained by default. (planned)

## Privacy and security
- [ ] Strict-offline core has no outbound network path. (planned)
- [ ] Documents are sandboxed and treated as untrusted. (planned)
- [ ] Tampered models fail checksum validation. (planned)
- [ ] Encrypted backup requires recovery key. (planned)
- [ ] Personal content is absent from logs. (planned)

## Platforms and hardware
- [ ] Shared core passes on iOS ARM64, Android ARM64, Windows x64, macOS Apple Silicon and Linux x64. (planned)
- [ ] CPU inference fallback works. (planned)
- [ ] Memory, latency, battery and thermal budgets are met. (planned)
- [ ] iPhone 17 Pro Max is a required mobile qualification device. (planned)
