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
- [ ] Application-service tests for empty first launch, generated ID birth, duplicate prevention, restart restoration and invalid names (implemented; awaiting CI execution).
- [x] Flutter application shell and widget test.
- [x] GitHub Actions: Rust formatting, unit tests and Clippy passed on bridge run #64; Flutter code generation and dependency resolution passed. Flutter analysis failed only on the Flutter 3.50 deprecation of `package:flutter/material.dart`; the app is now migrated to `material_ui`, and the corrected run is pending.
- [x] Product, architecture, implementation, memory, learning, voice, privacy and acceptance docs.
- [ ] Commit the generated Cargo.lock to the repository. CI currently generates it and runs locked checks; the lockfile is available as the cargo-lockfile artifact.
- [x] Flutter-facing Rust bridge API functions added in `crates/nurture-api/src/api.rs` for store initialisation, lookup and birth.
- [x] Flutter shell now uses the standard Flutter Material library; removed the unused third-party UI package.
- [x] Generated Dart bindings committed under `apps/nurture_app/lib/src/rust/` (FRB 2.13.0); CI generation produced the matching bindings artifact.
- [x] Flutter Material UI migrated to standalone `material_ui` 1.12.0 after Flutter 3.50 made the in-SDK Material library deprecated.
- [ ] Generated Rust FFI module, native library integration and app-level persistent birth flow. CI now archives `crates/nurture-api/src/frb_generated.rs` for review; platform linking remains unimplemented.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture

Flutter UI → flutter_rust_bridge (API module implemented; generated Dart bindings pending) → `nurture-api` → Rust domain core → local storage/model/speech adapters. No networking, model inference or UI dependencies belong in the domain core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## Persistence contract

The SQLite companion table has a singleton primary key with CHECK(singleton = 1), so the database—not merely an in-memory guard—rejects a second companion. Migration version is recorded with PRAGMA user_version. The repository supports open(path), in_memory(), create, get and reset. Reset is a low-level primitive; any UI must require explicit confirmation and clearly explain that companion data will be destroyed.

The current schema stores identity, birth timestamp, lifecycle stage and initial development counters. It does not yet store memories, conversation history, personality, imported sources or visual evolution.

## CI

Workflow: .github/workflows/ci.yml. Rust checks: cargo fmt --all -- --check, cargo generate-lockfile, cargo test --workspace --locked, cargo clippy --workspace --all-targets --locked -- -D warnings. Flutter checks: pub get, analyze --fatal-infos and test in apps/nurture_app.

Bridge run #64: Rust job passed; Flutter code generation and pub get passed, then analysis failed on the now-fixed Material import deprecation. Workflow link: https://github.com/srgtcauliflour/project-nurture/actions/runs/47318214922. The post-migration run is pending.

## Risks and gaps

1. No foundation model selected; benchmark and verify redistribution rights first.
2. Native Flutter platform runners and generated Rust bridge are not yet created.
3. SQLite persistence is implemented in Rust but not yet wired into the Flutter app.
4. Full source-backed memory schema and learning pipeline are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.
7. Reset currently deletes the companion row only; future reset must cascade through all owner data after confirmation.

## Next actions

1. Validate the Material UI migration with a fresh full CI run.
2. Retrieve and commit the generated Rust FFI module from the new CI artifact, then establish reproducible native library builds.
3. Add the Flutter startup repository adapter and first-launch birth screen backed by the local SQLite store; test restart restoration and duplicate prevention.
4. Generate all five Flutter platform runners and validate native builds.
5. Commit the complete generated Cargo.lock from a clean workspace resolution.
6. Benchmark bundled model candidates on iPhone 17 Pro Max and a 16 GB CPU desktop; record licence evidence.

## Working rules

Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
