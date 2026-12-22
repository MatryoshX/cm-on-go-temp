"use strict";

const $ = (id) => document.getElementById(id);
const PAGES = ["entries", "form", "passwd", "backup", "install"]; // the pages of the application; one is shown at a time
const MASK = "********";
const REVEAL_MS = 15000; // a password stays visible at most this long, then hides itself
const QR_MS = 30000; // the QR stays visible at most this long
const QUIET = 4; // QR quiet zone (in modules)
const TOAST_MS = 5000; // a notice stays this long; an error stays twice as long
const MAX_TOASTS = 3;
const SVG_NS = "http://www.w3.org/2000/svg";
const RAIL_KEY = "cm-rail"; // sessionStorage: whether the sidebar is collapsed (not a secret)
const CHAR_CHIPS = ["lower", "upper", "digits", "symbols", "hiragana", "katakana", "kanji"]; // at least one stays on
const GROUP = 4; // a secret key is shown in groups of this many characters
const PIN_LENGTH = 6; // the length the generator offers for a PIN
const PASSWORD_LENGTH = 20; // and for a password

// Interface icons: 24 x 24 outlines drawn with strokes, made for this project (docs/ICONS.md).
// A button names its icon in data-icon; the SVG is built here with the DOM, never from a string.
const UI_ICONS = {
  help: "M9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .9-1 1.7v.5M12 17h.01M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0",
  entries: "M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01",
  dice: "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM8 8h.01M16 8h.01M12 12h.01M8 16h.01M16 16h.01",
  key: "M11 12.2 20 3.2M16 7.5 18.5 10M13.5 10 15.5 12M12 15a4 4 0 1 1-8 0 4 4 0 0 1 8 0",
  backup: "M12 4v11M7.5 10.5 12 15l4.5-4.5M4 20h16",
  drive: "M3 15 6 6h12l3 9v5H3zM3 15h18M17 18h.01",
  power: "M12 3v9M6.4 6.4a8 8 0 1 0 11.2 0",
  plus: "M12 5v14M5 12h14",
  minus: "M5 12h14",
  back: "M19 12H5M11 6l-6 6 6 6",
  monitor: "M3 4h18v12H3zM9 20h6M12 16v4",
  sun: "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
  moon: "M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z",
  sliders: "M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1M15 4v4M9 10v4M17 16v4",
  eye: "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
  eyeoff: "M3 3l18 18M10.6 5.1A9.8 9.8 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4.2M6.6 6.6A16.6 16.6 0 0 0 2 12s3.5 7 10 7a9.7 9.7 0 0 0 4.2-.9M9.9 9.9a3 3 0 0 0 4.2 4.2",
  copy: "M9 9h11v11H9zM5 15H4V4h11v1",
  qr: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h2M20 14h1M14 17v4M17 18h4M17 21h4",
  edit: "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
  trash: "M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3",
};

function icon(name) {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "ui-icon");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(SVG_NS, "path");
  path.setAttribute("d", UI_ICONS[name]);
  svg.append(path);
  return svg;
}

for (const button of document.querySelectorAll("[data-icon]")) button.prepend(icon(button.dataset.icon));

// A button that shows a secret: an open eye while it is hidden, a crossed-out eye while it is shown.
// The icon, the name read by screen readers, and the tooltip change together.
function setReveal(button, shown, what) {
  const label = (shown ? "Hide " : "Show ") + what;
  button.querySelector(".ui-icon").replaceWith(icon(shown ? "eyeoff" : "eye"));
  button.setAttribute("aria-label", label);
  button.title = label;
}

// Secret fields are text inputs masked by CSS (-webkit-text-security), not type="password":
// browsers only offer to save a password from a field of type password. A browser cannot be
// forced; if that CSS is not supported we fall back to type="password" so the contents are
// never shown in the clear.
const MASKS_TEXT = typeof CSS !== "undefined" && CSS.supports("-webkit-text-security", "disc");
if (!MASKS_TEXT) for (const field of document.querySelectorAll(".secret")) field.type = "password";

function isMasked(field) {
  return MASKS_TEXT ? field.classList.contains("secret") : field.type === "password";
}

// The password and PIN inputs share one row of buttons (and the generator); the chosen type says
// which of the two is shown.
const typedInput = () => $($("f-type").value === "pin" ? "f-pin" : "f-password");
const passwordName = () => ($("f-type").value === "pin" ? "PIN" : "password");
const SHOW_BUTTONS = {
  "f-password": ["f-show", "password"],
  "f-pin": ["f-show", "PIN"],
  "f-key": ["f-key-show", "secret key"],
};

function maskField(field, masked) {
  if (MASKS_TEXT) field.classList.toggle("secret", masked);
  else field.type = masked ? "password" : "text";
}

// For the fields that have an eye button.
function setMasked(field, masked) {
  maskField(field, masked);
  const [button, what] = SHOW_BUTTONS[field.id];
  setReveal($(button), !masked, what);
}

// The session token arrives in the "#..." part of the address (never sent to the server), is
// moved to sessionStorage (gone when the tab closes), and is removed from the address bar.
let token = sessionStorage.getItem("cm-token") || "";
if (location.hash.length > 1) {
  token = location.hash.slice(1);
  sessionStorage.setItem("cm-token", token);
}
history.replaceState(null, "", location.pathname);

