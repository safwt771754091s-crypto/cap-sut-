# Cap sut AI Video Factory

The AI Video Factory must produce a normal editable Cap sut project that uses the same Project/Timeline model as the manual editor.

## Non-negotiable zero-cost policy

- No purchased credits, tokens, coins, subscriptions, or per-generation charges.
- No paid-provider API key or payment card may be required from a user.
- No paid-provider fallback and no automatic paid compute.
- The default generation path uses open-source software and open-weight models through a ComfyUI-compatible runtime.
- Generation jobs are accepted only when a genuinely free runtime is available.
- When free compute is unavailable, return a clear unavailable/queued state; never ask the user to pay.
- The editor, project save/open, and FFmpeg export remain usable without AI credentials.

See [NO_PAID_AI_POLICY.md](./NO_PAID_AI_POLICY.md) for implementation and release gates.

## Pipeline

Brief -> script/storyboard -> generated or user-supplied assets -> voice/captions -> editable project/timeline -> validation -> shared renderer.

Provider adapters must be provider-neutral and must record model name, model version, license, source, seed (when available), and asset provenance.

## Runtime boundary

The first AI runtime target is ComfyUI with open-weight image/video workflows. The runtime may be:
- a user-owned local machine;
- a genuinely free notebook/runtime allocation, only while available and permitted by its terms.

A free notebook is not a durable production server. Sessions can expire and GPU allocations can be unavailable. The UI must check runtime availability and report the limitation without silently switching to paid compute.

## Security

- Never place runtime secrets in browser code, local storage, or project files.
- Treat prompts and imported workflows as untrusted input.
- Restrict workflow nodes and filesystem paths to an explicit allowlist.
- Validate output MIME type, size, duration, frame dimensions, and metadata before importing.
- Keep generated asset URLs private until access controls are implemented.

## Legacy paid-provider adapters

The previous Golpo and FAL integrations are not approved for the default Cap sut product path because they can require paid API plans or per-generation billing. They must remain disabled and must not be called by the editor. Do not deploy their services as the default AI backend.

## Release gates

- Tests prove no credit/token/payment UI is present.
- Tests prove no Golpo, FAL, or other paid provider is called by default.
- Tests prove no generation is submitted when the free runtime is unavailable.
- Tests prove editor and FFmpeg export work without AI provider credentials.
- No paid GPU resource is provisioned by deployment automation.
