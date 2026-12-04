# Project Nurture — AI Handoff

Last updated: 2026-12-04. Repository: https://github.com/srgtcauliflour/project-nurture. Current milestone: M0 — Repository foundation.

## Locked decisions
Minimal birth; memory-centric learning; adaptive appearance; iOS/Android/Windows/macOS/Linux; independent curiosity within owner permissions; ambitious phased scope; bundled foundational model; offline voice; one active companion per installation.

## Important truth
The pretrained foundation model has general prior knowledge. Owner-specific personal memory starts empty. Never describe the model as literally untrained. Distinguish model prior, owner-taught knowledge and unverified conversational content.

## Current implementation
- [x] Project README and Apache-2.0 licence.
- [x] Rust workspace and nurture-core foundation crate.
- [x] In-memory single-companion slot, validation and unit tests.
- [x] Empty personal-memory domain type.
- [x] Flutter application shell and widget test.
- [x] Initial Rust/Flutter GitHub Actions CI.
- [x] Product, architecture, implementation, memory, learning, voice, privacy and acceptance-test docs.
- [ ] Durable SQLite storage and migrations.
- [ ] Generated Flutter/Rust bridge.
- [ ] Bundled model and local inference.
- [ ] Offline speech assets/runtime.

## Architecture
Flutter UI → flutter_rust_bridge → Rust domain core → local storage/model/speech adapters. No network client in the strict-offline core. Model and speech engines remain replaceable. Model weights and voice data require independent licence audits.

## CI commands
cargo fmt --all -- --check; cargo test --workspace; cargo clippy --workspace --all-targets -- -D warnings; Flutter pub get/analyze/test in apps/nurture_app.

## Risks and gaps
1. No foundation model selected; benchmark and verify commercial redistribution rights first.
2. Native Flutter platform runners and generated Rust bridge are not yet created.
3. Companion slot is in-memory; transactional persistent enforcement is M1.
4. Memory type is a domain placeholder; full source-backed records and schema are M2.
5. sherpa-onnx and llama.cpp are candidates, not integrated dependencies.
6. Native dependency versions require cross-platform validation before pinning.

## Next actions
1. Get CI green and fix code rather than weaken checks.
2. Add SQLite schema/migrations and a database-level single-companion constraint.
3. Integrate flutter_rust_bridge and a Dart-to-Rust identity call.
4. Generate all five Flutter platform runners and validate builds.
5. Benchmark bundled model candidates on iPhone 17 Pro Max and 16 GB CPU desktop; record licence evidence.
6. Integrate local inference only after qualification.

## Working rules
Read this file before every implementation session. Update it and README after every meaningful change. Never claim planned tests passed. Keep CI strict. Never commit user learning materials, memories, recordings, p12 files, certificates or API keys.
