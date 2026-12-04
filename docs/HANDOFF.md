# Project Nurture — AI Handoff

Last updated: 2026-12-04. Repository: https://github.com/srgtcauliflour/project-nurture. Current milestone: M1 — persistent companion birth and Flutter/Rust native integration.

## Locked decisions

Minimal birth; memory-centric learning; adaptive appearance; iOS/Android/Windows/macOS/Linux; independent curiosity within owner permissions; ambitious phased scope; bundled foundational model; offline voice; one active companion per installation.

## Important truth

The pretrained foundation model has general prior knowledge. Owner-specific personal memory starts empty. Never describe the model as literally untrained. Distinguish model prior, owner-taught knowledge and unverified conversational content.

## Current implementation

- [x] Apache-2.0 licence and README.
- [x] Rust workspace and nurture-core domain foundation.
- [x] SQLite-backed CompanionRepository with schema migration version 1 and database-enforced single-companion identity.
- [x] `nurture-api` application service and Flutter Rust Bridge functions for store initialisation, lookup and birth.
- [x] Generated Dart bindings and Rust FFI committed.
- [x] Rust application-service tests for first launch, birth, duplicate prevention, restart restoration and invalid names.
- [x] Flutter birth screen, companion home screen, Rust-backed local store adapter and injectable `CompanionStore` boundary.
- [x] Widget tests for first launch, birth, restored identity and blank-name prevention; run #89 passed Flutter analysis and widget tests.
- [x] Cargokit integration and platform runners committed for Android, iOS, Linux, macOS and Windows.
- [x] Cargo.lock committed and generated native integration synchronised by CI.
- [x] Run #89 passed Rust formatting, tests, Clippy, Flutter analysis and widget tests.
- [x] Run #90 Android ARM64 APK build command completed successfully.
- [ ] Native Rust library artifact packaging verified on Android and iOS. Run #90 iOS simulator build failed because Cargokit looked for a hyphenated library filename, while Cargo emits the underscore-normalised Rust library filename.
- [ ] Validate the Cargokit filename-normalization fix with Dart unit tests and fresh iOS/Android builds. Run #91 confirmed the source patch survives bridge integration; app analysis and all four widget tests passed, but the standalone Dart test command failed before executing tests because the Dart CLI could not locate Flutter's `frontend_server.dart.snapshot`. CI now runs the package tests with `flutter test`.
- [ ] Verify the complete birth flow on a physical iPhone and produce a signed IPA.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture

Flutter UI → injectable Dart CompanionStore → flutter_rust_bridge 2.13.0 → `nurture-api` → Rust domain core → SQLite local storage. The app writes its database under the OS application-support directory. Cargokit builds the Rust crate for native targets. No networking, model inference or UI dependencies belong in the domain core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## Persistence contract

The SQLite companion table has a singleton primary key with CHECK(singleton = 1), so the database—not merely an in-memory guard—rejects a second companion. Migration version is recorded with PRAGMA user_version. The repository supports open(path), in_memory(), create, get and reset. Reset is a low-level primitive; any UI must require explicit confirmation and clearly explain that companion data will be destroyed.

The current schema stores identity, birth timestamp, lifecycle stage and initial development counters. It does not yet store memories, conversation history, personality, imported sources or visual evolution.

## Native build integration and Cargokit

The Flutter Rust Bridge integration vendors Cargokit under `apps/nurture_app/rust_builder/cargokit`. Its build tool parses Cargo package names and uses them to find platform library artifacts. Cargo preserves the package selector (for example, `nurture-api`) but normalises the produced Rust library filename to `libnurture_api.a` / `libnurture_api.so`. Cargokit previously used the package selector unchanged when looking up files, causing the iOS simulator build to fail with “Unable to find bundle for dynamic library”. The fix adds a separate `CrateInfo.libraryName` (hyphens converted to underscores), keeps `packageName` unchanged for `cargo -p`, and uses `libraryName` for artifact discovery. Dart regression tests cover both hyphenated and already-normalised package names.

## CI

Workflow: `.github/workflows/ci.yml`.

- Rust: `cargo fmt --all -- --check`, `cargo generate-lockfile`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Flutter: FRB/Cargokit integration, generated platform runners, Dart bridge generation, `flutter pub get`, `flutter analyze --fatal-infos`, `flutter test`.
- Cargokit: Dart unit tests for Cargo package name vs Rust library artifact filename.
- Native: Android ARM64 debug APK, iOS simulator app, unsigned iOS device app.
- Sync: after Rust and Flutter checks pass on main, generated scaffold, Rust FFI and Cargo.lock are committed and a clean verification run is dispatched.

Run #89 passed: https://github.com/srgtcauliflour/project-nurture/actions/runs/47326305456.
Run #90: Rust and Flutter jobs passed; Android ARM64 APK command passed; iOS simulator build failed during Cargokit artifact lookup.
Run #91: Rust checks passed; Flutter analysis and all four app widget tests passed. Cargokit regression tests failed to start because `dart test` attempted to use a Flutter SDK snapshot unavailable to the raw Dart invocation. Inspection confirmed the Cargokit patch was not overwritten by integration. The workflow test command is being changed to `flutter pub get && flutter test`. Native builds were skipped because the Flutter job failed.

## Risks and gaps

1. No foundation model selected; benchmark and verify redistribution rights first.
2. Native Rust artifact packaging is not fully verified until iOS/Android builds pass after the filename fix.
3. Rust-backed app startup and birth UI are not yet validated on a physical device.
4. Full source-backed memory schema and learning pipeline are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.
7. Reset currently deletes the companion row only; future reset must cascade through all owner data after confirmation.

## Next actions

1. Confirm the Cargokit unit tests run through Flutter's test runner and pass.
2. Re-run Android ARM64 and iOS simulator/device native builds; inspect produced artifacts, including the Android APK's `lib/arm64-v8a/libnurture_api.so`.
3. Validate first-launch birth and restart restoration on a physical iPhone and produce a signed IPA.
4. Benchmark bundled model candidates on the iPhone 17 Pro Max and a 16 GB CPU desktop; record licence evidence.
5. Begin M2 source-backed memory/learning schema and ingestion pipeline after M1 native integration is stable.

## Working rules

Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
