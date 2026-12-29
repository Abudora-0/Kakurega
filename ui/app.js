const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const appWindow = window.__TAURI__.window.getCurrentWindow();

const $ = (id) => document.getElementById(id);
const reader = $("reader");
const settingsForm = $("settings-form");
const pinForm = $("pin-form");
const keyForm = $("key-form");
const profileForm = $("profile-form");
const panels = ["phone", "sources", "profiles", "stats", "settings"].map((name) => ({
  panel: $(`${name}-panel`),
  button: $(`open-${name}`),
}));

// the phone counts as up to date if it synced this shortly before the app opened
const RECENT = 10 * 60000;

let status;
let loadedProfile;
let shownAddress;
let readerPath = "";
let resumePath;
let editing;
let flash;
let flashTimer;
let bannerRun;
const dismissed = new Set();

function el(tag, props, ...children) {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}

const button = (text, onclick, props) => el("button", { type: "button", textContent: text, onclick, ...props });

function ago(time) {
  const minutes = Math.round((Date.now() - time) / 60000);
  const format = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
  if (minutes < 60) return format.format(-minutes, "minute");
  if (minutes < 1440) return format.format(-Math.round(minutes / 60), "hour");
  return format.format(-Math.round(minutes / 1440), "day");
}

// "2026-12-25 01:52:00.639 +0000 UTC"
const phoneTime = (at) => new Date(`${at.slice(0, 19).replace(" ", "T")}Z`).getTime();

const activeProfile = () => status.profiles.find((p) => p.id === status.profile);

const bothReady = () => status.reader.kind === "ready" && status.syncServer.kind === "ready";

// one word for the strip, the rest goes in its tooltip
function summary({ reader, syncServer, desktopSync, phoneSync }) {
  if (reader.kind === "failed") return ["failed", "Stopped", reader.message];
  if (syncServer.kind === "failed") return ["failed", "No sync", syncServer.message];
  if (!bothReady()) return ["busy", "Starting", ""];
  if (desktopSync.kind === "running") return ["busy", "Syncing", "Syncing this PC"];
  if (desktopSync.kind === "failed") return ["failed", "Sync failed", desktopSync.detail];

  const parts = [];
  if (desktopSync.kind === "done") parts.push(`This PC synced ${ago(desktopSync.detail)}.`);
  if (phoneSync) parts.push(`Phone synced ${ago(phoneTime(phoneSync.at))}.`);
  return ["ready", desktopSync.kind === "done" ? "Synced" : "Ready", parts.join(" ")];
}

// what could be said above the library, most urgent first
function banners(kind, detail) {
  const session = `${status.profile}:${status.openedAt}`;
  const phone = status.phoneSync;
  return [
    kind === "failed" && { key: `${session}:${detail}`, text: detail, bad: true },
    flash && { key: `flash:${flash}`, text: flash },
    // the outcome of something just done goes ahead of the standing reminders
    status.note && { key: status.note, text: status.note },
    bothReady() &&
      !status.hasSyncKey && {
        key: `${session}:setup`,
        text: "Syncing with your phone is not set up for this profile.",
        action: "Set up",
        run: openPhone,
      },
    bothReady() &&
      status.hasSyncKey &&
      (!phone || phoneTime(phone.at) < status.openedAt - RECENT) && {
        key: `${session}:remind`,
        text: `Open ${activeProfile().phoneApp} on your phone and tap Sync now, so this library is up to date.`,
        action: "Show me how",
        run: openPhone,
      },
    status.update && {
      key: `update:${status.update}`,
      text: `Kakurega ${status.update} is out.`,
      action: "Update now",
      run: installUpdate,
    },
  ].filter(Boolean);
}

function renderBanner(kind, detail) {
  const banner = banners(kind, detail).find((b) => !dismissed.has(b.key));
  bannerRun = banner?.run;
  $("banner").hidden = !banner;
  if (!banner) return;
  $("banner").className = banner.bad ? "bad" : "";
  $("banner").dataset.key = banner.key;
  $("banner-text").textContent = banner.text;
  $("banner-action").hidden = !banner.action;
  $("banner-action").textContent = banner.action ?? "";
  $("banner-close").textContent = banner.action ? "Later" : "Dismiss";
}

