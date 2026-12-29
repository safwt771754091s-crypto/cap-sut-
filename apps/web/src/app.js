import { firebaseReady, observeUser, authenticate, logout, uploadUserAsset, resolveUserAsset, saveCloudProject, listCloudProjects, getFirebaseIdToken } from "./firebase-client.js";

const state = {
  user: null,
  assetFiles: new Map(),
  project: {
    schema_version: "0.1.0",
    project: { id: "capsut-web", name: "مشروع بلا عنوان", width: 1280, height: 720, frame_rate: { numerator: 30, denominator: 1 } },
    assets: [],
    timeline: { duration_seconds: 0, tracks: [] }
  },
  selectedTrack: null,
  selectedClip: null,
  apiUrl: localStorage.getItem("capsut.apiUrl") || window.CAPSUT_API_URL || ""
};

const app = document.querySelector("#app");

function ensureVideoTrack() {
  let track = state.project.timeline.tracks.find(t => t.kind === "video");
  if (!track) {
    track = { id: "video-1", kind: "video", clips: [] };
    state.project.timeline.tracks.push(track);
  }
  return track;
}

function render() {
  const videoTrack = state.project.timeline.tracks.find(t => t.kind === "video");
  const clips = videoTrack?.clips ?? [];
  const selected = state.selectedClip;
  app.innerHTML = `
    <header class="topbar">
      <strong>Cap sut</strong>
      <span class="badge">نسخة أولية للاستوديو</span>
      <span class="spacer"></span>
      <button id="account">${state.user ? escapeHtml(state.user.email || "الحساب") + " · خروج" : "تسجيل الدخول"}</button>
      <button id="new">جديد</button>
      <button id="cloud-open">مشاريعي السحابية</button>
      <button id="cloud-save">حفظ سحابي</button>
      <button id="open">فتح ملف</button>
      <button id="save">تنزيل JSON</button>
      <button class="primary" id="export">تصدير MP4</button>
    </header>
    <main class="workspace">
      <aside class="panel assets">
        <h2>الوسائط</h2>
        <label class="drop">
          استيراد وسائط
          <input id="media" type="file" accept="video/*,audio/*,image/*" multiple>
        </label>
        <div class="asset-api">API: ${escapeHtml(state.apiUrl)}</div>
        <div id="asset-list">${state.project.assets.map(a => '<div class="asset" title="'+escapeHtml(a.name)+'">'+escapeHtml(a.name)+'</div>').join("")}</div>
      </aside>
      <section class="center">
        <div class="preview-wrap">
          <div class="preview-frame"><video id="preview" controls playsinline></video><div class="preview-watermark" aria-hidden="true">Made with Cap sut</div></div>
          <div id="empty" class="empty">استورد فيديو للبدء</div>
        </div>
        <div class="transport">
          <button id="play">تشغيل</button>
          <span id="time">0.00s</span>
          <input id="scrub" type="range" min="0" max="0" step="0.01" value="0">
        </div>
        <div class="timeline">
          <div class="timeline-head"><h2>المخطط الزمني</h2><span>${state.project.timeline.duration_seconds.toFixed(2)}s</span></div>
          <div class="track">
            <span class="track-label">فيديو</span>
            <div class="clips">${clips.map(c => `
              <button class="clip ${selected === c.id ? "selected" : ""}" data-clip="${c.id}" style="width:${Math.max(120, c.timeline_duration * 90)}px">
                ${escapeHtml(assetName(c.asset_id))}
              </button>`).join("")}</div>
          </div>
        </div>
      </section>
      <aside class="panel inspector">
        <h2>خصائص المقطع</h2>
        ${selected ? inspector(selected) : '<p class="muted">اختر مقطعًا لعرض خصائصه.</p>'}
      </aside>
    </main>
  `;
  bind();
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, char => ({ "&":"&amp;", "<":"&lt;", ">":"&gt;", '"':"&quot;", "'":"&#39;" })[char]);
}

function assetName(id) {
  return state.project.assets.find(a => a.id === id)?.name ?? id;
}