let icons = {}; // service icons: slug -> SVG path data (embedded in cm.exe, see docs/ICONS.md)
let listed = []; // the entries of the last search, in the order the server sent them
const folded = new Set(); // services (lower case) whose group is closed; forgotten on reload
let entry = null; // the entry being viewed (without its password)
let mode = "add"; // "add" or "edit"
let shown = null; // which secret of the viewed entry is shown (a key of SECRETS)
let chosenIcon = ""; // the icon picked by hand for the entry in the form; "" = automatic
let hideTimer = 0;
let idleTimer = 0;
let idleMs = 0; // told by the server when the vault is unlocked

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
    throw new Error("Cannot reach the server. It may have been closed (Lock and quit, locked because of inactivity, or the window was closed).");
  }
  const data = await res.json().catch(() => ({}));
  if (res.status === 401 && data.error === "invalid token") {
    throw new Error("Invalid token. Open the page using the address printed by cm ui.");
  }
  if (!res.ok) throw new Error(data.error || "Request failed (" + res.status + ")");
  watchIdle();
  return data;
}

// Tells the server that this window is closing, so it can lock and stop within seconds. It is a
// plain fetch, not api(): this is not use of the vault, so it must not postpone the idle lock.
// `keepalive` lets the request finish while the page is being unloaded. `pagehide` also fires on
// a reload; the server then sees the page's next call and keeps running. A minimized window
// fires nothing. If the browser is killed nothing is sent, and the server's idle limit applies.
function announceClose() {
  fetch("/api/closed", {
    method: "POST",
    headers: { "X-CM-Token": token },
    cache: "no-store",
    keepalive: true,
  }).catch(() => {});
}

window.addEventListener("pagehide", announceClose);

// The page clears itself when there has been no call to the server for a long time; the server
// counts the same thing and stops by itself, so an abandoned tab does not leave the entry list
// on screen.
function watchIdle() {
  clearTimeout(idleTimer);
  if (idleMs > 0) {
    idleTimer = setTimeout(
      () => endSession("Locked because of inactivity; the server has stopped. Close this window."),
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

// The secrets of an entry as the detail page shows them: where the value appears, its buttons,
// and the endpoint that hands it out.
const SECRETS = {
  password: { name: "password", value: "d-password", button: "d-reveal", copy: "d-copy", endpoint: "/api/password" },
  pin: { name: "PIN", value: "d-pin", button: "d-pin-reveal", copy: "d-pin-copy", endpoint: "/api/pin" },
  secret_key: { name: "secret key", value: "d-key", button: "d-key-reveal", copy: "d-key-copy", endpoint: "/api/secret-key" },
};

// Hides everything that shows the entry's secrets: the values and the QR.
function hideSecrets() {
  clearTimeout(hideTimer);
  shown = null;
  for (const { name, value, button } of Object.values(SECRETS)) {
    $(value).textContent = MASK;
    setReveal($(button), false, name);
  }
  $("d-qr").hidden = true;
}

function hideLater(ms) {
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => {
    hideSecrets();
    say("Hidden automatically.");
  }, ms);
}

// Black QR on white; "dark" holds "1" (dark) or "0" per module, row by row.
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

// A notice that disappears by itself (or when clicked); errors stay longer.
function say(message, isError = false) {
  const box = $("toasts");
  const toast = document.createElement("p");
  toast.className = isError ? "toast error" : "toast";
  toast.setAttribute("role", isError ? "alert" : "status");
  toast.textContent = message;
  toast.addEventListener("click", () => toast.remove());
  setTimeout(() => toast.remove(), isError ? 2 * TOAST_MS : TOAST_MS);
  box.append(toast);
  while (box.children.length > MAX_TOASTS) box.firstChild.remove();
}

// Marks a button while the server derives the key (about a second, on purpose).
function setBusy(id, busy) {
  $(id).disabled = busy;
  $(id).classList.toggle("busy", busy);
  $(id).setAttribute("aria-busy", String(busy));
}

// Asks a yes/no question in a dialog; Esc or Cancel answers no.
function ask(title, text, yesLabel) {
  const dialog = $("confirm");
  $("confirm-title").textContent = title;
  $("confirm-text").textContent = text;
  $("confirm-yes").textContent = yesLabel;
  dialog.returnValue = "";
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "yes"), { once: true });
    dialog.showModal();
    $("confirm-no").focus();
  });
}

