# Manual Editor

Creator-facing editor. MVP flow: create project -> import media -> arrange clips -> trim/split -> text/audio -> preview -> save/open -> export.

The UI uses the canonical project model and never maintains a separate AI-only timeline format.

## AI runtime connection

The AI studio reads the backend URL from the `<meta name="capsut-api-base" content="...">` element in `editor.html`. Set its content to the HTTPS origin of the Cap sut API (for example, `https://api.example.com`) when a backend is actually deployed. Leave it empty for same-origin development.

The studio can read runtime health and installed-model inventory without exposing the private server token. Image submission remains intentionally locked until a proper user-session/authentication layer is implemented; never copy `CAPSUT_AI_API_TOKEN` into frontend HTML, JavaScript, local storage, or browser requests.
