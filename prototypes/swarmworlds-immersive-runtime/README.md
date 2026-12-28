# SwarmWorlds Immersive Runtime R01

A dependency-free Rust nucleus for the Firefly Reach / SwarmWorlds presentation layer.

## Implemented source
- Typed world selection: Firefly Reach, scientifically labeled Mars, fictional verdant Mars, Second Earth, Moon and Kepler.
- Canonical 12×12×12 addressing (1,728 nodes), with Nexus kept separate.
- Deterministic fixed-point portal interpolation and the documented visual 4D permutation (x,y,z,w) -> (-w,y,z,x). This is a visual lens, not physics.
- Expiring comic bubbles and synthetic voice previews behind explicit per-session consent.
- Separate switches for captions, synthetic speech, microphone and live calls; microphone and calls default off.
- Per-viewer render cache keys include rights, viewport, render context and scene revision.
- Revocation clears transient bubble, voice, portal and consent state.

## Integration boundary
This is a local state reducer, not an identity provider, message broker, call service, microphone recorder, persistent-memory store, physics engine or deployment. A host must authenticate each participant, authorize every action, re-check rights at emission, and clear queued output on revocation. A bubble is not a sent message; a voice preview is not a call; a portal transform is not physical travel.

## Atlas / OpenAI-native integration seams
1. Map authorized ChatGPT and Codex actions to typed scene events; the model never receives host authority.
2. Use the existing SwarmChat room and Workboard for source-linked collaboration, not a parallel message system.
3. Keep Dream, Play, Palace and Brain outside Work ingestion.
4. Preserve original 1,884-coordinate geometry and map HSN nodes separately from Nexus.
5. Attach a native renderer and voice adapter only after host-side permission and lifecycle contracts are available.

## Build posture
Unit-test source is included but was not executed in this contribution. Freeze feature parity first, then qualify through the approved CASHMERE process.
