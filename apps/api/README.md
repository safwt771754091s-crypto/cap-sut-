# Cap sut API

The API is the HTTP entry point to the shared Cap sut rendering engine.

## Endpoints

### Health
`GET /health`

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
- `CAPSUT_COMFYUI_CHECKPOINT` — exact installed checkpoint filename. Set this only after reviewing and approving the model's license and provenance.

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
