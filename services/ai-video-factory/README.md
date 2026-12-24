# AI Video Factory

Pipeline: brief -> script/storyboard -> assets -> voice/captions -> editable project/timeline -> validation -> shared FFmpeg renderer.

## Zero-cost operating rule

Cap sut's default AI generation path is open-source only. The product must not require purchased credits, coins, tokens, a subscription, a payment card, or a paid-provider API key. No paid fallback or automatic paid compute is permitted.

## Runtime

- Primary runtime target: ComfyUI with open-weight image/video models and reviewed workflows.
- Runtime location: user-owned local hardware or a genuinely free compute allocation that is currently available and permitted by its provider.
- The runtime must report availability before a job is accepted.
- If free compute is unavailable, return an explicit unavailable state. Never route the job to paid GPU or paid APIs.
- FFmpeg editing and export must work without any AI runtime or credentials.

## Editable output

The AI pipeline must create the same versioned Cap sut project/timeline format used by the manual editor. Generated media is imported as editable assets, not flattened into a proprietary project.

## Model and asset provenance

Record model name, version, license, source, workflow version, and seed when available. Verify each model's license and usage restrictions before enabling it. Imported prompts and workflows are untrusted input.

## Security

- No secrets in browser code, local storage, or project files.
- Restrict ComfyUI workflows to reviewed node types and approved paths.
- Validate MIME type, dimensions, duration, file size, and metadata before import.
- Do not expose an unauthenticated ComfyUI instance to the public internet.

## Disabled legacy integrations

Previous FAL and Golpo API integrations may require paid API plans or per-generation charges. They are not part of the approved Cap sut path and must not be called or deployed. No Render blueprint or paid-provider secret is required for the free-only editor.
