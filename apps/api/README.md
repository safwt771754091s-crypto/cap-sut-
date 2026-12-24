# Cap sut API

The API is the HTTP entry point to the shared Cap sut rendering engine.

## Endpoints

### Health
`GET /health`

### Curated model registry
The reviewed candidate list lives in `docs/ai-models/registry.json`. Its initial SDXL Base 1.0 entry is marked `review_required`, `diffusers_pipeline`, and `comfyui_checkpoint_ready: false`. It is a research candidate only: the upstream model card lists CreativeML Open RAIL++-M, but Cap sut does not treat that as blanket permission or assume the upstream files are a ComfyUI checkpoint. No model is downloaded or enabled automatically.

### Runtime and model inventory
- `GET /v1/ai/runtime/health` — reports whether the configured ComfyUI runtime is reachable.
- `GET /v1/ai/models` — lists installed ComfyUI checkpoints, the configured selection, and whether explicit model-license approval has been recorded. It never downloads or installs a model.

Generation requires all of the following: a reachable ComfyUI runtime, a checkpoint installed in ComfyUI, an exact `CAPSUT_COMFYUI_CHECKPOINT` selection, `CAPSUT_MODEL_LICENSE_APPROVED=true` after the owner has reviewed the model's actual license and source, and the private server-side Bearer token. The license flag is an owner attestation, not an automatic legal opinion.

### Text-to-image job submission
`POST /v1/ai/images`

Request:
```json
{
  "prompt": "A cinematic landscape at sunrise",
  "negative_prompt": "blurry, low quality",
  "width": 512,
  "height": 512,
  "seed": 42
}
```

The API builds a server-owned, fixed ComfyUI workflow; callers cannot submit arbitrary node graphs. It validates prompt length and dimensions, checks the configured checkpoint against ComfyUI's installed checkpoint list, and submits to ComfyUI's `/prompt` queue. A successful response means **queued**, not generated.

Required private server configuration:
- `CAPSUT_AI_API_TOKEN` — Bearer token, at least 32 characters. Never put it in browser code.
- `CAPSUT_COMFYUI_CHECKPOINT` — exact installed checkpoint filename.
- `CAPSUT_MODEL_LICENSE_APPROVED=true` — explicit owner attestation after checking the model card, license text, provenance, and any additional restrictions. Leave unset until review is complete.

The endpoint remains locked when the server token or approved checkpoint is not configured. The standard checkpoint/KSampler workflow is intended for compatible SD/SDXL-style checkpoints; other model families need separately reviewed workflow templates. No paid fallback is available.

### AI job status and image retrieval
- `GET /v1/ai/jobs/{job_id}` — authenticated ComfyUI queue/history status and generated image metadata.
- `GET /v1/ai/jobs/{job_id}/images/{index}` — authenticated image download. Only ComfyUI output images with safe filenames and supported image MIME types are served; each response is limited to 20 MiB.

Both routes require the same server-side Bearer token. The API reads job state from ComfyUI history/queue; the job ID returned by `POST /v1/ai/images` is the ComfyUI prompt ID.

### Render
`POST /v1/renders`

Request:
```json
{
  "project": { "...": "canonical Cap sut Project JSON" },
  "format": "mp4"
}
```

The API validates the canonical project, creates the same `RenderPlan` used by the CLI, executes FFmpeg, and returns the generated MP4 artifact.

## Configuration

- `CAPSUT_API_PORT` — default `8080`
- `CAPSUT_FFMPEG` — default `ffmpeg`
- `CAPSUT_OUTPUT_DIR` — default system temp directory `capsut-renders`

The initial API is synchronous by design. A persistent asynchronous job queue and status store will be added after the core render contract is stable.

- `CAPSUT_CORS_ALLOWED_ORIGINS` — comma-separated exact origins (scheme + host + optional port, no path). Defaults to the Cap sut GitHub Pages origin plus localhost development origins. Set this explicitly for each deployed frontend; do not use `*`.

The API now limits browser CORS to configured origins and allows only GET/POST methods and Content-Type/Authorization request headers. CORS is a browser boundary, not authentication: it does not protect the API from direct non-browser clients and does not replace user authentication or asset ownership checks.