function inspector(id) {
  const clip = state.project.timeline.tracks.flatMap(t => t.clips).find(c => c.id === id);
  if (!clip) return "";
  return `
    <label>بداية المقطع<input id="start" type="number" step="0.01" value="${clip.timeline_start_seconds}"></label>
    <label>بداية المصدر<input id="in" type="number" step="0.01" value="${clip.source_in_seconds}"></label>
    <label>نهاية المصدر<input id="out" type="number" step="0.01" value="${clip.source_out_seconds}"></label>
    <button id="split">تقسيم من المنتصف</button>
  `;
}

function bind() {
  document.querySelector("#media")?.addEventListener("change", e => {
    for (const file of e.target.files) importFile(file);
  });
  document.querySelector("#play")?.addEventListener("click", () => {
    const v = document.querySelector("#preview");
    v.paused ? v.play() : v.pause();
  });
  document.querySelector("#preview")?.addEventListener("timeupdate", syncPreview);
  document.querySelector("#scrub")?.addEventListener("input", e => {
    document.querySelector("#preview").currentTime = Number(e.target.value);
  });
  document.querySelectorAll("[data-clip]").forEach(b => b.onclick = () => { state.selectedClip = b.dataset.clip; render(); });
  document.querySelector("#account")?.addEventListener("click", handleAccount);
  document.querySelector("#cloud-save")?.addEventListener("click", cloudSaveProject);
  document.querySelector("#cloud-open")?.addEventListener("click", cloudOpenProject);
  document.querySelector("#new")?.addEventListener("click", newProject);
  document.querySelector("#save")?.addEventListener("click", saveProject);
  document.querySelector("#open")?.addEventListener("click", openProject);
  document.querySelector("#export")?.addEventListener("click", exportProject);
  document.querySelector("#split")?.addEventListener("click", splitSelected);
  for (const [id,key] of [["start","timeline_start_seconds"],["in","source_in_seconds"],["out","source_out_seconds"]]) {
    document.querySelector("#"+id)?.addEventListener("change", e => updateClip(key, Number(e.target.value)));
  }
  refreshPreview();
}

async function importFile(file) {
  const id = crypto.randomUUID();
  const url = URL.createObjectURL(file);
  const asset = { id, name: file.name, uri: url, server_uri: null, storage_path: null, mime_type: file.type || "application/octet-stream", duration_seconds: 0 };
  state.assetFiles.set(id, file);
  state.project.assets.push(asset);
  const track = ensureVideoTrack();
  const clip = { id: crypto.randomUUID(), asset_id: id, timeline_start_seconds: state.project.timeline.duration_seconds, source_in_seconds: 0, source_out_seconds: 0, timeline_duration: 0 };
  const probe = document.createElement(file.type.startsWith("audio/") ? "audio" : "video");
  probe.preload = "metadata";
  probe.src = url;
  probe.onloadedmetadata = async () => {
    asset.duration_seconds = Number.isFinite(probe.duration) ? probe.duration : 0;
    let uploadError = null;
    if (state.user) {
      try {
        asset.storage_path = await uploadUserAsset(file, id);
      } catch (error) {
        uploadError = "رفع Firebase: " + error.message;
      }
      try {
        const token = await getFirebaseIdToken();
        await uploadAssetToApi(asset, file, token);
      } catch (error) {
        uploadError = [uploadError, "رفع خادم الاستوديو: " + error.message].filter(Boolean).join("؛ ");
      }
    }
    clip.source_out_seconds = asset.duration_seconds;
    clip.timeline_duration = asset.duration_seconds;
    state.project.timeline.duration_seconds += asset.duration_seconds;
    track.clips.push(clip);
    state.selectedClip = clip.id;
    render();
    if (uploadError) alert("أُدرج الفيديو في المخطط الزمني ويمكنك معاينته وتعديله محليًا، لكن خادم التصيير لم يستقبل نسخة منه: " + uploadError + ". اربط خادم التصيير قبل تصدير MP4.");
  };
  probe.load();
}

async function uploadAssetToApi(asset, file, token) {
  const form = new FormData();
  form.append("file", file, file.name || asset.name || "asset");
  const response = await fetch(getApiUrl() + "/v1/assets", {
    method: "POST",
    headers: { Authorization: "Bearer " + token },
    body: form
  });
  const payload = await response.json();
  if (!response.ok) throw new Error(payload.error || "فشل رفع الوسيط إلى خادم الاستوديو");
  asset.server_uri = payload.uri;
  return asset.server_uri;
}

