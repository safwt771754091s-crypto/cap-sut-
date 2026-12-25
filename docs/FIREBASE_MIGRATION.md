# Firebase backend foundation

## Decision

Firebase is the target managed backend for the Cap sut application foundation.
This repository change prepares Firebase CLI configuration and secure default
rules. It does not create or modify a live Firebase project.

## Initial service mapping

- Firebase Authentication: user identity and sign-in.
- Cloud Firestore: users, projects, timeline metadata, render jobs, and job state.
- Firebase Storage: uploaded media, generated assets, thumbnails, and exports.

## Security baseline

Firestore and Storage rules deny all client access by default. Do not loosen
these rules until the actual data model, authentication providers, ownership
checks, file-size limits, MIME restrictions, and upload paths are implemented
and tested. Server-side access must use a trusted server identity and must not
expose service-account credentials to clients.

## Cost and AI constraints

Firebase is not an AI inference or GPU service. Keep AI inference on the
open-source/self-hosted path and do not add paid inference providers, paid
GPU workers, credits, or per-generation billing. Firebase usage can still
incur infrastructure charges; verify the project's billing plan and quotas
before enabling production services.

## Deployment gate

Before connecting a live project or deploying rules:

1. Verify the existing Firebase project ID and current billing plan.
2. Inspect Authentication providers and Firestore/Storage availability.
3. Review current deployed rules and data before changing anything.
4. Implement the application's real collection and object ownership model.
5. Run emulator/security tests, then deploy only with explicit approval.

No Firebase project ID, secrets, or service-account credentials belong in Git.