function applyTheme(theme) {
  if (theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = theme;
  for (const button of $("theme").children) button.setAttribute("aria-pressed", String(button.dataset.choice === theme));
}

async function loadTheme() {
  try {
    applyTheme((await api("/api/settings")).theme);
  } catch {
    // The start screen already reports a server that cannot be reached.
  }
}

async function guarded(task) {
  try {
    await task();
  } catch (e) {
    say(e.message, true);
  }
}

// Shows one page of the application. "entries" can also show the details of the chosen entry next
// to the list. Whatever was typed on a page that is left is cleared, so secrets do not linger.
function showPage(id, detail = false) {
  for (const page of PAGES) $(page).hidden = page !== id;
  $("detail").hidden = !detail;
  hideSecrets();
  clearGenerated();
  for (const field of ["p-current", "p-new", "p-repeat", "b-password", "b-file", "i-target", "f-password", "f-pin", "f-key"]) $(field).value = "";
  maskField($("p-new"), true); // a suggested passphrase was shown in the clear
  $("i-result").textContent = "";
  const current = id === "form" ? "entries" : id; // adding or editing is part of "Entries"
  for (const button of document.querySelectorAll("#sidebar [data-page]")) {
    if (button.dataset.page === current) button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }
}

function setRail(collapsed) {
  const label = collapsed ? "Expand sidebar" : "Collapse sidebar";
  $("app-view").classList.toggle("rail", collapsed);
  $("btn-rail").setAttribute("aria-label", label);
  $("btn-rail").title = label;
  $("btn-rail").setAttribute("aria-expanded", String(!collapsed));
  sessionStorage.setItem(RAIL_KEY, collapsed ? "1" : "0");
}

// The icons are not secret and are served by cm itself. Without them every entry simply gets
// a letter instead. The list may already be drawn when they arrive (for example after a reload
// with the vault still open), so it is drawn again.
async function loadIcons() {
  try {
    icons = await (await fetch("/icons.json")).json();
  } catch {
    icons = {};
    return;
  }
  if (listed.length > 0) renderList();
  if (!$("form").hidden) refreshIconPreview();
}

// Names people use for a service that differ from the icon's name. Both sides are lower case
// without spaces or punctuation; every target is an icon of icons.json (a test checks it).
const ALIASES = {
  fb: "facebook",
  ig: "instagram",
  insta: "instagram",
  twitter: "x",
  yt: "youtube",
  youtu: "youtube",
  googlemail: "gmail",
  gdrive: "googledrive",
  gcp: "googlecloud",
  chrome: "googlechrome",
  gmaps: "googlemaps",
  appleid: "apple",
  itunes: "apple",
  wa: "whatsapp",
  t: "telegram",
  tg: "telegram",
  epic: "epicgames",
  psn: "playstation",
  playstationnetwork: "playstation",
  battlenet: "battledotnet",
  blizzard: "battledotnet",
  itchio: "itchdotio",
  devto: "devdotto",
  mozillafirefox: "firefox",
  steamcommunity: "steam",
  steampowered: "steam",
  discordapp: "discord",
  transferwise: "wise",
  uplay: "ubisoft",
  riot: "riotgames",
  leagueoflegends: "riotgames",
  cash: "cashapp",
  duck: "duckduckgo",
};
// Labels that come before the top-level domain without naming the site (shopee.co.id).
const SECOND_LEVEL = new Set(["co", "com", "net", "org", "gov", "edu", "ac", "or", "go", "ne"]);
const TONES = 6; // colours for the letter that stands in for a missing icon: the accent and --tone-1..5

// Lower case without spaces and punctuation: "Google Drive" and "git hub" become "googledrive" and "github".
const slugOf = (text) => text.toLowerCase().replace(/[^a-z0-9]/g, "");

// The icon called `slug` or its alias, or "" when there is none. Only icons.json's own names count:
// icons["constructor"] would find a function.
function iconNamed(slug) {
  const name = Object.hasOwn(ALIASES, slug) ? ALIASES[slug] : slug;
  return Object.hasOwn(icons, name) ? name : "";
}

// The name of the site in an address: "github.com" and "gist.github.com/x" both give "github".
function siteSlug(url) {
  const host = url
    .replace(/^[a-z][a-z0-9+.-]*:\/\//i, "") // the scheme
    .split(/[/?#]/)[0] // the path
    .split("@").pop() // a user name in front of the host
    .split(":")[0]; // a port
  const labels = host.split(".");
  labels.pop(); // the top-level domain
  while (labels.length > 1 && SECOND_LEVEL.has(labels[labels.length - 1])) labels.pop();
  return slugOf(labels[labels.length - 1] || "");
}

// Which icon an entry shows: the one chosen by hand, else the one the service's name matches, else
// the one the website in the URL matches. "" means none: the badge then shows a letter.
function resolveIcon({ icon = "", service = "", url = "" }) {
  if (Object.hasOwn(icons, icon)) return icon;
  return iconNamed(slugOf(service)) || iconNamed(siteSlug(url));
}

// The square in front of a name: the icon of `source` (see resolveIcon), or else the first letter
// of `label` in a colour that depends on the label, so the same name always looks the same.
function badge(source, label) {
  const span = document.createElement("span");
  span.className = "badge";
  span.setAttribute("aria-hidden", "true");
  const name = resolveIcon(source);
  if (name) {
    const svg = document.createElementNS(SVG_NS, "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    const path = document.createElementNS(SVG_NS, "path");
    path.setAttribute("d", icons[name]);
    svg.append(path);
    span.append(svg);
  } else {
    const tone = [...label.toLowerCase()].reduce((sum, ch) => (sum * 31 + ch.codePointAt(0)) >>> 0, 7) % TONES;
    if (tone > 0) span.classList.add("tone-" + tone);
    span.textContent = ([...label][0] || "?").toUpperCase();
  }
  return span;
}

// The server sorts the entries of one service next to each other; an entry without a service
// is a group of its own.
function groupEntries(entries) {
  const groups = [];
  for (const e of entries) {
    const last = groups[groups.length - 1];
    if (e.service && last && last.service.toLowerCase() === e.service.toLowerCase()) last.entries.push(e);
    else groups.push({ service: e.service, entries: [e] });
  }
  return groups;
}

function addEntryRow(body, e, grouped) {
  const row = body.insertRow();
  if (grouped) row.className = "member";
  const open = document.createElement("button");
  open.textContent = e.name;
  open.addEventListener("click", () => guarded(() => openDetail(e.name)));
  row.insertCell().append(...(grouped ? [] : [badge(e, e.name)]), open);
  row.insertCell().textContent = e.username;
}

function addGroupRow(body, group, open) {
  const cell = body.insertRow().insertCell();
  cell.colSpan = 2;
  cell.className = "group";
  const toggle = document.createElement("button");
  toggle.setAttribute("aria-expanded", String(open));
  const [first] = group.entries;
  toggle.append(badge({ ...first, service: group.service }, group.service), group.service + " (" + group.entries.length + ")");
  toggle.addEventListener("click", () => {
    const key = group.service.toLowerCase();
    if (!folded.delete(key)) folded.add(key);
    renderList();
  });
  cell.append(toggle);
}

// Groups stay open while searching, so a match is never hidden inside a closed group.
function renderList() {
  const body = $("list").tBodies[0];
  body.replaceChildren();
  const searching = $("search").value !== "";
  $("list").hidden = listed.length === 0;
  $("empty").hidden = listed.length > 0;
  $("empty").textContent = searching
    ? "No entry matches this search."
    : "No entries yet. Use the + button (or press n) to add the first one.";
  for (const group of groupEntries(listed)) {
    if (!group.service) {
      addEntryRow(body, group.entries[0], false);
      continue;
    }
    const open = searching || !folded.has(group.service.toLowerCase());
    addGroupRow(body, group, open);
    if (open) for (const e of group.entries) addEntryRow(body, e, true);
  }
  $("count").textContent = countLabel(listed.length);
}

async function loadList() {
  ({ entries: listed } = await api("/api/entries", { query: $("search").value }));
  renderList();
}

async function openDetail(name) {
  entry = await api("/api/entry", { name });
  showPage("entries", true);
  $("d-name").replaceChildren(badge(entry, entry.service || entry.name), entry.name);
  for (const field of ["service", "username", "email", "url", "notes", "created", "updated"]) {
    $("d-" + field).textContent = entry[field] || "-";
  }
  // An entry has a password, a PIN, a secret key, or several; only the rows that exist are shown.
  $("d-pw-label").hidden = $("d-pw-row").hidden = !entry.has_password;
  $("d-pin-label").hidden = $("d-pin-row").hidden = !entry.has_pin;
  $("d-key-label").hidden = $("d-key-row").hidden = !entry.has_key;
}

// A secret key is read in groups of GROUP characters; what is copied and saved has no spaces.
function spaced(key) {
  return key.match(new RegExp(".{1," + GROUP + "}", "g")).join(" ");
}

// Under the secret key field: how many characters it has once spaces and hyphens are dropped, and
// a note when it is not the 64 hexadecimal characters that many services use.
function keyHint() {
  const key = $("f-key").value.replace(/[\s-]/g, "");
  const hex64 = key.length === 64 && /^[0-9a-fA-F]+$/.test(key);
  $("f-key-hint").textContent = key
    ? key.length + " characters" + (hex64 ? "" : " (not 64 hexadecimal characters; fine if the service made it that way)")
    : "";
}

// Copied by the server (not by the browser) so it can be excluded from the Windows clipboard
// history and cleared automatically.
async function copySecret(body) {
  const { clear_seconds } = await api("/api/copy", body);
  say("Copied; cleared automatically in " + clear_seconds + " seconds if you have not replaced it.");
}

function openForm(editing, withSettings = false) {
  mode = editing ? "edit" : "add";
  showPage("form");
  $("f-title").textContent = editing ? "Edit entry" : "Add entry";
  $("f-name").value = editing ? entry.name : "";
  $("f-service").value = editing ? entry.service : "";
  $("f-username").value = editing ? entry.username : "";
  $("f-email").value = editing ? entry.email : "";
  $("f-url").value = editing ? entry.url : "";
  $("f-notes").value = editing ? entry.notes : "";
  for (const [id, stored] of [["f-password", editing && entry.has_password], ["f-pin", editing && entry.has_pin]]) {
    $(id).value = "";
    setMasked($(id), true);
    $(id).placeholder = stored ? "empty = unchanged" : "";
    $(id + "-clear").checked = false;
  }
  $("f-key").value = "";
  setMasked($("f-key"), true);
  $("f-key").placeholder = editing && entry.has_key ? "empty = unchanged" : "";
  $("f-key-clear").checked = false;
  $("f-key-clear-row").hidden = !(editing && entry.has_key);
  keyHint();
  // An entry opens on the first secret it has: password, then PIN, then secret key.
  const first = !editing || entry.has_password ? "password" : entry.has_pin ? "pin" : "key";
  resetGenerator(first, withSettings);
  chosenIcon = editing ? entry.icon : "";
  showIconPanel(false);
  refreshIconPreview();
  $("f-name").focus();
}

// Leaves the unlock/create screen for the entry list once the server has opened the vault.
async function enterApp(idleSeconds) {
  idleMs = idleSeconds * 1000;
  watchIdle();
  $("unlock-view").hidden = true;
  $("app-view").hidden = false;
  showPage("entries");
  await loadList();
}

// Shows the create form instead of the unlock form when there is no vault yet.
async function chooseStartScreen() {
  try {
    const { exists } = await api("/api/status");
    if (!exists) {
      $("unlock-panel").hidden = true;
      $("create-form").hidden = false;
      $("c-master").focus();
    }
  } catch (e) {
    $("unlock-error").textContent = e.message;
  }
}

$("unlock-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  $("unlock-error").textContent = "";
  setBusy("unlock-button", true);
  try {
    const { idle_seconds } = await api("/api/unlock", { password: $("master").value });
    $("master").value = "";
    await enterApp(idle_seconds);
  } catch (e) {
    $("unlock-error").textContent = e.message;
  } finally {
    setBusy("unlock-button", false);
  }
});

$("create-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  $("unlock-error").textContent = "";
  if ($("c-master").value !== $("c-repeat").value) {
    $("unlock-error").textContent = "The two passwords do not match.";
    return;
  }
  // Measuring this computer's speed takes a few seconds.
  setBusy("create-button", true);
  $("create-button").textContent = "Creating...";
  try {
    const { idle_seconds } = await api("/api/create", { password: $("c-master").value });
    $("c-master").value = "";
    $("c-repeat").value = "";
    maskField($("c-master"), true);
    await enterApp(idle_seconds);
  } catch (e) {
    $("unlock-error").textContent = e.message;
  } finally {
    setBusy("create-button", false);
    $("create-button").textContent = "Create vault";
  }
});

$("search").addEventListener("input", () => guarded(loadList));
$("btn-add").addEventListener("click", () => openForm(false));
$("p-cancel").addEventListener("click", () => showPage("entries"));

for (const button of document.querySelectorAll("#sidebar [data-page]")) {
  button.addEventListener("click", () => {
    showPage(button.dataset.page);
    if (button.dataset.page === "entries") $("search").focus();
  });
}
$("btn-rail").addEventListener("click", () => setRail(!$("app-view").classList.contains("rail")));
setRail(sessionStorage.getItem(RAIL_KEY) === "1");

// A narrow window shows the sidebar as a row on top, where there is nothing to fold.
const narrow = matchMedia("(width <= 48rem)");
const followWidth = () => ($("btn-rail").disabled = narrow.matches);
narrow.addEventListener("change", followWidth);
followWidth();

// Fills a new-master-password box with random words, in the clear so they can be written down.
// The repeat box is left empty, so the words get entered once by hand.
for (const button of document.querySelectorAll("[data-suggest]")) {
  button.addEventListener("click", async () => {
    try {
      const { passphrase } = await api("/api/passphrase");
      const field = $(button.dataset.suggest);
      field.value = passphrase;
      maskField(field, false);
      $(button.dataset.repeat).value = "";
      $("unlock-error").textContent = "";
    } catch (e) {
      // The notices live in the application view, which the start screen does not show.
      if ($("app-view").hidden) $("unlock-error").textContent = e.message;
      else say(e.message, true);
    }
  });
}

// Old copies still open with an old master password; they are deleted only if the user says so.
async function offerToDelete(copies) {
  const sure = await ask(
    "Delete old copies?",
    "These copies beside the vault still open with an old master password:\n" +
      copies.join("\n") +
      "\nDeleting cannot be undone, and a copy may hold entries you have removed since.",
    "Delete copies",
  );
  if (!sure) return;
  const { deleted } = await api("/api/delete-old-copies");
  say("Old copies deleted: " + deleted + ".");
}

$("passwd").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    if ($("p-new").value !== $("p-repeat").value) throw new Error("The two new passwords do not match.");
    const { old_copies } = await api("/api/passwd", { current: $("p-current").value, new: $("p-new").value });
    showPage("entries");
    say("Master password changed; the .bak backup file was updated too.");
    if (old_copies.length > 0) await offerToDelete(old_copies);
  });
});