async function ensureAssetOnApi(asset, token) {
  if (asset.server_uri) return asset.server_uri;
  let file = state.assetFiles.get(asset.id);
  if (!file) {
    if (!asset.uri || !/^https:\/\//.test(asset.uri)) throw new Error("الوسيط غير متاح لإعادة رفعه: " + (asset.name || asset.id));
    const response = await fetch(asset.uri);
    if (!response.ok) throw new Error("تعذر استرجاع الوسيط المحفوظ: " + (asset.name || asset.id));
    const blob = await response.blob();
    file = new File([blob], asset.name || (asset.id + ".bin"), { type: asset.mime_type || blob.type || "application/octet-stream" });
  }
  return uploadAssetToApi(asset, file, token);
}

function getApiUrl() {
  if (!state.apiUrl) {
    const value = window.prompt("أدخل رابط خادم Cap sut API مرة واحدة");
    if (!value) throw new Error("رابط الواجهة البرمجية مطلوب");
    state.apiUrl = value.trim();
    localStorage.setItem("capsut.apiUrl", state.apiUrl);
  }
  return state.apiUrl.replace(/\/$/, "");
}

function updateClip(key,value) {
  const clip = findClip();
  if (!clip || !Number.isFinite(value)) return;
  clip[key] = value;
  clip.timeline_duration = Math.max(0, clip.source_out_seconds - clip.source_in_seconds);
  recomputeDuration();
  render();
}

function splitSelected() {
  const clip = findClip();
  if (!clip) return;
  const duration = clip.source_out_seconds - clip.source_in_seconds;
  if (duration <= 0.02) return;
  const mid = clip.source_in_seconds + duration / 2;
  const second = { ...clip, id: crypto.randomUUID(), source_in_seconds: mid, timeline_start_seconds: clip.timeline_start_seconds + duration / 2, timeline_duration: duration / 2 };
  clip.source_out_seconds = mid;
  clip.timeline_duration = duration / 2;
  const track = state.project.timeline.tracks.find(t => t.clips.some(c => c.id === clip.id));
  track.clips.splice(track.clips.findIndex(c => c.id === clip.id)+1,0,second);
  recomputeDuration();
  state.selectedClip = second.id;
  render();
}

function findClip() {
  return state.project.timeline.tracks.flatMap(t => t.clips).find(c => c.id === state.selectedClip);
}

function recomputeDuration() {
  state.project.timeline.duration_seconds = Math.max(0, ...state.project.timeline.tracks.flatMap(t => t.clips.map(c => c.timeline_start_seconds + c.timeline_duration)));
}

function syncPreview() {
  const v = document.querySelector("#preview");
  if (!v) return;
  document.querySelector("#time").textContent = v.currentTime.toFixed(2) + "s";
  const s = document.querySelector("#scrub");
  s.max = v.duration || 0;
  s.value = v.currentTime;
}

function refreshPreview() {
  const clip = state.project.timeline.tracks.flatMap(t => t.clips)[0];
  const asset = clip && state.project.assets.find(a => a.id === clip.asset_id);
  const v = document.querySelector("#preview");
  document.querySelector("#empty").hidden = !!asset;
  if (asset && v.src !== asset.uri) v.src = asset.uri;
}

function newProject() {
  state.project = { schema_version:"0.1.0", project:{id:crypto.randomUUID(),name:"مشروع بلا عنوان",width:1280,height:720,frame_rate:{numerator:30,denominator:1}},assets:[],timeline:{duration_seconds:0,tracks:[]} };
  state.selectedClip = null;
  render();
}

async function handleAccount() {
  if (!firebaseReady) {
    alert("إعدادات Firebase لم تُضف بعد. أكمل apps/web/src/firebase-config.js أولاً.");
    return;
  }
  if (state.user) {
    if (confirm("هل تريد تسجيل الخروج؟")) { await logout(); state.user = null; render(); }
    return;
  }
  const email = prompt("البريد الإلكتروني لحساب Cap sut");
  if (!email) return;
  const password = prompt("كلمة المرور (8 أحرف على الأقل)");
  if (!password) return;
  const create = confirm("هل هذا حساب جديد؟\nموافق = إنشاء حساب، إلغاء = تسجيل الدخول");
  try { await authenticate(email.trim(), password, create); }
  catch (error) { alert("تعذر تسجيل الدخول: " + error.message); }
}

async function cloudSaveProject() {
  if (!firebaseReady) return alert("إعدادات Firebase غير مكتملة.");
  if (!state.user) return alert("سجّل الدخول أولاً من زر الحساب.");
  try {
    for (const asset of state.project.assets) {
      const file = state.assetFiles.get(asset.id);
      if (!asset.storage_path && file) asset.storage_path = await uploadUserAsset(file, asset.id);
    }
    const id = await saveCloudProject(state.project);
    state.project.project.id = id;
    alert("تم حفظ المشروع سحابياً في Firebase.");
  } catch (error) { alert("تعذر الحفظ السحابي: " + error.message); }
}

async function cloudOpenProject() {
  if (!firebaseReady || !state.user) return alert("سجّل الدخول أولاً بعد إعداد Firebase.");
  try {
    const projects = await listCloudProjects();
    if (!projects.length) return alert("لا توجد مشاريع سحابية في هذا الحساب.");
    const menu = projects.map((item, index) => (index + 1) + ". " + (item.title || item.id)).join("\n");
    const choice = Number(prompt("اختر رقم المشروع لفتحه:\n" + menu));
    if (!Number.isInteger(choice) || choice < 1 || choice > projects.length) return;
    const selected = projects[choice - 1].project;
    if (!selected || selected.schema_version !== "0.1.0") throw new Error("صيغة المشروع غير مدعومة");
    state.project = selected;
    for (const asset of state.project.assets) {
      asset.server_uri = null;
      asset.uri = asset.storage_path ? await resolveUserAsset(asset.storage_path) : "";
    }
    state.assetFiles.clear();
    state.selectedClip = null;
    render();
  } catch (error) { alert("تعذر فتح المشروع: " + error.message); }
}

function saveProject() {
  const payload = JSON.stringify(state.project, null, 2);
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([payload], {type:"application/json"}));
  a.download = (state.project.project.name || "capsut-project") + ".json";
  a.click();
}

