# Project Nurture — AI Handoff

Last updated: 2026-12-04. Repository: https://github.com/srgtcauliflour/project-nurture. Current milestone: M1 — persistent companion birth and Flutter/Rust integration.

## Locked decisions

Minimal birth; memory-centric learning; adaptive appearance; iOS/Android/Windows/macOS/Linux; independent curiosity within owner permissions; ambitious phased scope; bundled foundational model; offline voice; one active companion per installation.

## Important truth

The pretrained foundation model has general prior knowledge. Owner-specific personal memory starts empty. Never describe the model as literally untrained. Distinguish model prior, owner-taught knowledge and unverified conversational content.

## Current implementation

- [x] Apache-2.0 licence and README.
- [x] Rust workspace and nurture-core domain foundation.
- [x] SQLite-backed CompanionRepository with schema migration version 1 and database-enforced single-companion identity.
- [x] `nurture-api` application service and Flutter Rust Bridge functions for store initialisation, lookup and birth.
- [x] Generated Dart bindings committed under `apps/nurture_app/lib/src/rust/`.
- [x] Rust application-service tests for first launch, birth, duplicate prevention, restart restoration and invalid names (run #82 passed).
- [x] Flutter birth screen, companion home screen and injectable `CompanionStore` boundary.
- [x] Rust-backed Flutter store adapter using the application-support directory and local SQLite database path.
- [x] Widget tests for first launch, birth, restored identity and blank-name prevention; the missing Material UI test import was fixed after run #83. Run #85 passed analysis but found a short-screen overflow in the birth layout and the test did not scroll the button into view; both are fixed in the current commit (validation pending).
- [x] CI generates Cargokit integration and bridge sources; run #87 validated all five platform outputs and the sync job committed them.
- [x] Verify birth-flow widget tests and app analysis on CI (run #87 Flutter job passed; all four widget tests green).
- [x] Commit generated Cargokit plugin, platform runners, generated Rust FFI and Cargo.lock (sync commit c9f820e).
- [ ] Verify native Rust library builds on iOS/Android through the new native-build CI job (first run pending).
- [ ] Verify the complete birth flow on a physical iPhone and produce a signed IPA. CI now produces unsigned iOS device output; signing and device validation remain pending.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture

Flutter UI → injectable Dart CompanionStore → flutter_rust_bridge 2.13.0 → `nurture-api` → Rust domain core → SQLite local storage. The app writes its database under the OS application-support directory. No networking, model inference or UI dependencies belong in the domain core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## Persistence contract

The SQLite companion table has a singleton primary key with CHECK(singleton = 1), so the database—not merely an in-memory guard—rejects a second companion. Migration version is recorded with PRAGMA user_version. The repository supports open(path), in_memory(), create, get and reset. Reset is a low-level primitive; any UI must require explicit confirmation and clearly explain that companion data will be destroyed.

The current schema stores identity, birth timestamp, lifecycle stage and initial development counters. It does not yet store memories, conversation history, personality, imported sources or visual evolution.

## CI

Workflow: .github/workflows/ci.yml. Rust checks: cargo fmt --all -- --check, cargo generate-lockfile, cargo test --workspace --locked, cargo clippy --workspace --all-targets --locked -- -D warnings. Flutter checks: generate platform runners, FRB/Cargokit integration and code generation, pub get, analyze --fatal-infos and widget tests. After both jobs pass on a push to main, the sync job commits generated build integration, Rust FFI and Cargo.lock, then dispatches a clean verification run.

Run #82 passed the baseline. Runs #83–86 exposed and resolved the missing UI test import, platform generation ordering, compact-screen overflow and birth-button interaction. Run #87 passed both Rust and Flutter jobs, including all four widget tests; the sync job committed generated native scaffolding, Rust FFI and Cargo.lock (commit c9f820e). Run #88 is the clean follow-up verification: Flutter analysis and tests passed; the Rust job is still running its redundant codegen step. The workflow is being simplified so bridge generation happens once in Flutter and Rust checks compile the committed FFI directly.

## Risks and gaps

1. No foundation model selected; benchmark and verify redistribution rights first.
2. Generated platform runners and Cargokit integration are not yet checked in; the new CI sync job will commit them after successful checks.
3. Rust-backed app startup and birth UI are implemented but not yet validated on a physical device.
4. Full source-backed memory schema and learning pipeline are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.
7. Reset currently deletes the companion row only; future reset must cascade through all owner data after confirmation.

## Next actions

1. Verify that Cargokit integration followed by platform runner generation resolves the local plugin and that the birth-flow widget tests pass in CI.
2. Allow the post-check sync job to commit generated native scaffolding, Rust FFI and Cargo.lock; verify the clean follow-up run.
3. Build iOS simulator and Android debug targets, then validate first-launch birth and restart restoration.
4. Produce and test a signed IPA on the iPhone 17 Pro Max.
5. Benchmark bundled model candidates on the iPhone 17 Pro Max and a 16 GB CPU desktop; record licence evidence.

## Working rules

Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
