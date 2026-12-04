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
- [x] Tests for empty DB, birth, duplicate companion, restart persistence, blank identity rejection and explicit reset.
- [x] Application-service tests for first launch, birth, duplicate prevention, restart restoration and invalid names (Rust CI run #82 passed).
- [x] Flutter Rust Bridge API functions for store initialisation, lookup and birth.
- [x] Generated Dart bindings committed under `apps/nurture_app/lib/src/rust/`.
- [x] Generated Rust FFI module is regenerated and compiled by CI.
- [x] Five-platform Cargokit integration command completes and archives a scaffold artifact in CI (run #82).
- [x] Flutter birth screen, companion home screen and store abstraction added; widget tests cover first launch, birth, restored identity and blank-name prevention (run pending).
- [x] Rust-backed Flutter store adapter added using the application support directory and local SQLite database path (native runtime build pending).
- [ ] Commit the generated Cargokit plugin scaffold and Cargo.lock to the repository.
- [ ] Verify native Rust library builds on iOS/Android and other target platforms.
- [ ] Verify the complete birth flow on a physical iPhone and produce a signed IPA.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture

Flutter UI → injectable Dart CompanionStore → flutter_rust_bridge 2.13.0 → `nurture-api` → Rust domain core → SQLite local storage. The app writes its database under the OS application-support directory. No networking, model inference or UI dependencies belong in the domain core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## Persistence contract

The SQLite companion table has a singleton primary key with CHECK(singleton = 1), so the database—not merely an in-memory guard—rejects a second companion. Migration version is recorded with PRAGMA user_version. The repository supports open(path), in_memory(), create, get and reset. Reset is a low-level primitive; any UI must require explicit confirmation and clearly explain that companion data will be destroyed.

The current schema stores identity, birth timestamp, lifecycle stage and initial development counters. It does not yet store memories, conversation history, personality, imported sources or visual evolution.

## CI

Workflow: .github/workflows/ci.yml. Rust checks: cargo fmt --all -- --check, cargo generate-lockfile, cargo test --workspace --locked, cargo clippy --workspace --all-targets --locked -- -D warnings. Flutter checks: FRB integration and code generation, pub get, analyze --fatal-infos and test.

Run #82 passed both jobs: Rust formatting, tests, Clippy and generated FFI; Flutter Cargokit integration scaffold generation, dependency resolution, analysis and widget tests for the baseline before the new birth UI. Run: https://github.com/srgtcauliflour/project-nurture/actions/runs/47322101919. The current birth-flow commit awaits validation.

## Risks and gaps

1. No foundation model selected; benchmark and verify redistribution rights first.
2. Native plugin scaffold is generated in CI but not committed; platform runner projects and native builds remain unverified.
3. The new Rust-backed app startup and birth UI are implemented but not yet validated by CI or on-device.
4. Full source-backed memory schema and learning pipeline are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.
7. Reset currently deletes the companion row only; future reset must cascade through all owner data after confirmation.

## Next actions

1. Run CI on the new Flutter birth flow and fix any analyzer/test failures.
2. Commit the reproducible Cargokit plugin scaffold, generated Rust FFI source and Cargo.lock.
3. Add platform runner projects and build an iOS simulator app plus Android debug APK.
4. Verify first-launch birth, restart restoration and duplicate prevention on target devices.
5. Benchmark bundled model candidates on the iPhone 17 Pro Max and a 16 GB CPU desktop; record licence evidence.

## Working rules

Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
