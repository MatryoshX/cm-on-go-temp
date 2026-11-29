"use strict";

const $ = (id) => document.getElementById(id);
const PANELS = ["detail", "form", "generator", "passwd"];
const MASK = "********";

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
    throw new Error("Server tidak bisa dihubungi. Mungkin sudah ditutup.");
  }
  const data = await res.json().catch(() => ({}));
  if (res.status === 401 && data.error === "token tidak valid") {
    throw new Error("Token tidak valid. Buka halaman lewat alamat yang dicetak oleh cm ui.");
  }
  if (!res.ok) throw new Error(data.error || "Permintaan gagal (" + res.status + ")");
  return data;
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
  revealed = false;
  generated = "";
  $("d-password").textContent = MASK;
  $("d-reveal").textContent = "Tampilkan";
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

async function copyText(text) {
  await navigator.clipboard.writeText(text);
  say("Disalin ke clipboard. Hapus clipboard sendiri setelah dipakai.");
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
  $("f-password").type = "password";
  $("f-password").required = !editing;
  $("f-password").placeholder = editing ? "kosong = tidak diubah" : "";
  $("f-name").focus();
}

$("unlock-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  $("unlock-error").textContent = "";
  $("unlock-button").disabled = true;
  try {
    await api("/api/unlock", { password: $("master").value });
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
    sessionStorage.removeItem("cm-token");
    const message = document.createElement("p");
    message.textContent = "Vault dikunci dan server dihentikan. Tutup tab ini.";
    document.body.replaceChildren(message);
  }),
);

$("d-reveal").addEventListener("click", () =>
  guarded(async () => {
    if (!revealed) {
      const { password } = await api("/api/password", { name: entry.name });
      $("d-password").textContent = password;
    } else {
      $("d-password").textContent = MASK;
    }
    revealed = !revealed;
    $("d-reveal").textContent = revealed ? "Sembunyikan" : "Tampilkan";
  }),
);

$("d-copy").addEventListener("click", () =>
  guarded(async () => copyText((await api("/api/password", { name: entry.name })).password)),
);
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
  field.type = field.type === "password" ? "text" : "password";
});
$("f-generate").addEventListener("click", () =>
  guarded(async () => {
    const result = await api("/api/generate", {
      length: 20, lower: true, upper: true, digits: true, symbols: true, no_ambiguous: false,
    });
    $("f-password").value = result.password;
    $("f-password").type = "text";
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
$("g-copy").addEventListener("click", () => guarded(() => copyText(generated)));
