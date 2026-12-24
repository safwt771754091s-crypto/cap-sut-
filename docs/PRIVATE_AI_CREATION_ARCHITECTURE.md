# Private AI Creation System — Architecture Contract

Status: design contract for the isolated zero-cost branch. This document does not claim that image or video inference is already operational.

## Product objective

Build an owner-controlled creative system that turns prompts and reference images into images, video scenes, editable timelines, and exported media. The platform must not depend on paid generation APIs, credit packs, subscriptions, or automatic paid fallbacks.

"Free to the creator" is a product policy, not a claim that compute, bandwidth, storage, or hosting have zero operating cost. No paid resource may be provisioned or used without a separate explicit decision by the owner.

## Product boundary

Cap sut owns the user experience, project format, prompt interpretation, workflow planning, job lifecycle, asset catalog, editing timeline, and render orchestration. Open-source engines and model weights are replaceable execution components; they are not the product itself.

The AI factory must produce the same editable project/timeline representation as the manual editor. It must not return only a flattened MP4 when an editable project can be produced.

## Core pipeline

1. Prompt understanding: normalize the request, language, aspect ratio, duration, style, constraints, and references.
2. Creative plan: create a storyboard with scenes, shot descriptions, camera/motion intent, transitions, and sound cues.
3. Asset plan: select an installed model/workflow for each image or video task after checking its license and hardware requirements.
4. Generation: submit validated workflows to an available runtime through a provider-neutral adapter.
5. Quality gate: verify output files, dimensions, duration, frame rate, codecs, safety constraints, and missing assets.
6. Timeline assembly: convert approved assets and scene metadata into the canonical editable project.
7. Rendering: use the shared render engine and FFmpeg integration to produce preview and final exports.
8. Recovery: persist job state and checkpoints; retry only safe/idempotent steps; never lose completed assets when a runtime disconnects.

## Runtime adapter contract

The application must support interchangeable runtimes behind one internal interface:

- health: report availability, device type, VRAM/RAM where discoverable, installed models, and queue capacity.
- capabilities: report supported task types, resolutions, frame limits, and model identifiers.
- submit: accept a validated workflow and return a job identifier.
- status: report queued/running/completed/failed/cancelled state and progress.
- result: return output metadata and controlled asset references.
- cancel: request cancellation when supported.

Initial adapter target: self-hosted ComfyUI using its documented prompt queue and history endpoints. The application server must never expose the ComfyUI management port publicly. Use an authenticated server-side bridge, allow-listed workflows/nodes, request limits, and private network access.

If no runtime is available, jobs remain queued or show a clear unavailable state. There is no paid fallback and no fake success response.

## Compute policy

- Prefer a machine controlled by the owner for dependable execution.
- Optional free notebook resources may be used only for workflows expressly permitted by that provider's current terms and only as temporary interactive development/testing capacity.
- Do not use Kaggle or free Colab as a public, always-on generation backend; their free resources are limited, revocable, and subject to acceptable-use restrictions.
- Do not create Runpod Pods, serverless endpoints, GPU instances, or any paid compute.
- Never store provider billing credentials in the application.
- Provide graceful low-resource modes: prompt/storyboard planning, timeline editing, image import, and FFmpeg rendering of user-provided assets can work independently of a generative GPU.

## Model governance

Every model/workflow entry must record: repository/source, exact model revision, license, attribution obligations, commercial-use restrictions, required VRAM/RAM, supported tasks, checksum, and approval status. A model is unavailable until its license and provenance have been reviewed. "Open weights" does not automatically mean unrestricted use.

## Security and privacy

- Keep runtime endpoints private; never accept arbitrary remote URLs as runtime targets.
- Validate workflow JSON against server-owned templates and node allow-lists.
- Enforce file type, size, duration, pixel-count, and decompression limits.
- Store secrets only in server-side environment configuration; never return them to the browser.
- Scope assets and jobs to the authenticated owner; use expiring download URLs where supported.
- Record audit events for job submission, cancellation, model selection, and export.

## Delivery sequence

A. Inspect the existing repository and preserve its current branch boundaries.
B. Implement and test the provider-neutral runtime contract and health reporting, including the no-runtime case.
C. Add a local ComfyUI adapter and mocked adapter tests; submit real workflows only when an actual authorized runtime is reachable.
D. Deliver one reproducible text-to-image workflow with a license-cleared model and validate its output.
E. Deliver image-to-video and text-to-video workflows only after hardware requirements and model licenses are verified.
F. Connect generated assets to the canonical editable timeline and real MP4 export.
G. Run end-to-end, security, failure-recovery, and cost-policy tests.

## Acceptance criteria

- No paid API key or credit system exists in the generation path.
- No automatic paid fallback exists.
- A missing runtime is reported honestly and does not lose the queued project.
- Successful image/video jobs produce verifiable files and metadata.
- AI-created projects remain editable in the manual editor.
- Export produces a playable MP4 and preserves the editable source project.
- Tests prove that no paid provider is called when generation is unavailable.

## Non-goals

- Claiming unlimited, permanent, free GPU access.
- Circumventing notebook provider limits or acceptable-use policies.
- Training a frontier-scale foundation model from scratch as the first milestone. The first milestone is an owner-controlled orchestration and creation system built around reviewed open models, with the option to fine-tune smaller components later.