// A backup file travels as base64 text inside JSON.
function toBase64(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
}

function fromBase64(text) {
  return Uint8Array.from(atob(text), (ch) => ch.charCodeAt(0));
}

function download(name, bytes) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([bytes]));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

// The Save dialog (where the browser has one) opens first, because it needs the click; the
// backup is only requested once a place has been chosen. Without the dialog the browser
// downloads the file to its usual folder.
$("b-create").addEventListener("click", () =>
  guarded(async () => {
    const name = "cm-backup-" + new Date().toLocaleDateString("sv") + ".cmb";
    let handle = null;
    if (window.showSaveFilePicker) {
      try {
        handle = await window.showSaveFilePicker({
          suggestedName: name,
          types: [{ description: "cm backup", accept: { "application/octet-stream": [".cmb"] } }],
        });
      } catch (e) {
        if (e.name === "AbortError") return;
        throw e;
      }
    }
    const { file, entries } = await api("/api/backup");
    const bytes = fromBase64(file);
    if (handle) {
      const out = await handle.createWritable();
      await out.write(bytes);
      await out.close();
    } else {
      download(name, bytes);
    }
    say("Backup saved (" + countLabel(entries) + "). To check it, try Restore on a copy of the vault.");
  }),
);

function countLabel(count) {
  return count === 1 ? "1 entry" : count + " entries";
}

