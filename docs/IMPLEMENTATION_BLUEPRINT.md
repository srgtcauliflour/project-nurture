# Implementation Blueprint

## Repository structure
- apps/nurture_app: Flutter UI, assets and widget tests.
- crates: Rust shared core and domain modules.
- native: llama.cpp, sherpa-onnx and platform adapters when integrated.
- assets/model-manifests: model provenance, licences and checksums.
- schemas: companion, memory, learning-event and export contracts.
- integration_tests and benchmarks: offline, learning, voice, persistence and hardware qualification.
- docs and .github/workflows: documentation and CI.

The initial commit establishes a minimal workspace and app shell. Split domain crates only when stable contracts justify the boundary; avoid empty placeholder crates.

## Dependency plan
Flutter stable/Dart; Rust stable; flutter_rust_bridge 2.x; llama.cpp + GGUF; SQLite + FTS5 with SQLCipher or validated equivalent; local embeddings; sherpa-onnx for ASR/TTS/VAD; platform secure storage. Versions remain candidates until cross-platform validation.

## Model qualification gate
No foundation model has been selected. Evaluate redistribution rights, tokenizer and weight licences, quality, context length, peak memory, cold start, first-token latency, sustained tokens/sec, thermal behaviour, battery and CPU fallback. Benchmark on iPhone 17 Pro Max and a representative 16 GB CPU desktop. Bundle a minimal model and speech assets so first launch works offline. Larger optional models must never be required for core use.

## Milestones
M0 Repository foundation: workspace, app shell, docs, CI and domain invariants.
M1 Birth and bundled inference: durable single identity, migrations, model manifest, local inference and text chat.
M2 Memory and education: local document ingestion, provenance, retrieval, concept graph, contradiction and deletion workflows.
M3 Voice and personality: offline ASR/TTS/VAD, shared text/voice memory, personality and curiosity.
M4 Habitat and evolution: animated habitat, wellbeing, milestones, adaptive appearance and journal.
M5 Assessment and portability: cognitive/educational/creativity assessment, brain visualisation and encrypted export/restore.
M6 Community and advanced capabilities: anonymous opt-in leaderboard, challenges and advanced learning.

## Engineering rules
Intelligence belongs in Rust, not UI state. The UI cannot bypass single-companion rules. Strict-offline core has no network dependency. Models are licensed separately from runtimes. Every schema change has a migration. Raw voice is not retained by default. Every milestone updates README and HANDOFF. Features are complete only after relevant acceptance tests pass.
