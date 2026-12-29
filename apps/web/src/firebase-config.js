// Firebase Web App configuration from Firebase Console > Project settings > General > Your apps.
// These are public client identifiers. Never place service-account private keys here.
export const firebaseConfig = Object.freeze({
  apiKey: "",
  authDomain: "",
  projectId: "",
  storageBucket: "",
  messagingSenderId: "",
  appId: ""
});

const requiredFields = ["apiKey", "authDomain", "projectId", "storageBucket", "appId"];
const looksLikePlaceholder = value => /^(YOUR_|REPLACE_|<.*>|CHANGE_ME)/i.test(String(value || "").trim());

export const firebaseMissingFields = requiredFields.filter(field => {
  const value = String(firebaseConfig[field] || "").trim();
  return !value || looksLikePlaceholder(value);
});
export const firebaseConfigReady = firebaseMissingFields.length === 0;
