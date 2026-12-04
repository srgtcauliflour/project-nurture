# Project Nurture — Product Specification

Status: Baseline specification, version 0.1.0. Date: 2026-12-04.

## Vision
Project Nurture is a cross-platform, offline-first AI companion inspired by virtual pets and personal learning. The owner raises one companion through interaction and by supplying learning materials. The companion develops persistent memories, knowledge, curiosity, communication style and an adaptive visual identity.

## Locked decisions
- Birth: minimal initial identity and baseline capabilities.
- Learning: memory acquisition, consolidation and retrieval.
- Appearance: adaptive, progressive visual evolution.
- Platforms: iOS, Android, Windows, macOS and Linux.
- Independence: self-directed curiosity and review within explicit permissions.
- Scope: ambitious, delivered in stages.
- Model distribution: foundational model bundled with the application.
- Voice: offline speech recognition and synthesis are core capabilities.
- Companions: exactly one active companion per installation.

## Core experience
1. Launch without network access.
2. Create one companion through a minimal birth flow.
3. Communicate through text or offline voice.
4. Import owner-selected books and documents.
5. Observe concepts, traceable memories and relationships being formed.
6. Let the companion review, consolidate, identify gaps and suggest learning.
7. Observe personality, milestones and appearance evolve.
8. Inspect, export, back up, restore or delete companion data.

## Blank-slate distinction
The bundled model is pretrained and has general language/world knowledge. It is not truthful to claim its neural weights know nothing. The companion's owner-specific personal memory starts empty. The product distinguishes model prior from facts explicitly learned from owner sources or interactions. It communicates uncertainty and may say it has not learned a topic yet.

## Learning
MVP learning is memory-centric, not silent neural-weight training. The pipeline extracts, chunks, indexes, links, evaluates and consolidates information. Memories retain provenance and can be corrected, superseded or deleted. Generated hypotheses do not become facts without evidence. Self-directed learning is bounded by imported material and permissions.

## Voice
Speech recognition, voice activity detection and synthesis operate locally. Microphone activation requires explicit user action and OS permission. Raw recordings are not retained by default. Text and voice share the same identity and memory store.

## One companion
Identity and development persist through upgrades, model replacement, backup/restore and supported platform migration. A second companion is blocked unless the owner completes an explicit reset/replacement flow.

## Development and appearance
Cognitive capability, acquired knowledge, personality and simulated wellbeing are separate. Happiness, energy and bond cannot alter objective intelligence scores. Inactivity does not erase knowledge. Appearance evolves gradually from developmental signals; it is expressive gamification, not a scientific assessment.

## Screens
Habitat; Interaction; Brain; Development; Settings.

## Privacy
Normal operation is offline. No silent microphone, external messaging, telemetry containing personal content or access to unselected files. Future network features are separately permissioned and disabled by default. Anonymous benchmark sharing is voluntary and never uploads memories or source content.

## Success criteria
A meaningful release creates and preserves one companion offline, runs its bundled model, supports private text and voice, ingests local sources, creates traceable memories and exposes development. It must pass acceptance tests and hardware gates before release.
