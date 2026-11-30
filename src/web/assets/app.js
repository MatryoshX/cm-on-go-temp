"use strict";

const $ = (id) => document.getElementById(id);
const PANELS = ["detail", "form", "generator", "passwd"];
const MASK = "********";
const REVEAL_MS = 15000; // password terlihat paling lama ini, lalu tersembunyi otomatis
const QR_MS = 30000; // QR terlihat paling lama ini
const QUIET = 4; // zona tenang QR (jumlah modul)

// Kolom rahasia berupa input teks yang disamarkan CSS (-webkit-text-security), bukan
// type="password": browser hanya menawarkan menyimpan password dari kolom bertipe password.
// Browser tidak bisa dipaksa; bila CSS itu tidak didukung, kembali ke type="password" supaya
// isinya tidak pernah terlihat polos.
const MASKS_TEXT = typeof CSS !== "undefined" && CSS.supports("-webkit-text-security", "disc");
if (!MASKS_TEXT) for (const field of document.querySelectorAll(".secret")) field.type = "password";

function isMasked(field) {
  return MASKS_TEXT ? field.classList.contains("secret") : field.type === "password";
}

function setMasked(field, masked) {
  if (MASKS_TEXT) field.classList.toggle("secret", masked);
  else field.type = masked ? "password" : "text";
}

// Token sesi datang lewat bagian "#..." alamat (tidak pernah dikirim ke server), lalu dipindah
// ke sessionStorage (hilang saat tab ditutup) dan dihapus dari bilah alamat.
let token = sessionStorage.getItem("cm-token") || "";
if (location.hash.length > 1) {
  token = location.hash.slice(1);
  sessionStorage.setItem("cm-token", token);
}
history.replaceState(null, "", location.pathname);

let entry = null; // entri yang sedang dilihat (tanpa password)
let mode = "add"; // "add" atau "edit"
let revealed = false;
let generated = "";
let hideTimer = 0;
let idleTimer = 0;
let idleMs = 0; // diberi tahu server saat vault dibuka

async function api(path, body = {}) {
  let res;
  try {
    res = await fetch(path, {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-CM-Token": token },
      body: JSON.stringify(body),
      cache: "no-store",
    });
  } catch {
    throw new Error("Server tidak bisa dihubungi. Mungkin sudah ditutup (Kunci dan keluar, atau dikunci karena idle).");
  }
  const data = await res.json().catch(() => ({}));
  if (res.status === 401 && data.error === "token tidak valid") {
    throw new Error("Token tidak valid. Buka halaman lewat alamat yang dicetak oleh cm ui.");
  }
  if (!res.ok) throw new Error(data.error || "Permintaan gagal (" + res.status + ")");
  watchIdle();
  return data;
}

// Halaman dibersihkan bila lama tidak ada panggilan ke server; server menghitung hal yang sama
// dan berhenti sendiri, jadi tab yang ditinggalkan tidak menyisakan daftar entri di layar.
function watchIdle() {
  clearTimeout(idleTimer);
  if (idleMs > 0) {
    idleTimer = setTimeout(
      () => endSession("Dikunci karena tidak ada aktivitas; server dihentikan. Tutup tab ini."),
      idleMs,
    );
  }
}

function endSession(text) {
  clearTimeout(hideTimer);
  clearTimeout(idleTimer);
  sessionStorage.removeItem("cm-token");
  const message = document.createElement("p");
  message.textContent = text;
  document.body.replaceChildren(message);
}

// Menyembunyikan semua yang menampilkan password entri: teks, tampilan besar, dan QR.
function hideSecrets() {
  clearTimeout(hideTimer);
  revealed = false;
  $("d-password").textContent = MASK;
  $("d-reveal").textContent = "Tampilkan";
  $("d-big").replaceChildren();
  $("d-qr").hidden = true;
}

function hideLater(ms) {
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => {
    hideSecrets();
    say("Password disembunyikan otomatis.");
  }, ms);
}