// Sends the chosen backup file and its password; on success the restored vault is open.
async function restoreFrom(fileField, passwordField) {
  const chosen = $(fileField).files[0];
  if (!chosen) throw new Error("Choose a backup file first.");
  const file = toBase64(new Uint8Array(await chosen.arrayBuffer()));
  const result = await api("/api/restore", { file, password: $(passwordField).value });
  $(fileField).value = "";
  $(passwordField).value = "";
  await enterApp(result.idle_seconds);
  say(
    "Vault restored (" + countLabel(result.count) + ")." +
      (result.kept ? " The vault it replaced is kept as " + result.kept + "." : ""),
  );
}

$("b-restore-form").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    const sure = await ask(
      "Replace the whole vault?",
      "The vault is replaced by the backup, and its master password becomes the backup's. The vault it replaces is kept next to it.",
      "Replace vault",
    );
    if (sure) await restoreFrom("b-file", "b-password");
  });
});

// What the installation did, one sentence per line; the server has already checked the copy.
function installSummary(r) {
  const lines = [
    "Installed and checked: " + r.program + " (" + r.kilobytes + " KB). The copy on the drive was read back and is identical to this program" +
      (r.replaced ? "; an older copy was replaced." : "."),
    r.vault_found
      ? "That copy uses the vault at " + r.vault + ", which was found and left untouched."
      : "That copy uses the vault at " + r.vault + ", which does not exist yet. Open the program there to create a vault or restore a backup.",
  ];
  if (r.old_copy) lines.push("A program in the bin folder of that drive was left alone; delete it when you no longer need it.");
  return lines.join("\n");
}

