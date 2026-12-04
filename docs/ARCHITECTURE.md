# Architecture

Flutter is the presentation layer. A Rust domain core owns companion identity, memory semantics, learning orchestration, personality, curiosity, lifecycle, evolution, privacy policy and portable data contracts. Native adapters provide acceleration, secure storage, audio I/O and file access through narrow interfaces.

    Flutter application (five platform targets)
             | flutter_rust_bridge (generated boundary)
             v
    Rust domain core
      identity / lifecycle / memory / learning / knowledge
      personality / curiosity / inference and speech contracts
      privacy / export / migration
             |
             +-- encrypted local database and document store
             +-- bundled model and speech assets
             +-- platform capability adapters

The strict-offline domain core has no network path.

## Technology candidates
- UI: Flutter/Dart — selected; native runner generation remains future work.
- Domain core: Rust — selected; foundation crate scaffolded.
- Dart/Rust bridge: flutter_rust_bridge 2.x — candidate, not integrated.
- Local LLM: llama.cpp with GGUF — candidate, model not selected.
- Persistence: SQLite + FTS5 and encrypted SQLite — candidate.
- Semantic retrieval: local embeddings and vector index — pending benchmark.
- Speech: sherpa-onnx first candidate; whisper.cpp ASR fallback — pending qualification.
- CI: GitHub Actions — initial Rust and Flutter checks scaffolded.

Pin dependencies only after a vertical slice proves cross-platform compatibility. Runtime licences do not grant rights to redistribute model weights or voice assets.

## Domain boundaries
Identity; inference; memory; learning; knowledge; personality; curiosity; lifecycle/evolution; speech; security/export. Inference returns generated text and structured proposals but cannot directly mutate persistent memory. Learning validates provenance before storing facts.

## Target APIs
create_companion(name), get_companion(), send_message(message), start_voice_session(), stop_voice_session(), import_learning_source(source), get_memories(query), get_brain_map(), get_development_profile(), export_companion() and restore_companion(archive).

Imports emit timestamped job events: IMPORT_STARTED, DOCUMENT_EXTRACTED, CONCEPTS_IDENTIFIED, MEMORIES_CREATED, RELATIONSHIPS_ESTABLISHED, ASSESSMENT_COMPLETED and IMPORT_FINISHED.

## Persistence principles
SQLite is authoritative metadata storage. Every schema change has a migration. Source files, extracted text and derived memories are separate. Memory retains source ID and location. Source deletion offers a choice about derived memories. Durable transactional enforcement of one companion is required in M1; the current Rust slot is only an in-memory domain prototype.

## Hardware targets
iOS ARM64, Android ARM64, Windows x64, macOS Apple Silicon and Linux x64. CPU fallback is required; acceleration must not change memory or personality semantics.
