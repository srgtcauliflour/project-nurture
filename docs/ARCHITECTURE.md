# Architecture

Flutter is the presentation layer. A Rust domain core owns companion identity, memory semantics, learning orchestration, personality, curiosity, lifecycle, evolution, privacy policy and portable data contracts. Native adapters provide acceleration, secure storage, audio I/O and file access through narrow interfaces.

    Flutter application (five platform targets)
             | flutter_rust_bridge 2.13.0 (Dart bindings committed; Rust FFI generated)
             v
    Dart CompanionStore boundary (testable adapter contract)
             |
             v
    Rust application API (nurture-api; SQLite startup, lookup and birth)
             |
             v
    Rust domain core
      identity / lifecycle / memory / learning / knowledge
      personality / curiosity / inference and speech contracts
      privacy / export / migration
             |
             +-- SQLite local repository (identity persistence implemented)
             +-- encrypted local document/memory store (planned)
             +-- bundled model and speech assets (planned)
             +-- platform capability adapters (planned)

The strict-offline domain core has no network path.

## Technology choices and candidates

- UI: Flutter/Dart — selected; companion birth and restoration UI implemented with an injectable store boundary.
- Domain core: Rust — selected; foundation and SQLite identity repository implemented.
- SQLite: rusqlite with bundled SQLite — implemented for companion identity. Full schema migrations remain future work.
- Application API: `nurture-api` — implemented first-launch lookup and create service; destructive reset is intentionally not exposed.
- Dart/Rust bridge: flutter_rust_bridge 2.13.0 — Rust API, Dart bindings, Rust FFI module and Cargokit plugin committed; platform runner projects generated for five targets. Android ARM64 APK compilation command passed in run #90, but its packaged native library still needs inspection. iOS simulator compilation found a Cargokit artifact lookup mismatch: Cargo package identifiers retain hyphens, but Rust library artifact filenames normalise them to underscores. The vendored adapter now exposes both names explicitly. Run #91 confirmed the patch survives bridge integration; app analysis and four widget tests passed. The standalone Cargokit regression test then failed at test-runner startup because raw `dart test` could not locate the Flutter SDK snapshot. CI now invokes it via `flutter test`; native builds remain gated on this test passing.
- Local LLM: llama.cpp with GGUF — candidate, model not selected.
- Semantic retrieval: local embeddings and vector index — pending benchmark.
- Speech: sherpa-onnx first candidate; whisper.cpp ASR fallback — pending qualification.
- Encryption: SQLCipher or validated equivalent — pending integration and platform-key design.
- CI: GitHub Actions — Rust and Flutter checks scaffolded.

Pin dependencies only after a vertical slice proves cross-platform compatibility. Runtime licences do not grant rights to redistribute model weights or voice assets.

## Domain boundaries

Identity; inference; memory; learning; knowledge; personality; curiosity; lifecycle/evolution; speech; security/export. Inference returns generated text and structured proposals but cannot directly mutate persistent memory. Learning validates provenance before storing facts.

## Persistence

The current SQLite v1 schema stores one companion row. A singleton primary key constrained to the value 1 enforces exactly zero or one active companion. Migration version is tracked by PRAGMA user_version. Repository operations are create, get and explicit reset. Reset must never be exposed without a destructive confirmation. Future migrations add sources, chunks, memories, concepts, relationships, conversations and learning jobs.

## Target APIs

create_companion(name), get_companion(), send_message(message), start_voice_session(), stop_voice_session(), import_learning_source(source), get_memories(query), get_brain_map(), get_development_profile(), export_companion() and restore_companion(archive).

## Learning job events

IMPORT_STARTED, DOCUMENT_EXTRACTED, CONCEPTS_IDENTIFIED, MEMORIES_CREATED, RELATIONSHIPS_ESTABLISHED, ASSESSMENT_COMPLETED and IMPORT_FINISHED.

## Hardware targets

iOS ARM64, Android ARM64, Windows x64, macOS Apple Silicon and Linux x64. CPU fallback is required; acceleration must not change memory or personality semantics.
