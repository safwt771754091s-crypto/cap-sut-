const CACHE = "capsut-shell-v4";
const CORE = ["./", "./index.html", "./editor.html", "./manifest.webmanifest", "./icon.svg", "./src/styles.css", "./src/ai-factory.css", "./src/app.js", "./src/ai-factory.js", "./src/photo-video.js", "./src/ai-creation.js", "./src/firebase-config.js", "./src/firebase-client.js"];
self.addEventListener("install", event => {
  event.waitUntil(caches.open(CACHE).then(cache => cache.addAll(CORE)));
  self.skipWaiting();
});
self.addEventListener("activate", event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(keys.filter(key => key !== CACHE).map(key => caches.delete(key)))));
  self.clients.claim();
});
self.addEventListener("fetch", event => {
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) return;
  event.respondWith(caches.match(request).then(cached => cached || fetch(request).then(response => {
    if (response.ok && response.type === "basic") {
      const copy = response.clone();
      caches.open(CACHE).then(cache => cache.put(request, copy));
    }
    return response;
  }).catch(() => caches.match("./index.html"))));
});