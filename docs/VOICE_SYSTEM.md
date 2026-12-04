# Voice System

Voice is a core experience and must work offline. Speech recognition, voice activity detection and synthesis run locally. Text and voice share identity, conversation state and memory policy.

## Session
1. User explicitly taps voice.
2. App requests OS microphone permission when needed.
3. Local VAD/ASR processes audio in memory.
4. Transcription enters the same conversation pipeline as typed input.
5. Response is synthesised locally.
6. User can stop capture/playback immediately.
7. Raw buffers are discarded; recordings are not retained by default.

## Candidates
sherpa-onnx is the first candidate for offline ASR/TTS/VAD. whisper.cpp is a candidate ASR fallback. No speech model or voice is selected yet. Every asset requires separate redistribution rights, attribution, version and checksum review.

If permission is denied, text remains available. Missing or unsupported assets produce a clear error and graceful text fallback. Voice failure must not corrupt identity or memory.
