# Cap sut API

The Rust API is the authenticated media-ingest and FFmpeg-rendering boundary for Cap sut. It verifies Firebase ID tokens on protected routes and isolates uploaded assets and render outputs by Firebase UID.

## Authentication and configuration

Set these server environment variables before exposing the API:

- `FIREBASE_PROJECT_ID` — exact Firebase project ID. If missing, protected endpoints return HTTP 503.
- `CAPSUT_CORS_ALLOWED_ORIGINS` — comma-separated exact browser origins (scheme + host + optional port, no path). Never use `*`.
- `CAPSUT_ASSET_DIR` — durable writable directory for uploaded source media. Defaults to the operating system temporary directory.
- `CAPSUT_OUTPUT_DIR` — durable writable directory for rendered MP4 files. Defaults to the operating system temporary directory.
- `CAPSUT_API_PORT` — default `8080`.
- `CAPSUT_FFMPEG` — FFmpeg executable name/path; default `ffmpeg`.

The browser Firebase configuration is in `apps/web/src/firebase-config.js`. It contains public Firebase web-app identifiers, not service-account secrets. Enable Email/Password authentication in Firebase Console. Apply the repository's `firestore.rules` and `storage.rules` before using cloud projects or uploads.

The API verifies the Firebase JWT signature using Google's Secure Token JWK endpoint and validates RS256, audience, issuer, expiry, and UID. A Firebase ID token must be sent as `Authorization: Bearer <token>`. CORS is only a browser boundary; it does not replace authentication.

## Endpoints

### Health
- `GET /health` — process health; does not prove Firebase or media storage is configured.

### AI runtime and model inventory
- `GET /v1/ai/runtime/health` — reports whether the configured ComfyUI runtime is reachable.
- `GET /v1/ai/models` — lists installed ComfyUI checkpoints and the current license-review gate.
- `POST /v1/ai/images` — submits a text-to-image job; requires a verified Firebase ID token.
- `GET /v1/ai/jobs/{job_id}` — checks job status; requires the same Firebase user who submitted it.
- `GET /v1/ai/jobs/{job_id}/images/{index}` — downloads an image; requires the same Firebase user who submitted it.

Generation remains disabled unless a reachable ComfyUI runtime, installed selected checkpoint, and explicit owner license-review approval are present. A successful submission means **queued**, not generated. AI job ownership is currently held in API process memory; it is not restart-safe and is not production-ready until moved to durable storage.

### Media upload
- `POST /v1/assets` — multipart upload; requires a verified Firebase ID token. Files are written under `CAPSUT_ASSET_DIR/<firebase-uid>/`.

### Render and download
- `POST /v1/renders` — validates the project and renders MP4 with FFmpeg; requires a verified Firebase ID token. Every referenced source asset must already exist under that same user's asset directory.
- `GET /v1/renders/{job_id}/download` — downloads the MP4 only from the authenticated user's output directory.

## Important deployment limitations

- The checked-in Firebase web configuration is intentionally blank. A real Firebase project must be configured by the owner; do not commit private service-account credentials.
- The API's default asset and output directories are temporary. Production must explicitly mount durable private storage and set `CAPSUT_ASSET_DIR` and `CAPSUT_OUTPUT_DIR`.
- Upload and render requests currently run synchronously. There is no durable render queue, cancellation, or restart recovery.
- Upload request body limit is 512 MiB. This is a transport ceiling, not a complete media safety policy; production still needs file-signature, duration, pixel-count, decompression, and resource-limit validation.
- AI job ownership is in memory and needs durable persistence before production AI activation.
- No paid inference fallback is available. If a genuinely free, approved runtime is unavailable, generation must remain unavailable rather than faking output or billing users.

## Local verification

Run `cargo test --workspace` from the repository root. The CI workflow also checks that unauthenticated upload, render-download, and AI-generation requests are rejected.