// Huruf besar dengan warna per jenis dan jarak tiap 4 karakter; jarak hanya tampilan (CSS),
// bukan spasi di dalam teks.
function renderBig(password) {
  const box = $("d-big");
  box.replaceChildren();
  [...password].forEach((ch, i) => {
    const span = document.createElement("span");
    span.textContent = ch;
    if (/[0-9]/.test(ch)) span.classList.add("digit");
    else if (!/[A-Za-z]/.test(ch)) span.classList.add("symbol");
    if (i > 0 && i % 4 === 0) span.classList.add("gap");
    box.append(span);
  });
}

// QR hitam di atas putih; "dark" berisi "1" (gelap) atau "0" per modul, baris demi baris.
function drawQr({ width, dark }) {
  const scale = 6;
  const size = (width + 2 * QUIET) * scale;
  const canvas = $("d-qr");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");
  ctx.fillStyle = "#fff";
  ctx.fillRect(0, 0, size, size);
  ctx.fillStyle = "#000";
  for (let i = 0; i < dark.length; i++) {
    if (dark[i] === "1") {
      ctx.fillRect((QUIET + (i % width)) * scale, (QUIET + Math.floor(i / width)) * scale, scale, scale);
    }
  }
  canvas.hidden = false;
}

function say(message, isError = false) {
  $("status").textContent = message;
  $("status").className = isError ? "error" : "";
}

async function guarded(task) {
  try {
    await task();
  } catch (e) {
    say(e.message, true);
  }
}

function showPanel(id) {
  for (const panel of PANELS) $(panel).hidden = panel !== id;
  hideSecrets();
  generated = "";
  $("g-result").textContent = "";
  $("g-info").textContent = "";
  $("g-copy").hidden = true;
  for (const field of ["p-current", "p-new", "p-repeat"]) $(field).value = "";
  say("");
}

async function loadList() {
  const { entries } = await api("/api/entries", { query: $("search").value });
  const body = $("list").tBodies[0];
  body.replaceChildren();
  for (const e of entries) {
    const row = body.insertRow();
    const open = document.createElement("button");
    open.textContent = e.name;
    open.addEventListener("click", () => guarded(() => openDetail(e.name)));
    row.insertCell().append(open);
    row.insertCell().textContent = e.username;
    row.insertCell().textContent = e.url;
  }
  $("count").textContent = entries.length + " entri";
}

async function openDetail(name) {
  entry = await api("/api/entry", { name });
  showPanel("detail");
  $("d-name").textContent = entry.name;
  for (const field of ["username", "url", "notes", "created", "updated"]) {
    $("d-" + field).textContent = entry[field] || "-";
  }
}

// Disalin oleh server (bukan oleh browser) supaya bisa dikecualikan dari riwayat clipboard
// Windows dan dibersihkan otomatis.
async function copySecret(body) {
  const { clear_seconds } = await api("/api/copy", body);
  say("Disalin; dibersihkan otomatis dalam " + clear_seconds + " detik bila isinya belum Anda ganti.");
}

function openForm(editing) {
  mode = editing ? "edit" : "add";
  showPanel("form");
  $("f-title").textContent = editing ? "Ubah entri" : "Tambah entri";
  $("f-name").value = editing ? entry.name : "";
  $("f-username").value = editing ? entry.username : "";
  $("f-url").value = editing ? entry.url : "";
  $("f-notes").value = editing ? entry.notes : "";
  $("f-password").value = "";
  setMasked($("f-password"), true);
  $("f-password").required = !editing;
  $("f-password").placeholder = editing ? "kosong = tidak diubah" : "";
  $("f-name").focus();
}

$("unlock-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  $("unlock-error").textContent = "";
  $("unlock-button").disabled = true;
  try {
    const { idle_seconds } = await api("/api/unlock", { password: $("master").value });
    idleMs = idle_seconds * 1000;
    watchIdle();
    $("master").value = "";
    $("unlock-view").hidden = true;
    $("app-view").hidden = false;
    await loadList();
  } catch (e) {
    $("unlock-error").textContent = e.message;
  } finally {
    $("unlock-button").disabled = false;
  }
});

