# Acceptance Tests

Tests marked planned are not implemented yet; their documentation is not evidence of completion.

## Birth and identity
- [x] Empty installation has no companion or personal memories. (Rust unit test)
- [x] Birth creates one infant with zeroed development. (Rust unit test)
- [x] Second companion is rejected by the in-memory domain guard. (Rust unit test)
- [x] Database enforces one companion using a singleton primary-key constraint. (SQLite repository test)
- [x] Companion identity survives repository close and reopen. (SQLite file-backed test)
- [x] Blank identity fields are rejected without writing a row. (SQLite repository test)
- [x] Explicit reset removes the current companion and permits replacement. (SQLite repository test; UI confirmation still required)
- [x] Application service exposes first-launch lookup and creates a persistent companion with a generated installation-local ID. (Rust service tests; run #82)
- [x] Application service rejects duplicate birth and restores identity after repository reopen. (Rust service tests; run #82)
- [x] FRB 2.13.0 code generation succeeds and produces Dart bindings for initialise_store, get_companion and create_companion. (CI generation; run #82)
- [x] Generated Rust FFI module is included by `nurture-api`; Rust CI regenerates and compiles it. (run #82)
- [x] Cargokit plugin and platform runners for Android, iOS, Linux, macOS and Windows are generated and committed. (sync commit c9f820e; run #87)
- [ ] Flutter birth screen creates a companion through the Rust-backed store and restores it after restart. (UI and adapter implemented; next CI run pending)
- [ ] Native Rust library builds on iOS/Android and other target platforms. (scaffold committed; actual platform builds pending)
- [ ] Identity survives upgrade and model replacement. (planned)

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
- [ ] Native Rust library builds and is packaged on iOS ARM64 and Android ARM64. (run #90 Android APK command passed; iOS simulator build found Cargokit artifact lookup issue; normalization fix and regression test pending)
- [ ] Cargokit normalises hyphenated Cargo package names to Rust library artifact names. (regression tests added; CI validation pending)
- [ ] Native Rust library builds on Windows x64, macOS Apple Silicon and Linux x64. (planned)
- [ ] CPU inference fallback works. (planned)
- [ ] Memory, latency, battery and thermal budgets are met. (planned)
- [ ] iPhone 17 Pro Max is a required mobile qualification device. (planned)
