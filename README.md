# Project Nurture

A private, offline-first AI companion that grows through owner-directed education, persistent memory, voice interaction and adaptive visual development.

> **Status:** M0 repository foundation is in place. M1 is underway: the Rust core now has a SQLite-backed companion repository and schema migration. No model weights are included yet; model selection is gated on device benchmarks and redistribution-licence review.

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
- Rust workspace and platform-independent companion domain types.
- SQLite repository with versioned migration, persistent companion identity and database-enforced single-companion constraint.
- Unit tests for empty installation, birth, one-companion enforcement, persistence across reopen and explicit reset.
- Flutter application shell and widget test.
- GitHub Actions checks for Rust formatting/tests/Clippy and Flutter analysis/widget tests.
- Product, architecture, privacy, memory, learning, voice and handoff documentation.

Not yet implemented:
- Generated Flutter/Rust bridge and app-level persistent birth flow.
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

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Flutter application:

```sh
cd apps/nurture_app
flutter pub get
flutter analyze --fatal-infos
flutter test
```

The app shell intentionally does not pretend that inference, speech or the companion habitat are implemented yet. Those arrive in staged milestones.

## Model and asset policy

Every distributed model, tokenizer, embedding model, speech model and voice must have a recorded upstream source, version, checksum, licence, attribution and explicit redistribution permission. CI/release policy must reject incomplete model manifests. Do not commit private user learning materials, generated personal memories, voice recordings or signing credentials.

## Licence

Apache License 2.0. See [LICENSE](LICENSE).