// a passing message above the library
function say(text) {
  flash = text;
  dismissed.delete(`flash:${text}`);
  clearTimeout(flashTimer);
  flashTimer = setTimeout(() => (flash = undefined), 8000);
  const [kind, , detail] = summary(status);
  renderBanner(kind, detail);
}

async function installUpdate() {
  say("Downloading the update");
  await invoke("install_update").catch(say);
}

function showReader(url) {
  readerPath = "";
  showResume();
  reader.src = url;
  reader.hidden = false;
  $("boot").hidden = true;
}

// back to the opening screen, for a profile switch
function unloadReader() {
  loadedProfile = undefined;
  readerPath = "";
  showResume();
  reader.removeAttribute("src");
  reader.hidden = true;
  $("boot").hidden = false;
}

function renderBoot(next) {
  const failed = next.reader.kind === "failed";
  const name = next.profiles.length > 1 ? activeProfile().name : "your hideout";
  $("boot-text").textContent = failed
    ? next.reader.message
    : (next.setup ?? next.busy ?? `Opening ${name}`);
  $("boot-progress").hidden = failed;
}

function render(next) {
  const previous = status;
  status = next;
  document.documentElement.dataset.appearance = next.appearance;
  $("day-night-icon").setAttribute("href", next.appearance === "ink" ? "#i-sun" : "#i-moon");
  $("day-night-word").textContent = next.appearance === "ink" ? "Day" : "Night";
  $("profile-name").textContent = activeProfile().name;
  $("open-profiles").title = `Profile: ${activeProfile().name}`;

  const sameProfile = previous?.profile === next.profile;
  if (previous && !sameProfile) closePanels();
  // a phone sync that arrives while we watch is worth confirming
  if (sameProfile && next.phoneSync && previous.phoneSync?.at !== next.phoneSync.at) {
    if (phoneTime(next.phoneSync.at) > next.openedAt) say("Your phone just synced.");
  }

  const [kind, word, detail] = summary(next);
  $("state").dataset.kind = kind;
  $("state").title = detail;
  $("state-word").textContent = word;
  renderBanner(kind, detail);

  $("sync-now").disabled = !bothReady() || next.desktopSync.kind === "running";
  $("open-sources").disabled = next.reader.kind !== "ready";
  $("open-syncyomi").disabled = next.syncServer.kind !== "ready";
  $("open-stats").disabled = next.reader.kind !== "ready";
  keyForm.querySelector("[type=submit]").disabled = next.reader.kind !== "ready";
  $("lock-now").hidden = !next.hasPin;
  $("current-pin").hidden = !next.hasAppPin;
  $("remove-pin").hidden = !next.hasAppPin;
  $("pin-label").textContent = activeProfile().hasPin ? `PIN for ${activeProfile().name}` : "PIN";

  if (loadedProfile && (next.busy || loadedProfile !== next.profile)) unloadReader();
  if (next.reader.kind === "ready" && !next.busy && !loadedProfile) {
    loadedProfile = next.profile;
    showReader(next.readerUrl);
  }
  if (!loadedProfile) renderBoot(next);
  // a finished sync may have moved where we were
  if (previous?.desktopSync.kind === "running" && next.desktopSync.kind === "done") showResume();
  // series were added or moved away
  if (sameProfile && previous.revision !== next.revision) reloadReader(readerPath);

  const wasLocked = !$("lock").hidden;
  $("lock").hidden = !next.locked;
  // nothing behind the lock can be seen or typed into
  $("app").inert = next.locked;
  $("app").style.visibility = next.locked ? "hidden" : "";
  if (next.locked && !wasLocked) {
    closePanels();
    $("unlock-form").reset();
    $("unlock-note").textContent = "";
    $("unlock-form").elements.pin.focus();
  }

  $("closing").hidden = !next.closing;
}

