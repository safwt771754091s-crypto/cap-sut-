# Connect the existing Firebase project

This document configures the Firebase integration already present in Cap sut. It does not create a new app or configure a paid AI service.

## 1. Firebase project and browser app

1. Open Firebase Console and select the intended Cap sut project.
2. In **Project settings → General → Your apps**, select the existing Web app (or register one if none exists).
3. Copy its Firebase web configuration into `apps/web/src/firebase-config.js`: `apiKey`, `authDomain`, `projectId`, `storageBucket`, `messagingSenderId`, and `appId`.
4. Enable **Email/Password** under **Authentication → Sign-in method**.
5. Create/enable Cloud Firestore and Firebase Storage.
6. Review and deploy `firestore.rules` and `storage.rules` only after confirming the selected project and existing data.
7. Serve the frontend over HTTPS. The browser client loads Firebase's modular Web SDK from Google's CDN.

The Firebase web configuration contains public project identifiers, not service-account credentials. Never put Firebase Admin private keys in browser code or commit them to the repository.

## 2. Rust API environment

Set the following variables in the API host:

- `FIREBASE_PROJECT_ID`: exact Project ID from Firebase Project settings. Protected endpoints return HTTP 503 if it is missing.
- `CAPSUT_CORS_ALLOWED_ORIGINS`: exact frontend origin, scheme and host only. For the current GitHub Pages frontend this is `https://safwt771754091s-crypto.github.io` (no repository path and no trailing slash).
- `CAPSUT_ASSET_DIR`: durable private writable directory for source uploads.
- `CAPSUT_OUTPUT_DIR`: durable private writable directory for rendered MP4 files.
- `CAPSUT_API_PORT`: port expected by the hosting environment.

The API needs outbound HTTPS access to Google's Secure Token JWK endpoint to verify Firebase ID tokens. It does not need a Firebase Admin service-account key for the current verification flow. Configure the frontend API base URL as `window.CAPSUT_API_URL` or enter it when prompted in the editor.

## 3. Storage and ownership behavior

- Firestore projects are stored at `users/{uid}/projects/{projectId}`.
- Firebase Storage assets are stored at `users/{uid}/assets/{assetId}/{fileName}`.
- Rust API source files and render outputs are isolated under directories named for the verified Firebase UID.
- The API requires `Authorization: Bearer <Firebase ID token>` for upload, render, render download, AI generation, AI job status, and AI image download.
- The API's `/health` endpoint is a process check only; it does not prove Firebase, CORS, persistent storage, or FFmpeg are correctly configured.

## 4. Required end-to-end acceptance test

Do not mark the integration production-ready until these checks pass against the deployed services:

1. Create a test Email/Password account and sign in.
2. Confirm the API health endpoint responds.
3. Upload a small video and image. Confirm each upload is scoped to that user's UID in Firebase Storage and the API's private asset directory.
4. Save a project, refresh the page, and restore it from the same account.
5. Export an MP4 and download it with the same user's Firebase ID token.
6. Sign in as a second test account. Verify it cannot read the first account's Firestore project, Storage object, API asset, or render.
7. Verify unauthenticated protected API requests return HTTP 401 and that the configured CORS origin matches the actual frontend origin exactly.

A successful login is not an end-to-end upload/render test. No live Firebase project or deployment has been verified by this source change.

## 5. Known production limitations

- The checked-in browser Firebase config remains intentionally blank until the owner supplies the actual project values.
- API asset/output directories default to temporary directories unless explicitly configured; production must mount durable private storage.
- Upload and rendering are synchronous. There is no durable render queue, cancellation, or restart recovery.
- AI job ownership is held in API process memory and is lost on API restart. Do not enable production AI jobs until ownership and job state are persisted.
- Upload content signature, duration, pixel-count, decompression, and resource limits still need a full security pass.

## Cost and safety

Firebase may incur charges depending on plan, storage, downloads, and traffic. This connection does not provide free AI/GPU inference. No paid AI provider, credits, or GPU worker is configured. If an approved genuinely free runtime is unavailable, AI generation must remain unavailable rather than silently falling back to a paid provider.
