# Connect the existing Firebase project

1. Open Firebase Console and select the existing Cap sut project.
2. In Project settings > General > Your apps, select the existing Web app (or register a Web app if none exists).
3. Copy its Firebase web configuration into `apps/web/src/firebase-config.js`. These web config values identify the project; do not copy service-account private keys or Admin SDK credentials into the browser.
4. Enable Email/Password under Authentication > Sign-in method.
5. Create/enable Cloud Firestore in production mode and Firebase Storage.
6. Review `firestore.rules` and `storage.rules`; deploy them only after confirming the project ID and existing production data.
7. Serve the app over HTTPS. The browser client uses Firebase's modular Web SDK from Google's CDN.

The editor supports Firebase email/password authentication, cloud project metadata, and asset uploads under each authenticated user's storage namespace. Cloud save strips browser-only object URLs from project data. The real project cannot be selected until the web config values are supplied.

## Cost and safety

Firebase may incur charges depending on plan, storage, downloads, and traffic. This connection does not provide free AI/GPU inference. No paid AI provider, credits, or GPU worker is configured by this change.