// the strip belongs to the library page only
async function showResume() {
  const onLibrary = readerPath === "/library";
  const resume = onLibrary ? await invoke("resume").catch(() => null) : null;
  // the page may have changed while we were asking
  if (onLibrary && readerPath !== "/library") return;

  $("resume").hidden = !resume;
  if (!resume) return;
  resumePath = resume.path;
  $("resume-title").textContent = resume.title;
  $("resume-detail").textContent = resume.detail;
  $("resume-cover").hidden = !resume.cover;
  if (resume.cover) $("resume-cover").src = status.readerUrl + resume.cover;
  $("resume-bar").hidden = !resume.percent;
  $("resume-bar").firstElementChild.style.width = `${resume.percent}%`;
}

window.addEventListener("message", (event) => {
  if (event.source !== reader.contentWindow || event.origin !== status?.readerUrl) return;
  if (event.data?.kakurega !== "path") return;
  readerPath = event.data.path;
  showResume();
});

function markOpenPanel() {
  for (const { panel, button } of panels) button.classList.toggle("open", !panel.hidden);
}

function openPanel(wanted) {
  for (const { panel } of panels) panel.hidden = panel !== wanted || !panel.hidden;
  markOpenPanel();
  return !wanted.hidden;
}

function closePanels() {
  for (const { panel } of panels) panel.hidden = true;
  markOpenPanel();
}

/* Phone */

async function showPhone() {
  const setup = await invoke("phone_setup");
  shownAddress = setup.address;
  $("phone-address").textContent = setup.address ?? "No network found";
  $("address-saved").hidden = !setup.address;

  const warning = !setup.openToNetwork
    ? 'SyncYomi only accepts this PC. Set host = "0.0.0.0" in its config.toml.'
    : setup.previousAddress
      ? `The address changed. Your phone may still have ${setup.previousAddress}.`
      : "";
  $("phone-warning").textContent = warning;
  $("phone-warning").hidden = !warning;

  const profile = activeProfile();
  for (const node of document.querySelectorAll(".phone-app")) node.textContent = profile.phoneApp;
  for (const node of document.querySelectorAll(".profile-label")) node.textContent = profile.name;
  keyForm.elements.key.placeholder = status.hasSyncKey ? "A key is saved" : "";

  $("away-address").textContent = setup.awayAddress ?? "";
  $("away-address").hidden = !setup.awayAddress;
  $("away-text").textContent = setup.awayAddress
    ? "Put this address on the phone instead and turn Tailscale on there. It works at home too."
    : setup.hasTailscale
      ? "Tailscale is installed but not connected. Open it and sign in."
      : "To sync from anywhere, install Tailscale (tailscale.com/download) on this PC and your phone, with the same account. It is free for personal use.";

  const phone = status.phoneSync;
  $("phone-stamp").hidden = !phone;
  $("phone-last").textContent = phone
    ? `Phone synced ${ago(phoneTime(phone.at))} (${phone.device}).`
    : "No phone sync recorded yet.";
}

function openPhone() {
  if (!openPanel($("phone-panel"))) return;
  keyForm.reset();
  $("key-note").textContent = "";
  showPhone();
}

keyForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const key = keyForm.elements.key.value;
  if (!key.trim()) return;
  try {
    await invoke("set_sync_key", { key });
    keyForm.reset();
    $("key-note").textContent = "Saved. This PC is syncing now.";
    status = await invoke("status");
    showPhone();
  } catch (message) {
    $("key-note").textContent = message;
  }
});

/* Sources */

function move(series) {
  closePanels();
  showReader(`${status.readerUrl}/migrate/source/${series.sourceId}/manga/${series.id}/search`);
}

const seriesList = (series) =>
  el(
    "ul",
    { className: "list" },
    ...series.map((s) => el("li", {}, el("div", { textContent: s.title }), button("Move", () => move(s)))),
  );

const section = (title, text, ...children) =>
  el("section", {}, el("h3", { textContent: title }), el("p", { className: "muted", textContent: text }), ...children);

async function testSources(sources, list) {
  list.replaceChildren();
  for (const source of sources) {
    const result = el("p", { className: "muted", textContent: "Testing…" });
    const row = el("li", {}, el("div", {}, el("strong", { textContent: source.name }), result));
    list.append(row);
    try {
      await invoke("check_source", { source: source.id });
      result.textContent = "Working";
    } catch (message) {
      result.textContent = `Not working: ${message}`;
      result.className = "warning";
      const reinstall = button("Reinstall", async () => {
        reinstall.disabled = true;
        result.textContent = "Reinstalling…";
        try {
          await invoke("reinstall_extension", { package: source.pkg });
          await invoke("check_source", { source: source.id });
          result.textContent = "Working again";
          result.className = "muted";
        } catch (error) {
          result.textContent = `Still not working. Move these series. ${error}`;
        }
      });
      row.append(reinstall, seriesList(source.series));
    }
  }
}