$("i-form").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    const target = $("i-target").value;
    const sure = await ask(
      "Install to " + target.trim() + "?",
      "cm.exe and README.txt are copied there; files with those names are replaced. Your vault is not copied or changed.",
      "Install",
    );
    if (!sure) return;
    $("i-result").textContent = "";
    $("i-button").disabled = true;
    try {
      $("i-result").textContent = installSummary(await api("/api/install", { target }));
    } finally {
      $("i-button").disabled = false;
    }
  });
});

$("show-restore").addEventListener("click", () => {
  $("create-form").hidden = true;
  $("restore-form").hidden = false;
  $("unlock-error").textContent = "";
});
$("restore-back").addEventListener("click", () => {
  $("restore-form").hidden = true;
  $("create-form").hidden = false;
  $("unlock-error").textContent = "";
});
$("restore-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  $("unlock-error").textContent = "";
  setBusy("restore-button", true);
  try {
    await restoreFrom("r-file", "r-password");
  } catch (e) {
    $("unlock-error").textContent = e.message;
  } finally {
    setBusy("restore-button", false);
  }
});

$("btn-quit").addEventListener("click", () =>
  guarded(async () => {
    await api("/api/quit");
    endSession("Vault locked and server stopped. Close this window.");
  }),
);

for (const [field, secret] of Object.entries(SECRETS)) {
  $(secret.button).addEventListener("click", () =>
    guarded(async () => {
      if (shown === field) return hideSecrets();
      const { [field]: value } = await api(secret.endpoint, { name: entry.name });
      hideSecrets();
      $(secret.value).textContent = field === "secret_key" ? spaced(value) : value;
      shown = field;
      setReveal($(secret.button), true, secret.name);
      hideLater(REVEAL_MS);
    }),
  );
  $(secret.copy).addEventListener("click", () => guarded(() => copySecret({ name: entry.name, field })));
}

$("d-qr-btn").addEventListener("click", () =>
  guarded(async () => {
    const qr = await api("/api/qr", { name: entry.name });
    hideSecrets();
    drawQr(qr);
    hideLater(QR_MS);
    say("The QR contains the password only; it disappears automatically in " + QR_MS / 1000 + " seconds.");
  }),
);

$("d-edit").addEventListener("click", () => openForm(true));

$("d-delete").addEventListener("click", () =>
  guarded(async () => {
    if (!(await ask("Delete entry", "Permanently delete the entry '" + entry.name + "'?", "Delete"))) return;
    await api("/api/delete", { name: entry.name });
    entry = null;
    showPage("entries");
    await loadList();
    say("Entry deleted.");
  }),
);

$("form").addEventListener("submit", (ev) => {
  ev.preventDefault();
  guarded(async () => {
    const fields = {
      service: $("f-service").value,
      username: $("f-username").value,
      email: $("f-email").value,
      url: $("f-url").value,
      notes: $("f-notes").value,
      password: $("f-password").value,
      pin: $("f-pin").value,
      secret_key: $("f-key").value,
      icon: chosenIcon,
    };
    if (mode === "edit") {
      fields.clear_password = $("f-password-clear").checked;
      fields.clear_pin = $("f-pin-clear").checked;
      fields.clear_secret_key = $("f-key-clear").checked;
    }
    const saved =
      mode === "add"
        ? await api("/api/add", { name: $("f-name").value, ...fields })
        : await api("/api/edit", { name: entry.name, rename: $("f-name").value, ...fields });
    for (const id of ["f-password", "f-pin", "f-key"]) $(id).value = "";
    await loadList();
    await openDetail(saved.name);
    say("Saved.");
  });
});