function openProject() {
  const input = document.createElement("input");
  input.type = "file"; input.accept = ".json,application/json";
  input.onchange = async () => {
    const parsed = JSON.parse(await input.files[0].text());
    if (parsed.schema_version !== "0.1.0") throw new Error("إصدار ملف مشروع Cap sut غير مدعوم");
    state.project = parsed;
    state.selectedClip = null;
    render();
  };
  input.click();
}

async function exportProject() {
  const base = getApiUrl();
  const token = await getFirebaseIdToken();
  for (const asset of state.project.assets) await ensureAssetOnApi(asset, token);
  const renderProject = structuredClone(state.project);
  for (const asset of renderProject.assets) asset.uri = asset.server_uri;
  const response = await fetch(base + "/v1/renders", {
    method: "POST",
    headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
    body: JSON.stringify({ project: renderProject, format: "mp4" })
  });
  const body = await response.json();
  if (!response.ok) throw new Error(body.error || "فشل تصيير الفيديو");
  const downloadUrl = base + "/v1/renders/" + encodeURIComponent(body.job_id) + "/download";
  const download = await fetch(downloadUrl, { headers: { Authorization: "Bearer " + token } });
  if (!download.ok) throw new Error("تعذر تنزيل ملف الرندر المحمي.");
  const blobUrl = URL.createObjectURL(await download.blob());
  const link = document.createElement("a");
  link.href = blobUrl;
  link.download = body.job_id + ".mp4";
  link.click();
  URL.revokeObjectURL(blobUrl);
  alert("اكتمل التصيير وبدأ تنزيل MP4.");
}

window.addEventListener("capsut:import-generated-video", event => {
  const file = event.detail?.file;
  if (!(file instanceof File) || !file.type.startsWith("video/")) {
    alert("ملف الفيديو الناتج غير صالح.");
    return;
  }
  importFile(file);
});

observeUser(user => { state.user = user; render(); });
render();
