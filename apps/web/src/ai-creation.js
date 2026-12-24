const root = document.querySelector("#app");
let mode = "image";

function addAIStudioButton() {
  const topbar = root?.querySelector(".topbar");
  if (!topbar || topbar.querySelector("#ai-studio-open")) return;
  const button = document.createElement("button");
  button.id = "ai-studio-open";
  button.textContent = "استوديو الذكاء الاصطناعي";
  button.title = "توليد الصور والفيديو";
  topbar.insertBefore(button, topbar.querySelector("#export"));
  button.addEventListener("click", openAIStudio);
}

function openAIStudio() {
  document.querySelector("#ai-studio-panel")?.remove();
  const panel = document.createElement("div");
  panel.id = "ai-studio-panel";
  panel.dir = "rtl";
  panel.innerHTML = `
    <section class="ai-studio-dialog" role="dialog" aria-modal="true" aria-labelledby="ai-studio-title">
      <header class="ai-studio-head"><div><h2 id="ai-studio-title">استوديو الإنشاء بالذكاء الاصطناعي</h2><p>واجهة التوليد المجاني بالذكاء الاصطناعي؛ لن تُفعّل حتى يتصل محرك مفتوح المصدر مجاني.</p></div><button id="ai-studio-close">إغلاق ✕</button></header>
      <div class="ai-studio-free-notice">محرك Cap sut المجاني مفتوح المصدر قيد التجهيز. لن نستخدم خدمات مدفوعة أو نطلب مفاتيح API أو رموزًا أو بيانات دفع.</div>
      <div class="ai-studio-tabs"><button data-mode="image" class="active">نص ← صورة</button><button data-mode="video">نص ← فيديو</button></div>
      <label class="ai-studio-field" id="ai-studio-prompt-label"><span id="ai-studio-prompt-title">اكتب وصف الصورة</span><textarea id="ai-studio-prompt" rows="5" maxlength="1200" placeholder="مثال: مشهد سينمائي لمدينة صنعاء القديمة وقت الغروب، إضاءة ذهبية وتفاصيل واقعية…"></textarea></label>
      <label class="ai-studio-field">جودة الصورة<select id="ai-studio-quality"><option value="4">سريعة — 4 خطوات</option><option value="8">أعلى جودة — 8 خطوات</option></select></label>
      <div class="ai-studio-status" id="ai-studio-status">لا يلزم رابط API أو تسجيل مدفوع. محرك التوليد المجاني قيد التجهيز.</div>
      <div id="ai-studio-result" class="ai-studio-result"></div>
      <footer class="ai-studio-actions"><button id="ai-studio-generate" class="primary">إنشاء الصورة</button></footer>
    </section>`;
  document.body.append(panel);
  panel.querySelector("#ai-studio-close").addEventListener("click", () => panel.remove());
  panel.addEventListener("click", event => { if (event.target === panel) panel.remove(); });
  panel.querySelectorAll("[data-mode]").forEach(button => button.addEventListener("click", () => setMode(button.dataset.mode)));
  panel.querySelector("#ai-studio-generate").addEventListener("click", generate);
  setMode("image");
}

function setStatus(message) {
  const node = document.querySelector("#ai-studio-status");
  if (node) node.textContent = message;
}

function setMode(next) {
  mode = next === "video" ? "video" : "image";
  const panel = document.querySelector("#ai-studio-panel");
  if (!panel) return;
  panel.querySelectorAll("[data-mode]").forEach(button => button.classList.toggle("active", button.dataset.mode === mode));
  const button = panel.querySelector("#ai-studio-generate");
  button.textContent = mode === "video" ? "توليد فيديو مجاني" : "إنشاء صورة مجانية";
  const label = panel.querySelector("#ai-studio-prompt-title");
  const prompt = panel.querySelector("#ai-studio-prompt");
  const quality = panel.querySelector("#ai-studio-quality")?.closest(".ai-studio-field");
  if (label) label.textContent = mode === "video" ? "اكتب وصف الفيديو" : "اكتب وصف الصورة";
  if (prompt) prompt.placeholder = mode === "video"
    ? "مثال: لقطة سينمائية لطائرة تحلق فوق جبال اليمن عند الشروق…"
    : "مثال: مشهد سينمائي لمدينة صنعاء القديمة وقت الغروب…";
  if (quality) quality.hidden = mode === "video";
  setStatus("وضع مجاني فقط. محرك التوليد المفتوح المصدر غير متصل بعد؛ لن يتم إرسال طلب إلى FAL أو Golpo أو أي مزود مدفوع.");
}

