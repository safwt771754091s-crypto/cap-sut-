# Roadmap

## 0 Foundation
- Independent repository and three-mode architecture
- Shared project contract
- Rust workspace and schema types
- Validation tests and fixtures
- Zero-cost AI policy: no credits, subscriptions, paid API fallback, or automatic paid compute

## 1 Manual editor MVP
- Import video, image and audio
- Multitrack timeline
- Trim, split, move and delete
- Preview and transforms
- Text and audio controls
- Save/open/autosave recovery
- Real FFmpeg MP4 export
- Optional creator watermark controlled by the project owner; no paid-plan entitlement gate

## 2 Rendering platform
- Render plan
- Queue/status/progress/cancellation
- Headless CLI
- REST API and typed SDK
- Batch rendering and webhooks
- Export works without AI credentials or paid service keys

## 3 AI Video Factory
- Prompt to brief/script/storyboard
- Open-weight image/video model adapters
- ComfyUI-compatible free-runtime bridge
- Runtime availability check before accepting generation
- Voice and captions using open-source tools where feasible
- Editable timeline generation
- No credits, tokens, paid API keys, paid fallback, or paid GPU provisioning
- If free compute is unavailable, explain the wait/unavailable state without asking for payment

## 4 Advanced creator features
- Keyframes, filters, transitions and masks
- Templates
- Plugins with permission boundaries

## 5 Platform
- Desktop/mobile clients
- Optional cloud projects and asset sync
- MCP after stable API contracts

A folder existing does not mean a feature is complete. Release gates require implementation, tests and reproducible builds.
