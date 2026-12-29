import { initializeApp, getApps } from "https://www.gstatic.com/firebasejs/11.10.0/firebase-app.js";
import {
  getAuth, onAuthStateChanged, createUserWithEmailAndPassword,
  signInWithEmailAndPassword, signOut, setPersistence, browserLocalPersistence
} from "https://www.gstatic.com/firebasejs/11.10.0/firebase-auth.js";
import {
  getFirestore, collection, doc, setDoc, getDocs, query, orderBy, serverTimestamp
} from "https://www.gstatic.com/firebasejs/11.10.0/firebase-firestore.js";
import {
  getStorage, ref, uploadBytesResumable, getDownloadURL
} from "https://www.gstatic.com/firebasejs/11.10.0/firebase-storage.js";
import { firebaseConfig } from "./firebase-config.js";

import { firebaseConfigReady, firebaseMissingFields } from "./firebase-config.js";
export const firebaseReady = firebaseConfigReady;
export const firebaseSetupStatus = Object.freeze({
  ready: firebaseReady,
  missingFields: firebaseMissingFields
});

let app, auth, db, storage;
if (firebaseReady) {
  app = getApps().length ? getApps()[0] : initializeApp(firebaseConfig);
  auth = getAuth(app);
  db = getFirestore(app);
  storage = getStorage(app);
  await setPersistence(auth, browserLocalPersistence);
}

export function observeUser(callback) {
  if (!firebaseReady) { callback(null); return () => {}; }
  return onAuthStateChanged(auth, callback);
}

export async function authenticate(email, password, createAccount = false) {
  if (!firebaseReady) throw new Error("إعدادات Firebase غير مكتملة في firebase-config.js");
  const credential = createAccount
    ? await createUserWithEmailAndPassword(auth, email, password)
    : await signInWithEmailAndPassword(auth, email, password);
  return credential.user;
}

export async function logout() {
  if (!firebaseReady) throw new Error("Firebase غير مهيأ");
  await signOut(auth);
}

export async function uploadUserAsset(file, assetId, onProgress = () => {}) {
  if (!auth?.currentUser) throw new Error("سجّل الدخول أولاً لرفع الوسائط إلى السحابة");
  const safeName = file.name.replace(/[^\p{L}\p{N}._-]/gu, "_").slice(0, 120) || "asset";
  const objectRef = ref(storage, `users/${auth.currentUser.uid}/assets/${assetId}/${safeName}`);
  const task = uploadBytesResumable(objectRef, file, { contentType: file.type || "application/octet-stream" });
  await new Promise((resolve, reject) => {
    task.on("state_changed", snapshot => {
      onProgress(snapshot.totalBytes ? snapshot.bytesTransferred / snapshot.totalBytes : 0);
    }, reject, resolve);
  });
  return objectRef.fullPath;
}

export async function saveCloudProject(project) {
  const user = auth?.currentUser;
  if (!user) throw new Error("سجّل الدخول أولاً");
  const projectId = project.project.id || crypto.randomUUID();
  const cleanProject = structuredClone(project);
  cleanProject.project.id = projectId;
  cleanProject.assets = cleanProject.assets.map(asset => {
    const { server_uri, ...storedAsset } = asset;
    return { ...storedAsset, uri: null };
  });
  const projectRef = doc(db, "users", user.uid, "projects", projectId);
  await setDoc(projectRef, {
    title: cleanProject.project.name || "مشروع بلا عنوان",
    schema_version: cleanProject.schema_version,
    project: cleanProject,
    updated_at: serverTimestamp()
  }, { merge: true });
  return projectId;
}

export async function listCloudProjects() {
  const user = auth?.currentUser;
  if (!user) throw new Error("سجّل الدخول أولاً");
  const projectsRef = collection(db, "users", user.uid, "projects");
  const snapshot = await getDocs(query(projectsRef, orderBy("updated_at", "desc")));
  return snapshot.docs.map(item => ({ id: item.id, ...item.data() }));
}

export async function getFirebaseIdToken(forceRefresh = false) {
  const user = auth?.currentUser;
  if (!user) throw new Error("سجّل الدخول أولاً");
  return user.getIdToken(forceRefresh);
}