// Leaving the form returns to the entry being edited, or to the list when adding.
function leaveForm() {
  showPage("entries", mode === "edit");
}
$("f-cancel").addEventListener("click", leaveForm);
$("f-back").addEventListener("click", leaveForm);
$("f-show").addEventListener("click", () => {
  const field = typedInput();
  setMasked(field, !isMasked(field));
});
$("f-key-show").addEventListener("click", () => {
  const field = $("f-key");
  setMasked(field, !isMasked(field));
});
$("f-key").addEventListener("input", () => {
  keyHint();
  showTypeHint();
});

// The type of the entry form chooses which secret field is shown: a password, a PIN, or a secret
// key. Switching only changes what is shown; whatever was typed in the other fields is kept and
// saved too.
//
// The generator lives in the same form: a dice button fills the password or PIN field using the
// settings of the panel that the sliders button opens. The options are kept only while the
// page is open (they are not saved).
const chip = (name) => document.querySelector('[data-chip="' + name + '"]');
const chipOn = (name) => chip(name).getAttribute("aria-pressed") === "true";

// Shows what the chosen type needs and hides the rest.
function showType() {
  const type = $("f-type").value;
  const key = type === "key";
  const name = passwordName();
  $("f-password-field").hidden = key;
  $("f-key-field").hidden = !key;
  $("g-info").hidden = key;
  $("gen-panel").hidden = key || $("f-options").getAttribute("aria-expanded") !== "true";
  $("g-chips").hidden = type === "pin"; // a PIN is digits only
  $("f-password").hidden = type === "pin";
  $("f-pin").hidden = type !== "pin";
  $("f-password-clear-row").hidden = !(type === "password" && mode === "edit" && entry.has_password);
  $("f-pin-clear-row").hidden = !(type === "pin" && mode === "edit" && entry.has_pin);
  $("f-password-label").textContent = type === "pin" ? "PIN" : "Password";
  $("f-password-label").htmlFor = typedInput().id;
  $("f-random").setAttribute("aria-label", "Generate a " + name);
  $("f-random").title = "Generate a " + name + " (g opens the settings)";
  setMasked(typedInput(), isMasked(typedInput())); // renames the eye button
  showTypeHint();
}

// Said when a field that is not shown holds something that will be saved with the entry.
function showTypeHint() {
  const type = $("f-type").value;
  const typed = [["password", "f-password", "password"], ["pin", "f-pin", "PIN"], ["key", "f-key", "secret key"]]
    .filter(([other, id]) => other !== type && $(id).value)
    .map(([, , name]) => name);
  $("f-type-hint").textContent = typed.length
    ? "The " + typed.join(" and ") + " you typed " + (typed.length > 1 ? "are" : "is") + " kept and saved too."
    : "";
}

function setLengthDefaults() {
  const pin = $("f-type").value === "pin";
  $("g-length").max = pin ? 32 : 256;
  $("g-length").value = pin ? PIN_LENGTH : PASSWORD_LENGTH;
}

function chooseType(type) {
  $("f-type").value = type;
  if (type !== "key") setLengthDefaults(); // a secret key is not generated
  showType();
}

function showSettings(open) {
  $("f-options").setAttribute("aria-expanded", String(open));
  showType();
}

const CHIP_DEFAULTS = [...$("g-chips").children].map((button) => button.getAttribute("aria-pressed"));

// Puts the form back to what index.html declares, so choices never carry over to the next form.
function resetGenerator(type, open) {
  [...$("g-chips").children].forEach((button, i) => button.setAttribute("aria-pressed", CHIP_DEFAULTS[i]));
  clearGenerated();
  $("f-options").setAttribute("aria-expanded", String(open));
  chooseType(type);
}

// What the generator shows besides the password field; cleared whenever the password changes.
function clearGenerated() {
  $("g-info").textContent = "";
}

function generatorRequest() {
  return {
    pin: $("f-type").value === "pin",
    length: Number($("g-length").value),
    lower: chipOn("lower"),
    upper: chipOn("upper"),
    digits: chipOn("digits"),
    symbols: chipOn("symbols"),
    hiragana: chipOn("hiragana"),
    katakana: chipOn("katakana"),
    kanji: chipOn("kanji"),
  };
}

async function fillGeneratedPassword() {
  const result = await api("/api/generate", generatorRequest());
  typedInput().value = result.password;
  setMasked(typedInput(), false);
  $("g-info").textContent = "Strength: about " + result.bits + " bits (" + result.label + ").";
  showTypeHint();
}

$("f-random").addEventListener("click", () => guarded(fillGeneratedPassword));
$("f-options").addEventListener("click", () => showSettings($("f-options").getAttribute("aria-expanded") !== "true"));
for (const id of ["f-password", "f-pin"]) {
  $(id).addEventListener("input", () => {
    clearGenerated();
    showTypeHint();
  });
}
$("f-type").addEventListener("change", () => {
  clearGenerated(); // the strength belongs to the field that was filled
  chooseType($("f-type").value);
});