function generate() {
  if (mode === "video") return generateVideo();
  const prompt = document.querySelector("#ai-studio-prompt")?.value.trim() || "";
  if (prompt.length < 3) return setStatus("اكتب وصفًا واضحًا أولًا.");
  setStatus("التوليد المجاني غير متاح بعد لأن محرك ComfyUI المفتوح المصدر لم يُربط. لم يتم إرسال أي طلب ولن تُخصم أي رسوم.");
}

function generateVideo() {
  setStatus("التوليد المجاني للفيديو غير متاح بعد. نعمل على ربط نماذج مفتوحة المصدر عبر ComfyUI؛ لا يوجد مزود مدفوع بديل.");
}

const style = document.createElement("style");
style.textContent = `
#ai-studio-panel{position:fixed;inset:0;z-index:12000;background:#000c;display:grid;place-items:center;padding:14px;color:#edf2fa;font-family:system-ui,sans-serif}
.ai-studio-dialog{width:min(760px,100%);max-height:94vh;overflow:auto;background:#111a28;border:1px solid #ffffff2a;border-radius:18px;padding:20px;box-shadow:0 24px 80px #000a}
.ai-studio-head,.ai-studio-actions,.ai-studio-tabs{display:flex;align-items:center;gap:10px;justify-content:space-between}.ai-studio-free-notice{padding:14px;margin:12px 0;background:#18332f;border:1px solid #39d8c866;border-radius:10px;color:#bdf7e9;font-size:13px;line-height:1.8}.ai-studio-head h2{margin:0;font-size:21px}.ai-studio-head p,.ai-studio-auth small{color:#a9b6c8;font-size:13px;margin:5px 0 14px}
.ai-studio-field{display:flex;flex-direction:column;gap:7px;margin:12px 0;font-size:13px;color:#d9e2f0}.ai-studio-field textarea,.ai-studio-field select,.ai-studio-field input,.ai-studio-auth input{width:100%;box-sizing:border-box;background:#09111d;border:1px solid #39465a;border-radius:9px;padding:12px;color:#fff;font:inherit}
.ai-studio-auth{display:grid;gap:9px;padding:12px;border:1px solid #ffffff1c;border-radius:10px}.ai-studio-auth>div{display:flex;gap:8px;align-items:center;flex-wrap:wrap}.ai-studio-auth span{color:#8ee9de;font-size:12px}
.ai-studio-tabs{justify-content:flex-start;border-bottom:1px solid #ffffff1b;margin:15px 0}.ai-studio-tabs button.active{background:#7861e9;border-color:#7861e9;color:white}
.ai-studio-status{margin:14px 0;padding:12px;background:#202b3d;border-radius:9px;color:#cbd8eb;font-size:13px;line-height:1.7}
.ai-studio-result{display:grid;gap:10px;justify-items:start}.ai-studio-result img{max-width:100%;max-height:420px;border-radius:10px}.ai-studio-result a{color:#8ee9de}
.ai-studio-actions{justify-content:flex-start;margin-top:15px}.ai-studio-actions .primary{background:linear-gradient(135deg,#8b78ff,#624be8);color:white;border:0;font-weight:700;padding:11px 20px}.ai-studio-actions button,.ai-studio-head button,.ai-studio-tabs button,.ai-studio-auth button{border-radius:9px;padding:9px 13px;cursor:pointer}.ai-studio-actions button:disabled{opacity:.55;cursor:wait}
@media(max-width:600px){.ai-studio-dialog{padding:14px}.ai-studio-head h2{font-size:17px}}
`;
document.head.append(style);
if (root) { new MutationObserver(addAIStudioButton).observe(root,{childList:true,subtree:true}); addAIStudioButton(); }
