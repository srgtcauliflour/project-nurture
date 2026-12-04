# Project Nurture

A private, offline-first AI companion that grows through owner-directed education, persistent memory, voice interaction and adaptive visual development.

> **Status:** Architecture and repository foundation in progress. No model weights are included yet; model selection is gated on device benchmarks and redistribution-licence review.

## Product commitments

- One active companion per installation.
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

The initial milestone establishes the Rust core workspace, Flutter application shell, architecture/product documentation, data contracts and CI. Model and speech assets will be added only after hardware qualification and licence verification.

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

## Development (initial scaffold)

Rust core:

```sh
cargo fmt --all -- --check
cargo test --workspace
```

Flutter application (requires Flutter SDK):

```sh
cd apps/nurture_app
flutter pub get
flutter analyze
flutter test
```

The app shell intentionally does not pretend that inference, persistent memory, speech or the companion habitat are implemented yet. Those arrive in the staged milestones described in the blueprint.

## Model and asset policy

Every distributed model, tokenizer, embedding model, speech model and voice must have a recorded upstream source, version, checksum, licence, attribution and explicit redistribution permission. CI rejects incomplete model manifests. Do not commit private user learning materials, generated personal memories, voice recordings or signing credentials.

## Licence

Apache License 2.0. See [LICENSE](LICENSE).
