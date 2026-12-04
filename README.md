# Project Nurture

A private, offline-first AI companion that grows through owner-directed education, persistent memory, voice interaction and adaptive visual development.

> **Status:** M0 is complete. M1 has a Rust SQLite identity store, Flutter/Rust bridge, first-launch birth flow and committed Cargokit/native runner scaffolding for all five platforms. Run #89 passed Rust and Flutter validation. Run #90 exposed a Cargokit artifact lookup failure on iOS. The package/library naming fix is committed; run #91 confirmed Rust checks, Flutter analysis and all four app widget tests pass, but its dedicated Cargokit test step failed because the raw Dart CLI could not locate a Flutter SDK snapshot. CI is being changed to invoke that Dart package through Flutter's test runner before native builds are re-attempted. No model weights are included; model selection remains gated on device benchmarks and redistribution-licence review.

## Product commitments

- One active companion per installation, enforced in persistent storage.
- The foundational language model is bundled with the application; first launch must work offline.
- Personal memory starts empty even though the bundled pretrained model has general prior knowledge.
- Offline text and voice interaction are first-class capabilities.
- The companion learns through explicit source ingestion, memory formation, retrieval and consolidation. MVP learning does not silently retrain model weights.
- The owner controls imported data, microphone access, backups, deletion and any future network use.
- The shared intelligence core is cross-platform and independent of the UI.

## Planned platform targets

- iOS (ARM64)
- Android (ARM64)
- Windows (x64)
- macOS (Apple Silicon)
- Linux (x64)

## Repository status

Implemented:
- Rust workspace with a platform-independent domain core and a UI-facing application service (`nurture-api`).
- SQLite repository with schema migration, persistent companion identity and database-enforced single-companion constraint.
- Application service for first-launch lookup and companion creation, with generated installation-local IDs and no destructive reset exposed to the UI.
- Flutter Rust Bridge API module with local-store initialisation, companion lookup and companion creation; generated Dart bindings are committed under `apps/nurture_app/lib/src/rust/`.
- Flutter birth flow, local-store adapter and companion home screen; UI tests use an injected fake store so they do not require native libraries.
- Tests for empty installation, birth, one-companion enforcement, persistence across reopen and explicit reset.
- GitHub Actions checks for Rust formatting/tests/Clippy and Flutter analysis/widget tests.
- Product, architecture, privacy, memory, learning, voice, acceptance and handoff documentation.

In progress:
- Native Android/iOS builds are in CI. Android APK compilation passed in run #90; iOS simulator compilation exposed and is being fixed for a Cargokit library artifact-name mismatch.

Not yet implemented:
- Signed IPA packaging and physical-device validation.
- Bundled language model, inference runtime and model qualification.
- Offline ASR/TTS assets and runtime.
- Full learning/memory ingestion pipeline and habitat experience.

## Documentation

- [Product specification](docs/PRODUCT_SPEC.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Implementation blueprint](docs/IMPLEMENTATION_BLUEPRINT.md)
- [Privacy and security](docs/PRIVACY_SECURITY.md)
- [Memory system](docs/MEMORY_SYSTEM.md)
- [Learning engine](docs/LEARNING_ENGINE.md)
- [Voice system](docs/VOICE_SYSTEM.md)
- [Acceptance tests](docs/ACCEPTANCE_TESTS.md)
- [Handoff](docs/HANDOFF.md)

## Development

Rust core:

~~~sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
~~~

Flutter application:

~~~sh
cd apps/nurture_app
flutter_rust_bridge_codegen integrate --rust-crate-name nurture_api --rust-crate-dir ../../crates/nurture-api --platforms android,ios,linux,macos,windows --no-write-lib --no-integration-test --skip-fvm-install
flutter create --platforms=android,ios,linux,macos,windows --org com.srgtcauliflour .
flutter pub get
flutter analyze --fatal-infos
flutter test
~~~

CI performs this integration and, after Flutter and Rust validation pass, commits generated Cargokit, platform runner, Rust FFI and Cargo.lock changes to `main`. The commit triggers a clean follow-up CI run. Bridge generation runs once in the Flutter job; the Rust job compiles the checked-in generated FFI directly. Native build jobs compile an Android ARM64 debug APK, an iOS simulator app and an unsigned iOS device app using the Xcode 27 runner. Cargokit artifact-name normalization is covered by dedicated Dart unit tests, run through `flutter test` so the Flutter-managed Dart SDK is used consistently.

The app opens the installation-local SQLite store through Rust, displays the birth flow when no companion exists, and restores an existing companion on later launches. It intentionally does not pretend that inference, speech or the companion habitat are implemented yet.

## Model and asset policy

Every distributed model, tokenizer, embedding model, speech model and voice must have a recorded upstream source, version, checksum, licence, attribution and explicit redistribution permission. CI/release policy must reject incomplete model manifests. Do not commit private user learning materials, generated personal memories, voice recordings or signing credentials.

## Licence

Apache License 2.0. See [LICENSE](LICENSE).
