# Cap sut Cinema Studio — delivery contract

Status: implementation specification for the independent cinema-studio branch. This document is not a claim that the features below are already implemented.

## Product

Cap sut is an owner-controlled, open-source-first production studio. It must support cinematic live-action style, anime, 2D cartoon, 3D-inspired animation, illustration, and mixed-media projects. It must remain useful as a manual editor when no AI runtime or GPU is available.

## Main workspaces

1. **Story room** — project brief, logline, synopsis, screenplay, dialogue, scene breakdown, shot list, continuity notes, and exportable script.
2. **Character and world bible** — reference images, character descriptions, wardrobe/appearance locks, locations, props, palette, and continuity references.
3. **Image studio** — text-to-image and image variation through reviewed local/open-weight workflows; aspect ratio, seed, negative prompt, and provenance.
4. **Video studio** — image-to-video and text-to-video only when an approved compatible model and reachable runtime exist. Support duration, motion direction, camera intent, seed, and reference assets within model limits.
5. **Sound room** — dialogue recording/import, local/open TTS where available, ambience, Foley, music import, captions, and alignment.
6. **Timeline editor** — multi-track video, image, audio, text, subtitle, and overlay clips; trim, split, reorder, transitions, transforms, keyframes, and preview.
7. **Delivery** — validated MP4 export, project archive, captions, and asset manifest.

## Shared project contract

All AI-generated output must become normal editable Cap sut assets and timeline clips. The AI factory must not create a separate flattened-only editing format.

Each generated asset should preserve:
- asset identifier and media type;
- source model, exact revision, workflow version, and license review status;
- prompt and negative prompt where appropriate;
- seed and generation settings where available;
- dimensions, duration, frame rate, and codec where applicable;
- creation time and source/reference asset identifiers.

## Application backend boundary

- Firebase Authentication is the user identity provider; Firestore stores project and job metadata; Firebase Storage stores user media and generated assets, subject to verified project configuration and security rules.
- The Rust API is the private orchestration and rendering service. It must verify Firebase ID tokens server-side and enforce ownership before reading or writing any project, asset, or job.
- Do not introduce Cloudflare D1, R2, Workers AI, or a Cloudflare edge worker as a new dependency for this architecture. Existing legacy Cloudflare code is not proof of a live or approved production dependency and must be assessed before removal.
- Never put Firebase Admin credentials or other service-account secrets in the browser or repository.

## Model and runtime governance

- ComfyUI is the initial adapter target, not a user-facing product dependency.
- Keep runtime endpoints private and use a server-side authenticated bridge.
- Use explicit allow-listed workflow templates. Never accept arbitrary ComfyUI node graphs from browser requests.
- Review exact model files, provenance, license text, attribution, commercial-use restrictions, and hardware requirements before enabling a model.
- Do not auto-download, auto-install, or auto-enable model weights.
- No credits, tokens, subscriptions, paid API keys, paid inference fallback, or automatic paid GPU provisioning.
- If genuinely free compute is unavailable, explain that generation is unavailable; do not fake a result or silently send work to a paid provider.
- Local editing, project save/open, user-media import, and FFmpeg export must continue without AI inference.

## Verified implementation snapshot

- The versioned storyboard data contract exists in `crates/core/src/storyboard.rs`, with validation and unit-test cases authored.
- The FFmpeg renderer builds a multi-input concat plan for contiguous video clips ordered by timeline start, and mixes explicit audio-track clips at their timeline offsets.
- Current render limits: video clips must start at zero and be contiguous without gaps or overlaps; audio clips must remain within the declared timeline and reference audio assets. When explicit audio tracks are present, their mix is used; embedded source-video audio is not yet mixed into that output. Multi-video exports without explicit audio tracks remain video-only.
- These are source-level changes only. Rust tests and real FFmpeg/ffprobe fixture renders have not yet been executed in this environment, so the renderer is not yet release-verified.
- The Rust API now verifies Firebase ID tokens server-side using Google's Secure Token JWK set, enforcing RS256 signature, project audience, issuer, expiration, and a constrained UID.
- Media upload, render creation, and render download require a verified Firebase identity. Uploaded assets and rendered MP4 files are stored in per-UID directories; render requests reject asset paths outside the authenticated user's directory.
- The browser obtains Firebase ID tokens and sends them as Bearer credentials for API uploads, render requests, and authenticated downloads. Assets restored from Firebase Storage are re-uploaded to the render API before export.
- The old Cloudflare/Workers AI creation panel is no longer loaded by the editor, and the cinema branch CI no longer builds the legacy Worker. Legacy Worker source remains in the repository pending a complete reference and deletion audit.
- These source changes do not establish a live Firebase deployment. The checked-in Firebase web configuration is still blank, and the API requires the deployment environment variable `FIREBASE_PROJECT_ID`. A real Firebase project, deployed API, matching CORS origin, and authenticated end-to-end upload/render test are still required.
- AI generation job creation records the authenticated UID, and status/image retrieval checks that ownership. The ownership registry is currently in process memory; jobs cannot be recovered after an API restart. Durable job ownership and job-state persistence are still required before production AI activation.

## Delivery phases and acceptance gates

### Phase A — editor and render correctness
- Validate project schema and asset references.
- Extend the current contiguous multi-clip implementation to support explicit gaps and deterministic ordering.
- Mix embedded source-video audio with editable audio tracks, and add gain, fade, and per-track controls.
- Add fixture-based FFmpeg integration tests and verify output with ffprobe.
- Persist render job state and recover from interrupted jobs.

### Phase B — screenplay and storyboard
- Define a versioned screenplay/storyboard data contract.
- Create scenes and shots with duration, framing, camera movement, action, dialogue, sound cues, and continuity references.
- Convert approved shots into editable timeline placeholders.
- Do not imply that screenplay text alone generates finished video.

### Phase C — image generation
- Add one license-reviewed, hardware-compatible ComfyUI workflow.
- Verify runtime health, model inventory, job submission, completion, download, and asset persistence.
- Run a real image generation test on an authorized reachable runtime before enabling the feature in production.

### Phase D — video generation
- Evaluate open-weight image-to-video and text-to-video candidates against exact license, VRAM, frame length, resolution, inference speed, and runtime compatibility.
- Implement one adapter and one reviewed workflow at a time.
- Verify actual generated video output and import it into the editable timeline.
- Never advertise a model as supported based only on a repository README.

### Phase E — cinematic finishing
- Add voice, captions, transitions, effects, color and audio controls.
- Validate end-to-end export with real assets and verify the MP4 streams and duration.

## Security and privacy gates

- Authenticate every project, asset, and generation-job operation.
- Enforce per-user ownership server-side; never trust a client-supplied user ID.
- Keep secrets out of browser storage and project JSON.
- Restrict upload MIME types, file signatures, byte size, pixel count, duration, and decompression.
- Keep generated assets private and use scoped, expiring access where supported.
- Add rate limits, job quotas based on safe resource limits (not paid credits), cancellation, audit events, and retention controls.
- Treat prompts, uploaded files, metadata, model workflows, and generated media as untrusted input.

## Release definition

A feature is complete only when implementation, automated tests, failure-path tests, and a real integration test pass. A queued AI job is not a generated asset. A UI control is not evidence of a working backend. Production deployment requires a separate explicit approval.