$("search").addEventListener("input", () => guarded(loadList));
$("btn-add").addEventListener("click", () => openForm(false));
$("btn-gen").addEventListener("click", () => showPanel("generator"));
$("btn-passwd").addEventListener("click", () => showPanel("passwd"));
$("p-cancel").addEventListener("click", () => showPanel(null));

$("passwd").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    if ($("p-new").value !== $("p-repeat").value) throw new Error("Kedua password baru tidak sama.");
    await api("/api/passwd", { current: $("p-current").value, new: $("p-new").value });
    showPanel(null);
    say("Master password diganti; file cadangan .bak ikut diperbarui.");
  });
});

$("btn-quit").addEventListener("click", () =>
  guarded(async () => {
    await api("/api/quit");
    endSession("Vault dikunci dan server dihentikan. Tutup tab ini.");
  }),
);

$("d-reveal").addEventListener("click", () =>
  guarded(async () => {
    if (revealed) return hideSecrets();
    const { password } = await api("/api/password", { name: entry.name });
    hideSecrets();
    $("d-password").textContent = password;
    revealed = true;
    $("d-reveal").textContent = "Sembunyikan";
    hideLater(REVEAL_MS);
  }),
);

$("d-big-btn").addEventListener("click", () =>
  guarded(async () => {
    const { password } = await api("/api/password", { name: entry.name });
    hideSecrets();
    renderBig(password);
    hideLater(REVEAL_MS);
  }),
);

$("d-qr-btn").addEventListener("click", () =>
  guarded(async () => {
    const qr = await api("/api/qr", { name: entry.name });
    hideSecrets();
    drawQr(qr);
    hideLater(QR_MS);
    say("QR berisi password saja; hilang otomatis dalam " + QR_MS / 1000 + " detik.");
  }),
);

$("d-copy").addEventListener("click", () => guarded(() => copySecret({ name: entry.name })));
$("d-edit").addEventListener("click", () => openForm(true));

$("d-delete").addEventListener("click", () =>
  guarded(async () => {
    if (!confirm("Hapus entri '" + entry.name + "' secara permanen?")) return;
    await api("/api/delete", { name: entry.name });
    entry = null;
    showPanel(null);
    await loadList();
    say("Entri dihapus.");
  }),
);

$("form").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    const fields = {
      username: $("f-username").value,
      url: $("f-url").value,
      notes: $("f-notes").value,
      password: $("f-password").value,
    };
    const saved =
      mode === "add"
        ? await api("/api/add", { name: $("f-name").value, ...fields })
        : await api("/api/edit", { name: entry.name, rename: $("f-name").value, ...fields });
    $("f-password").value = "";
    await loadList();
    await openDetail(saved.name);
    say("Tersimpan.");
  });
});

$("f-cancel").addEventListener("click", () => showPanel(mode === "edit" ? "detail" : null));
$("f-show").addEventListener("click", () => {
  const field = $("f-password");
  setMasked(field, !isMasked(field));
});
$("f-generate").addEventListener("click", () =>
  guarded(async () => {
    const result = await api("/api/generate", {
      length: 20, lower: true, upper: true, digits: true, symbols: true, no_ambiguous: false,
    });
    $("f-password").value = result.password;
    setMasked($("f-password"), false);
  }),
);

$("generator").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    const typing = $("g-typing").checked;
    const result = await api("/api/generate", {
      pin: $("g-kind").value === "pin",
      length: Number($("g-length").value),
      lower: $("g-lower").checked,
      upper: $("g-upper").checked,
      digits: $("g-digits").checked,
      symbols: $("g-symbols").checked,
      no_ambiguous: typing,
      group: typing ? 4 : 0,
    });
    generated = result.password;
    $("g-result").textContent = result.display;
    $("g-info").textContent =
      "Kekuatan: sekitar " + result.bits + " bit (" + result.label + ")." +
      (typing ? " Spasi hanya pemisah tampilan, bukan bagian password." : "");
    $("g-copy").hidden = false;
    say("");
  });
});
$("g-copy").addEventListener("click", () => guarded(() => copySecret({ text: generated })));
