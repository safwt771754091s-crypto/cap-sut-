# Zero-cost AI generation policy

This policy is a release requirement for Cap sut.

## User-facing guarantees

- No purchased credits, tokens, coins, or per-generation charges.
- No subscription or paid tier is required to use the core editor, render/export, or the AI features that are advertised as available.
- Never ask a user to provide a paid-provider API key, payment card, or billing account to generate media.
- Never silently route a job to a paid provider or paid GPU.
- No automatic top-ups, paid fallback, or chargeable cloud resource creation.
- No artificial credit counter or paywall in the product.

## Approved implementation

1. Keep the editor, project format, timeline, and FFmpeg export open-source and usable without an AI provider.
2. Use open-source models and runtimes (initial target: ComfyUI and compatible open-weight image/video models).
3. Run generation only on compute that is genuinely free to the project/user, such as a user-owned local machine or a free compute allocation whose current terms have been verified.
4. The runtime adapter must expose whether free compute is available before accepting a generation job.
5. If free compute is unavailable, queue only if the user explicitly asks to wait; otherwise return a clear "free compute temporarily unavailable" state. Never switch to paid compute.
6. Store model license, model version, source, and generation metadata with each asset.
7. Keep generation adapters provider-neutral. Paid services such as FAL, Golpo paid API plans, or paid Runpod workers are not approved for the default product path.

## Important technical limitation

Open-source software does not make GPU time free. Free notebook/GPU allocations can be limited, temporary, unavailable, or subject to provider policy. Cap sut must communicate availability honestly and must not promise unlimited high-resolution video generation. This limitation must never be converted into a payment request inside Cap sut.

## Release gates

- Automated test confirms no credit/token/payment UI exists.
- Automated test confirms no paid-provider endpoint is called by default.
- Automated test confirms generation fails closed when the free runtime is not available.
- Automated test confirms render/export continues to work without AI credentials.
- Deployment configuration contains no paid GPU provisioning or paid AI-provider secret requirement.
