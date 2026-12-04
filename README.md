# Project Nurture

A private, offline-first AI companion that grows through owner-directed education, persistent memory, voice interaction and adaptive visual development.

> **Status:** M0 is complete. M1 is underway. The Rust core now has a SQLite-backed companion repository with database-enforced single-companion identity. The latest complete GitHub Actions run passed Rust formatting, tests, Clippy, Flutter analysis and Flutter widget tests. No model weights are included yet; model selection is gated on device benchmarks and redistribution-licence review.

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
- Create, read and explicit reset operations.
- Tests for empty installation, birth, one-companion enforcement, persistence across reopen and explicit reset.
- Application-service tests for first launch, birth, duplicate prevention, restart restoration and invalid names.
- Flutter application shell and widget test.
- GitHub Actions checks for Rust formatting/tests/Clippy and Flutter analysis/widget tests.
- Product, architecture, privacy, memory, learning, voice, acceptance and handoff documentation.

Not yet implemented:
- Generated Flutter/Rust bridge and app-level persistent birth flow. The `nurture-api` service boundary is now ready to be wrapped.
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
flutter pub get
flutter analyze --fatal-infos
flutter test
~~~

The CI workflow regenerates and validates the Rust dependency lockfile before running locked tests. The generated lockfile is currently retained as a CI artifact and still needs to be committed to the repository.

The app shell intentionally does not pretend that inference, speech or the companion habitat are implemented yet. Those arrive in staged milestones.

## Model and asset policy

Every distributed model, tokenizer, embedding model, speech model and voice must have a recorded upstream source, version, checksum, licence, attribution and explicit redistribution permission. CI/release policy must reject incomplete model manifests. Do not commit private user learning materials, generated personal memories, voice recordings or signing credentials.

## Licence

Apache License 2.0. See [LICENSE](LICENSE).