$("g-chips").addEventListener("click", (ev) => {
  const target = ev.target.closest("[data-chip]");
  if (!target) return;
  target.setAttribute("aria-pressed", String(!chipOn(target.dataset.chip)));
  if (!CHAR_CHIPS.some(chipOn)) {
    target.setAttribute("aria-pressed", "true");
    say("At least one character type must stay on.");
  }
});

// Enter in the length box generates; it must not save the entry.
$("g-length").addEventListener("keydown", (ev) => {
  if (ev.key !== "Enter") return;
  ev.preventDefault();
  guarded(fillGeneratedPassword);
});

// The - and + beside Length move it by one and stop at the min and max of the box.
for (const [id, move] of [["g-less", "stepDown"], ["g-more", "stepUp"]]) {
  $(id).addEventListener("click", () => $("g-length")[move]());
}

// The icon field of the form: a preview of the icon the entry will show, a picker with every icon
// of icons.json, and "Automatic" to let the service or the URL decide.
function refreshIconPreview() {
  const source = { icon: chosenIcon, service: $("f-service").value, url: $("f-url").value };
  const label = $("f-service").value || $("f-name").value;
  $("f-icon-preview").replaceChildren(badge(source, label));
  const found = resolveIcon(source);
  $("f-icon-note").textContent = chosenIcon
    ? "Chosen by hand: " + found + "."
    : found
      ? "Automatic: " + found + ", matched from the service or the URL."
      : "Automatic: no icon matches the service or the URL, so a letter is shown.";
}

function buildIconGrid() {
  const grid = $("icon-grid");
  if (grid.childElementCount > 0) return; // built once, when the picker is first opened
  for (const name of Object.keys(icons).sort()) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "icon-choice";
    button.dataset.name = name;
    button.setAttribute("aria-label", name);
    button.title = name;
    button.append(badge({ icon: name }, name));
    grid.append(button);
  }
}

function filterIcons() {
  const wanted = slugOf($("icon-search").value);
  let shown = 0;
  for (const button of $("icon-grid").children) {
    button.hidden = !button.dataset.name.includes(wanted);
    if (!button.hidden) shown++;
  }
  $("icon-empty").hidden = shown > 0;
}

function showIconPanel(open) {
  $("icon-panel").hidden = !open;
  $("f-icon-choose").setAttribute("aria-expanded", String(open));
  if (!open) return;
  buildIconGrid();
  for (const button of $("icon-grid").children) button.setAttribute("aria-pressed", String(button.dataset.name === chosenIcon));
  $("icon-search").value = "";
  filterIcons();
  $("icon-search").focus();
}

$("f-icon-choose").addEventListener("click", () => showIconPanel($("icon-panel").hidden));
$("f-icon-auto").addEventListener("click", () => {
  chosenIcon = "";
  showIconPanel(false);
  refreshIconPreview();
});
$("icon-search").addEventListener("input", filterIcons);
$("icon-grid").addEventListener("click", (ev) => {
  const target = ev.target.closest("[data-name]");
  if (!target) return;
  chosenIcon = target.dataset.name;
  showIconPanel(false);
  refreshIconPreview();
  $("f-icon-choose").focus();
});
for (const field of ["f-name", "f-service", "f-url"]) $(field).addEventListener("input", refreshIconPreview);

$("theme").addEventListener("click", (ev) => {
  const theme = ev.target.closest("[data-choice]")?.dataset.choice;
  if (!theme) return;
  guarded(async () => {
    applyTheme(theme);
    await api("/api/theme", { theme });
  });
});
$("btn-help").addEventListener("click", () => $("help").showModal());
$("confirm-yes").addEventListener("click", () => $("confirm").close("yes"));
$("confirm-no").addEventListener("click", () => $("confirm").close("no"));

// Esc leaves the open page or the open details (the form counts as Cancel).
function closePage() {
  if (!$("icon-panel").hidden) showIconPanel(false);
  else if (!$("form").hidden) leaveForm();
  else if ($("entries").hidden || !$("detail").hidden) showPage("entries");
}

// Single-key shortcuts work only outside text fields; a dialog handles its own keys.
const SHORTCUTS = {
  "/": () => {
    if ($("entries").hidden) showPage("entries");
    $("search").focus();
  },
  n: () => openForm(false),
  g: () => {
    if ($("form").hidden) return openForm(false, true);
    if ($("f-type").value === "key") chooseType("password"); // a secret key is not generated
    showSettings(true);
  },
  c: () => {
    if (!$("detail").hidden) {
      const field = entry.has_password ? "password" : entry.has_pin ? "pin" : "secret_key";
      guarded(() => copySecret({ name: entry.name, field }));
    }
  },
};

document.addEventListener("keydown", (ev) => {
  if ($("app-view").hidden || document.querySelector("dialog[open]") || ev.ctrlKey || ev.altKey || ev.metaKey) return;
  if (ev.key === "Escape") return closePage();
  const shortcut = SHORTCUTS[ev.key];
  if (shortcut && !ev.target.closest("input, textarea, select")) {
    ev.preventDefault();
    shortcut();
  }
});

chooseStartScreen();
loadTheme();
loadIcons();
