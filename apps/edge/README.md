# Cap sut Edge API

Cloudflare Worker control-plane API. The current implementation provides health, email/password registration, login, logout, and the authenticated profile endpoint.

## Initial account behavior

- Email and password are required.
- Accounts become active immediately; email verification is intentionally deferred.
- Passwords are stored as PBKDF2-SHA-256 hashes with per-account random salts.
- Session tokens are random, stored only as SHA-256 digests, and delivered in Secure, HttpOnly, SameSite=None cookies.
- Registration and login have D1-backed attempt counters.
- Configure exact browser origins with `ALLOWED_ORIGINS`.

## Provisioning

1. Create a Cloudflare D1 database named `capsut-production`.
2. Replace the placeholder `database_id` in `wrangler.toml` with the real D1 database ID.
3. From this directory, apply migrations with `npx wrangler d1 migrations apply capsut-production`.
4. Run `npm install` and `npm run check`.
5. Deploy with `npx wrangler deploy` only after the database binding and allowed origins are reviewed.

Do not commit real Cloudflare identifiers, API tokens, passwords, or secrets. The Worker is not deployed by this repository change.

## Image generation API

The Worker can call Cloudflare Workers AI through the native `AI` binding:

- `POST /v1/generate/image`
- Requires an authenticated Cap sut session cookie.
- JSON body: `{"prompt":"..."}`
- Returns a JPEG image response (not a chat completion).
- Model: `@cf/black-forest-labs/flux-1-schnell`.
- Per-user protection: at most 10 generation attempts per UTC day, tracked in D1.
- Successful generations are recorded in `usage_events`.

The binding is declared in `wrangler.toml` as `[ai]`. Generated images are also persisted in the private R2 bucket `capsut-media` when the `MEDIA` binding is provisioned; the Worker records the asset ownership and object key in D1. The endpoint is implemented in source but is not live until the D1 database and R2 bucket are created in the owner's Cloudflare account, the `database_id` placeholder is replaced, the migration is applied, and the Worker is deployed and tested with an authenticated session. Cloudflare's free allocation is account-level and subject to the provider's current quota; the per-user limit does not increase that quota.

## Text-to-video generation (disabled)

Text-to-video is intentionally disabled in this release. The Worker does not expose a video-generation route and does not call fal, a paid GPU provider, or any fallback service. The editor keeps the video mode visible but blocks submission with a clear message.

A future video engine must be open-source/self-hosted or run on resources explicitly confirmed to be free, with a verified no-billing boundary. No free, unlimited GPU capacity is assumed.

## AI usage safety

- `WORKERS_AI_ENABLED` defaults to `false`; image inference returns HTTP 503 without calling the AI binding until the owner explicitly enables it.
- Cloudflare Workers AI has account-level usage limits and provider terms that can change. A per-user daily limit is not proof that account usage remains inside a free allocation.
- Do not set `WORKERS_AI_ENABLED=true` until the account's free allowance, billing behavior, and a platform-wide usage guard have been verified. This repository change does not enable inference or deploy the Worker.
- Authentication and the session cookie work independently of image inference; the browser never receives a server secret.