async function showSources() {
  const body = $("sources-body");
  body.replaceChildren(el("p", { textContent: "Checking your extensions…" }));
  let report;
  try {
    report = await invoke("extension_report");
  } catch (message) {
    body.replaceChildren(el("p", { className: "warning", textContent: message }));
    return;
  }

  const parts = [];
  const { updates, obsolete, missing, sources } = report;
  if (updates.length) {
    const update = button(
      "Update all",
      async () => {
        update.disabled = true;
        update.textContent = "Updating…";
        await invoke("update_extensions", { packages: updates.map((e) => e.pkg) }).catch(() => {});
        showSources();
      },
      { className: "solid" },
    );
    parts.push(section("Updates ready", updates.map((e) => e.name).join(", "), update));
  }
  for (const extension of obsolete) {
    const text = "No longer maintained. Move its series before it stops working.";
    parts.push(section(extension.name, text, seriesList(extension.series)));
  }
  if (missing.length) {
    const text = "These series cannot load. Move them to another source.";
    parts.push(section("Extension missing", text, seriesList(missing)));
  }
  if (!parts.length) parts.push(el("section", {}, el("p", { textContent: "No outdated or missing extensions." })));

  if (sources.length) {
    const results = el("ul", { className: "list" });
    const test = button(
      "Test my sources",
      async () => {
        test.disabled = true;
        await testSources(sources, results);
        test.disabled = false;
      },
      { className: "solid" },
    );
    parts.push(section("Broken sources", "A site can move or change while its extension looks fine.", test, results));
  }
  parts.push(
    button("Manage extensions", () => {
      closePanels();
      showReader(`${status.readerUrl}/browse?tab=extension`);
    }),
  );
  body.replaceChildren(...parts);
}

/* Profiles */

function editProfile(profile) {
  editing = profile?.id;
  profileForm.reset();
  if (profile) {
    profileForm.elements.profileName.value = profile.name;
    profileForm.elements.phoneApp.value = profile.phoneApp;
  }
  $("profile-form-title").textContent = profile ? `Edit ${profile.name}` : "Add a profile";
  $("profile-submit").textContent = profile ? "Save" : "Add profile";
  $("profile-note").textContent = "";

  $("profile-extra").hidden = !profile;
  if (!profile) return;
  const active = profile.id === status.profile;
  $("profile-pin-form").reset();
  $("profile-current").hidden = !profile.hasPin;
  $("profile-pin-remove").hidden = !profile.hasPin;
  $("profile-hidden").checked = profile.hidden;
  $("profile-hidden").disabled = active;
  $("profile-remove").hidden = active;
  delete $("profile-remove").dataset.sure;
  $("profile-remove").textContent = "Remove profile";
  $("extra-note").textContent = "";
}

const editedProfile = () => status.profiles.find((p) => p.id === editing);

// actions on a protected profile carry what is typed under Current PIN
const typedPin = () => $("profile-pin-form").elements.current.value;

// runs a command on the edited profile and says how it went
async function changeProfile(command, args, done) {
  try {
    const result = await invoke(command, { id: editing, ...args });
    if (result === false) return;
    await showProfiles();
    if (editedProfile()) editProfile(editedProfile());
    else editProfile();
    $("extra-note").textContent = done;
  } catch (message) {
    await showProfiles();
    $("profile-hidden").checked = editedProfile()?.hidden;
    $("extra-note").textContent = message;
  }
}

async function openProfile(id, pin) {
  try {
    await invoke("switch_profile", { id, pin });
  } catch (message) {
    $("profile-note").textContent = message;
  }
}

