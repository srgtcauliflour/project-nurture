# Project Nurture — AI Handoff

Last updated: 2026-12-04. Repository: https://github.com/srgtcauliflour/project-nurture. Current milestone: M1 — persistent companion birth and Flutter/Rust integration.

## Locked decisions

Minimal birth; memory-centric learning; adaptive appearance; iOS/Android/Windows/macOS/Linux; independent curiosity within owner permissions; ambitious phased scope; bundled foundational model; offline voice; one active companion per installation.

## Important truth

The pretrained foundation model has general prior knowledge. Owner-specific personal memory starts empty. Never describe the model as literally untrained. Distinguish model prior, owner-taught knowledge and unverified conversational content.

## Current implementation

- [x] Apache-2.0 licence and README.
- [x] Rust workspace and nurture-core domain foundation.
- [x] In-memory single-companion slot and birth validation.
- [x] SQLite-backed CompanionRepository with schema migration version 1.
- [x] `nurture-api` application service wrapping the repository for UI-facing first-launch lookup and birth.
- [x] Database-level singleton constraint (singleton primary key constrained to 1).
- [x] Persistent create/read/reset operations.
- [x] Tests for empty state, birth, duplicate prevention, restart persistence, blank identity rejection and explicit reset.
- [x] Application-service tests for empty first launch, generated ID birth, duplicate prevention, restart restoration and invalid names (Rust CI passed in run #75).
- [x] Flutter application shell and widget test.
- [x] GitHub Actions run #75 passed both jobs: Rust formatting, tests, Clippy; Flutter code generation, dependency resolution, analysis and widget tests. Run: https://github.com/srgtcauliflour/project-nurture/actions/runs/47319393452.
- [x] Product, architecture, implementation, memory, learning, voice, privacy and acceptance docs.
- [ ] Commit the generated Cargo.lock to the repository. CI currently generates it and runs locked checks; the lockfile remains available as the cargo-lockfile artifact.
- [x] Flutter-facing Rust bridge API functions added in `crates/nurture-api/src/api.rs` for store initialisation, lookup and birth.
- [x] Flutter shell uses the standalone `material_ui` package; Flutter 3.50 SDK Material import deprecation is resolved.
- [x] Generated Dart bindings committed under `apps/nurture_app/lib/src/rust/` (FRB 2.13.0); CI generation produced the matching bindings artifact.
- [x] Flutter Material UI migrated to standalone `material_ui` 1.12.0 after Flutter 3.50 made the in-SDK Material library deprecated.
- [x] `crates/nurture-api/src/lib.rs` includes the generated `frb_generated` module; Rust CI now regenerates and compiles it before tests and Clippy.
- [ ] Native Rust library integration and app-level persistent birth flow. Flutter CI now runs the FRB Cargokit integration command for Android, iOS, Linux, macOS and Windows and archives the resulting scaffold for review.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture

Flutter UI → flutter_rust_bridge 2.13.0 (API module, generated Dart bindings and Rust FFI module) → `nurture-api` → Rust domain core → local storage/model/speech adapters. Native Cargokit integration is being scaffolded and validated in CI. No networking, model inference or UI dependencies belong in the domain core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## Persistence contract

The SQLite companion table has a singleton primary key with CHECK(singleton = 1), so the database—not merely an in-memory guard—rejects a second companion. Migration version is recorded with PRAGMA user_version. The repository supports open(path), in_memory(), create, get and reset. Reset is a low-level primitive; any UI must require explicit confirmation and clearly explain that companion data will be destroyed.

The current schema stores identity, birth timestamp, lifecycle stage and initial development counters. It does not yet store memories, conversation history, personality, imported sources or visual evolution.

## CI

Workflow: .github/workflows/ci.yml. Rust checks: cargo fmt --all -- --check, cargo generate-lockfile, cargo test --workspace --locked, cargo clippy --workspace --all-targets --locked -- -D warnings. Flutter checks: pub get, analyze --fatal-infos and test in apps/nurture_app.

Bridge run #75 passed completely on 2026-12-04: https://github.com/srgtcauliflour/project-nurture/actions/runs/47319393452. The next run validates generated Rust compilation and Cargokit scaffold generation across all five platforms.

## Risks and gaps

1. No foundation model selected; benchmark and verify redistribution rights first.
2. Native Flutter platform runners and generated Rust bridge are not yet created.
3. SQLite persistence is implemented in Rust but not yet wired into the Flutter app.
4. Full source-backed memory schema and learning pipeline are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.
7. Reset currently deletes the companion row only; future reset must cascade through all owner data after confirmation.

## Next actions

1. Validate the FRB Cargokit integration command and archive its generated scaffold for all five targets.
2. Commit the reproducible native build scaffold and generated Rust FFI source; ensure `Cargo.lock` is committed.
3. Add a Flutter startup repository adapter and first-launch birth screen backed by the local SQLite store; test restart restoration and duplicate prevention.
4. Build native libraries on CI for Android, iOS, Windows, macOS and Linux; add an iOS simulator build before device IPA packaging.
5. Benchmark bundled model candidates on the iPhone 17 Pro Max and a 16 GB CPU desktop; record licence evidence.

## Working rules

Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