function profileRow(profile) {
  const active = profile.id === status.profile;
  const about = [
    `${active ? "Open now, syncs" : "Syncs"} with ${profile.phoneApp}`,
    profile.hasPin && "PIN",
    profile.hidden && "hidden",
  ].filter(Boolean);
  const row = el(
    "li",
    {},
    el("div", {}, el("strong", { textContent: profile.name }), el("p", { className: "muted", textContent: about.join(", ") })),
  );
  if (!active) {
    const open = button(
      "Open",
      () => {
        if (!profile.hasPin) return openProfile(profile.id, "");
        const pin = el("input", { type: "password", autocomplete: "off", required: true, ariaLabel: `PIN for ${profile.name}`, placeholder: "PIN" });
        const form = el("form", { className: "row" }, pin, el("button", { type: "submit", className: "solid", textContent: "Open" }));
        form.addEventListener("submit", (event) => {
          event.preventDefault();
          openProfile(profile.id, pin.value);
        });
        open.replaceWith(form);
        pin.focus();
      },
      { className: "solid" },
    );
    row.append(open);
  }
  row.append(button("Edit", () => editProfile(profile)));
  return row;
}

async function showProfiles() {
  status = await invoke("status");
  $("profile-list").replaceChildren(...status.profiles.map(profileRow));
  $("move-form").hidden = status.profiles.length < 2;
}

profileForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const args = { name: profileForm.elements.profileName.value, phoneApp: profileForm.elements.phoneApp.value };
  const id = editing;
  try {
    await invoke(id ? "edit_profile" : "add_profile", id ? { id, ...args } : args);
    editProfile();
    showProfiles();
  } catch (message) {
    $("profile-note").textContent = message;
  }
});

$("profile-pin-form").addEventListener("submit", (event) => {
  event.preventDefault();
  const fresh = event.target.elements.new.value;
  changeProfile("set_profile_pin", { current: typedPin(), new: fresh }, "PIN set.");
});

$("profile-pin-remove").addEventListener("click", () =>
  changeProfile("set_profile_pin", { current: typedPin(), new: null }, "PIN removed."),
);

$("profile-hidden").addEventListener("change", (event) => {
  const hidden = event.target.checked;
  const done = hidden ? "Hidden. It leaves the list at the next lock or restart." : "Listed again.";
  changeProfile("set_profile_hidden", { hidden, pin: typedPin() }, done);
});

$("profile-import").addEventListener("click", () => {
  const now = editing === status.profile;
  changeProfile("import_backup", {}, now ? "Adding it now." : "It goes in when you open this profile.");
});

// the second click removes, the library folder stays on disk
$("profile-remove").addEventListener("click", (event) => {
  if (event.target.dataset.sure) return changeProfile("remove_profile", { pin: typedPin() }, "");
  event.target.dataset.sure = "yes";
  event.target.textContent = "Sure? Its files stay on disk";
});

$("show-hidden").addEventListener("click", async () => {
  if (status.hasAppPin) {
    $("reveal-form").hidden = false;
    $("reveal-form").elements.pin.focus();
    return;
  }
  await invoke("reveal_hidden", { pin: "" });
  showProfiles();
});

$("reveal-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const form = event.target;
  const right = await invoke("reveal_hidden", { pin: form.elements.pin.value });
  form.reset();
  form.hidden = right;
  $("reveal-note").textContent = right ? "" : "That PIN is wrong.";
  if (right) showProfiles();
});

/* Settings */

function showKey(key) {
  settingsForm.elements.panicKey.value = key;
  $("panic-key").textContent = key.replace(/Key|Digit/, "");
}

async function showSettings() {
  const preferences = await invoke("preferences");
  for (const [name, value] of Object.entries(preferences)) {
    const field = settingsForm.elements[name];
    if (field.type === "checkbox") field.checked = value;
    else field.value = value;
  }
  showKey(preferences.panicKey);
  $("settings-note").textContent = "";
  $("pin-note").textContent = "";
  pinForm.reset();
}

// Suwayomi reads its theme when a page loads
function reloadReader(path) {
  if (loadedProfile) showReader(status.readerUrl + path);
}

$("day-night").addEventListener("click", async () => {
  const preferences = await invoke("preferences");
  preferences.appearance = preferences.appearance === "ink" ? "paper" : "ink";
  const path = readerPath;
  await invoke("save_preferences", { new: preferences });
  reloadReader(path);
  if (!$("settings-panel").hidden) showSettings();
});

settingsForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const field = settingsForm.elements;
  const preferences = {
    syncDir: field.syncDir.value.trim(),
    port: Number(field.port.value),
    shareOnNetwork: field.shareOnNetwork.checked,
    panicKey: field.panicKey.value,
    notifyNewChapters: field.notifyNewChapters.checked,
    showTitles: field.showTitles.checked,
    appearance: field.appearance.value,
    autoUpdate: field.autoUpdate.checked,
    updateExtensions: field.updateExtensions.checked,
    checkAppUpdates: field.checkAppUpdates.checked,
    disguise: field.disguise.checked,
  };
  const before = status.appearance;
  try {
    const restart = await invoke("save_preferences", { new: preferences });
    $("settings-note").textContent = restart ? "Saved. Restart Kakurega to apply." : "Saved.";
    if (preferences.appearance !== before) reloadReader(readerPath);
  } catch (message) {
    $("settings-note").textContent = message;
  }
});

async function setPin(next) {
  try {
    await invoke("set_pin", { current: pinForm.elements.current.value, new: next });
    $("pin-note").textContent = next ? "PIN set." : "PIN removed.";
    pinForm.reset();
  } catch (message) {
    $("pin-note").textContent = message;
  }
}

pinForm.addEventListener("submit", (event) => {
  event.preventDefault();
  setPin(pinForm.elements.new.value);
});

$("remove-pin").addEventListener("click", () => setPin(null));

/* Strip and banner */

$("open-phone").addEventListener("click", openPhone);

$("open-sources").addEventListener("click", () => {
  if (openPanel($("sources-panel"))) showSources();
});

$("open-profiles").addEventListener("click", () => {
  if (!openPanel($("profiles-panel"))) return;
  editProfile();
  showProfiles();
  resetMove();
  $("reveal-form").hidden = true;
});

$("open-settings").addEventListener("click", () => {
  if (openPanel($("settings-panel"))) showSettings();
});

for (const close of document.querySelectorAll("[data-close]")) close.addEventListener("click", closePanels);

$("banner-action").addEventListener("click", () => {
  closePanels();
  bannerRun?.();
});

$("banner-close").addEventListener("click", () => {
  dismissed.add($("banner").dataset.key);
  $("banner").hidden = true;
});

$("resume-open").addEventListener("click", () => showReader(status.readerUrl + resumePath));

$("sync-now").addEventListener("click", () => invoke("sync_now").catch(say));

$("lock-now").addEventListener("click", () => invoke("lock_now"));

$("full-screen").addEventListener("click", async () => {
  const full = !(await appWindow.isFullscreen());
  await appWindow.setFullscreen(full);
  document.body.classList.toggle("full", full);
  $("full-word").textContent = full ? "Exit" : "Full";
  $("full-screen").blur();
});

$("address-saved").addEventListener("click", async () => {
  await invoke("remember_address", { address: shownAddress });
  showPhone();
});

$("open-syncyomi").addEventListener("click", () => {
  const onSync = reader.src.startsWith(status.syncUrl);
  showReader(onSync ? status.readerUrl : status.syncUrl);
  $("open-syncyomi").textContent = onSync ? "Open SyncYomi here" : "Back to the reader";
});

$("panic-key").addEventListener("click", () => ($("panic-key").textContent = "Press the keys…"));

$("panic-key").addEventListener("keydown", (event) => {
  if ($("panic-key").textContent !== "Press the keys…") return;
  if (["Control", "Shift", "Alt", "Meta"].includes(event.key)) return;
  event.preventDefault();
  if (event.key === "Escape") return showKey(settingsForm.elements.panicKey.value);

  const modifiers = [
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
  ].filter(Boolean);
  // a bare letter would hide the window while typing
  if (!modifiers.length && !/^F\d+$/.test(event.code)) return;
  showKey([...modifiers, event.code].join("+"));
});

$("unlock-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const form = event.target;
  const right = await invoke("unlock", { pin: form.elements.pin.value });
  $("unlock-note").textContent = right ? "" : "That PIN is wrong.";
  form.reset();
});

listen("status", (event) => render(event.payload));
invoke("status").then(render);
