"use strict";
const art = {/*ART*/};
const paths = {
  layers: "M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
  pulse: "M2 12h5l3-8 4 16 3-8h5",
  mountain: "M2 19 10 5l5 9 3-5 5 10H2Zm5-9 3 2 3-2",
  shield: "M12 2l8 3v6c0 5-3 8-8 11-5-3-8-6-8-11V5zM8.5 11.5l2.5 2.5 4.5-5",
  extensions:
    "M4 4h5a3 3 0 1 1 6 0h4v5a3 3 0 1 1 0 6v5h-5a3 3 0 1 0-6 0H4v-5a3 3 0 1 0 0-6Z",
  audio: "M3 9h4l5-5v16l-5-5H3zm13-1q4 4 0 8m3-11q7 7 0 14",
  back: "M20 12H4m7-7-7 7 7 7",
  forward: "M4 12h16m-7-7 7 7-7 7",
  reload: "M20 10a8 8 0 1 0-.6 6M20 4v6h-6",
  house: "M3 11l9-8 9 8v9h-6v-6H9v6H3Z",
  close: "m5 5 14 14M5 19 19 5",
  max: "M5 5h14v14H5z",
  min: "M5 12h14",
  plus: "M4 12h16M12 4v16",
  star: "m12 3 2.9 5.8 6.5 1-4.7 4.6 1.1 6.4-5.8-3-5.8 3 1.1-6.4-4.7-4.6 6.5-1Z",
  download: "M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4",
  down: "m7 10 5 5 5-5",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6",
  tune: "M4 7h5m5 0h6M4 17h9m5 0h2M14 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0ZM18 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0Z",
  folder: "M3 6q0-1 1-1h6l2 2h8q1 0 1 1v10q0 1-1 1H4q-1 0-1-1Z",
  pencil: "m4 16 13-13 4 4L8 20l-5 1Zm10-10 4 4",
  history: "M3 11a9 9 0 1 1 2 7M3 5v6h6m3-4v6l4 2",
  sleep: "M20 14A9 9 0 0 1 10 3 9 9 0 1 0 20 14Z",
  private:
    "M2 12h20M5 12l3-8 4 2 4-2 3 8M10 17a3 3 0 1 0-6 0 3 3 0 1 0 6 0Zm10 0a3 3 0 1 0-6 0 3 3 0 1 0 6 0Zm-10 0h4",
  print: "M6 8V3h12v5M6 17H3V8h18v9h-3m-12-3h12v7H6z",
  full: "M3 9V4h5m8 0h5v5m0 6v5h-5M8 20H3v-5",
  mute: "M3 9h4l5-5v16l-5-5H3zm13 0 6 6m-6 0 6-6",
  globe:
    "M22 12a10 10 0 1 0-20 0 10 10 0 1 0 20 0ZM2 12h20M12 2q-8 10 0 20 8-10 0-20Z",
  warn: "M12 3 2 20h20ZM12 10v4m0 3v.1",
};
function icon(id) {
  let dots = id === "more" ? [12] : [5, 12, 19];
  const svg = paths[id]
    ? '<path d="' + paths[id] + '"/>'
    : dots
        .map((x) =>
          [5, 12, 19]
            .map(
              (y) =>
                '<circle fill="currentColor" stroke="none" cx="' +
                x +
                '" cy="' +
                y +
                '" r="2"/>',
            )
            .join(""),
        )
        .join("");
  return '<svg viewBox="0 0 24 24" aria-hidden="true">' + svg + "</svg>";
}
const $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)];
const addr = $("#address"),
  query = $("#query"),
  panel = $("#panel"),
  tabs = $("#tabs");
const bridge = window.chrome.webview;
const send = (cmd, text = "", more = {}) =>
  bridge.postMessage({ cmd, text, ...more });
const esc = (s) =>
  String(s).replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
// One compact vector scene, recolored locally. No wallpaper service.
const scenes = {
  dawn: "Alpine Lake",
  dusk: "Rose Valley",
  night: "Blue Hour",
  plain: "Plain",
  custom: "My photo",
};
const skyColors = [
  "8ec6f4",
  "c4e6fb",
  "ffe4c9",
  "ffbb95",
  "fff3bc",
  "ffe7be",
  "ffcab1",
  "fffde0",
  "fff9e7",
  "ffe3bd",
  "8dc9dc",
  "3366a6",
  "8a9ade",
  "ffcfb0",
  "3874b2",
  "699bca",
  "1d5793",
  "193970",
  "6c89c3",
  "adc6e8",
  "3267a3",
  "28578d",
  "1c467b",
  "12345c",
  "0a2342",
];
function landscape(colors) {
  const svg = atob(art.dawn.split(",")[1]);
  const tint = Object.fromEntries(skyColors.map((hex, i) => [hex, colors[i]]));
  return (
    "data:image/svg+xml;base64," +
    btoa(
      svg.replace(/#([a-f0-9]{6})/gi, (value, hex) =>
        tint[hex] ? "#" + tint[hex] : value,
      ),
    )
  );
}
art.night = landscape(
  "111b48 304e93 745ea8 e99793 898dff 837af6 6470c2 e4f6ff 7b96e5 b9a7e7 436bab 152b65 6b68ae a38aca 384386 525f9b 242e71 15163c 5559a2 878bcc 2e3773 20285e 192355 101738 090f2a".split(
    " ",
  ),
);
art.dusk = landscape(
  "efaca9 ffcdb5 ffe8b8 f7a986 fff3aa ffe79c ffafa0 fffbd8 fff8db f9daa9 e3949c 775884 b97799 ffb994 955381 c4798b 703a72 452657 a75e86 d78594 844879 652e62 502654 39214a 211333".split(
    " ",
  ),
);
$("#identity img").src = art.vale;
let tick;
function updateClock() {
  clearTimeout(tick);
  if ($("#home").hidden || document.hidden || !profile?.clock) return;
  const now = new Date();
  $("#clock").textContent = now.toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  });
  $("#today").textContent = now.toLocaleDateString([], {
    weekday: "long",
    month: "long",
    day: "numeric",
  });
  tick = setTimeout(updateClock, 60020 - (Date.now() % 60000));
}
document.addEventListener("visibilitychange", updateClock);
function fav(url) {
  if (!url) return '<span class="fav">' + icon("globe") + "</span>";
  let host;
  try {
    host = new URL(url).hostname.replace(/^(www|open)\./, "");
  } catch {
    return fav("");
  }
  return (
    '<span class="fav">' +
    (Object.hasOwn(art, host)
      ? '<img alt="" src="' + art[host] + '">'
      : icon("globe")) +
    "</span>"
  );
}
$$("[data-icon]").forEach((el) => (el.innerHTML = icon(el.dataset.icon)));
$$("button[title]").forEach((el) => el.setAttribute("aria-label", el.title));
$("#bar [data-do=bookmarks]").innerHTML = icon("folder") + "All bookmarks";
let state,
  tab,
  profile,
  popup = "",
  timer,
  dragId,
  layout = "",
  pendingFocus = false;
function toast(text) {
  $("#toast").textContent = text;
  $("#toast").hidden = false;
  clearTimeout(timer);
  timer = setTimeout(() => ($("#toast").hidden = true), 2400);
}
// Only this shell's header and popup rectangles are above a native website.
function resize() {
  const rect = panel.getBoundingClientRect(),
    d = window.devicePixelRatio;
  const data = {
    height: Math.round($("header").offsetHeight * d),
    box: [rect.left, rect.top, rect.right, rect.bottom].map((n) =>
      Math.round(n * d),
    ),
  };
  const key = JSON.stringify(data);
  if (key !== layout) {
    layout = key;
    send("layout", "", data);
  }
}
new ResizeObserver(resize).observe(panel);
window.addEventListener("resize", () => {
  if (popup === "commands") centerQuickFind();
  else if (popup) {
    panel.style.left =
      Math.max(
        6,
        Math.min(panel.offsetLeft, innerWidth - panel.offsetWidth - 6),
      ) + "px";
    panel.style.top =
      Math.min(panel.offsetTop, innerHeight - panel.offsetHeight - 8) + "px";
  }
  resize();
});
function dismiss() {
  popup = "";
  panel.hidden = true;
  panel.replaceChildren();
  $(".open")?.classList.remove("open");
  resize();
}
function show(name, html, anchor, wide = false) {
  dismiss();
  popup = name;
  panel.dataset.view = name;
  panel.classList.toggle("wide", wide);
  panel.innerHTML = html;
  panel.hidden = false;
  anchor?.classList.add("open");
  const r = anchor?.getBoundingClientRect() || {
    right: innerWidth - 6,
    bottom: 85,
  };
  const x =
    name === "tabs"
      ? 8
      : name === "suggest"
        ? $("#omni").getBoundingClientRect().left
        : Math.max(6, r.right - panel.offsetWidth);
  panel.style.left = Math.min(innerWidth - panel.offsetWidth - 6, x) + "px";
  panel.style.top =
    Math.min(innerHeight - panel.offsetHeight - 8, r.bottom + 5) + "px";
  panel.scrollTop = 0;
  resize();
}
function same(a, b) {
  return JSON.stringify(a) === JSON.stringify(b);
}
// Keep every tab in DOM order for drag indices. Selecting a hidden tab
// by shortcut or via tab search expands its group.
const folded = new Set();
function renderGroups() {
  const seen = new Set();
  for (const el of $$(".tab")) {
    const color = el.dataset.color;
    if (!color) continue;
    el.hidden = folded.has(color) && !el.classList.contains("active");
    if (seen.has(color)) continue;
    seen.add(color);
    const chip = document.createElement("button");
    chip.dataset.fold = color;
    chip.dataset.color = color;
    chip.className = "group-chip";
    chip.title =
      (folded.has(color) ? "Expand " : "Collapse ") + color + " group";
    chip.setAttribute("aria-label", chip.title);
    chip.setAttribute("aria-expanded", String(!folded.has(color)));
    chip.textContent = String(
      state.tabs.filter((t) => t.group === color).length,
    );
    el.before(chip);
  }
  for (const key of folded) if (!seen.has(key)) folded.delete(key);
}
function render(data) {
  const prev = state,
    old = profile;
  state = data;
  profile = data.profile;
  tab = data.tabs.find((t) => t.id === data.active);
  const switched = prev?.active !== data.active;
  const home = !tab.url;
  const homeChanged = $("#home").hidden === home;
  const activeBlock =
    profile.adblock &&
    (!tab.url ||
      !profile.allow_ads.includes(
        new URL(tab.url).hostname.replace(/\.$/, ""),
      ));
  $("nav [data-do=shield]").classList.toggle("filtering", activeBlock);
  $("nav [data-do=shield]").title =
    "Ad blocking · " + (activeBlock ? "On" : "Off");
  if (popup === "shield" && !same(old, profile)) {
    protection();
    send("blockCount");
  }
  if (switched) {
    dismiss();
    query.value = "";
    preparedAt = -Infinity;
  }
  if (switched || !same(prev?.tabs, data.tabs)) {
    tabs.innerHTML = data.tabs
      .map(
        (t) =>
          '<div class="tab ' +
          (t === tab ? "active " : "") +
          (t.pinned ? "pinned " : "") +
          '" data-color="' +
          esc(t.group) +
          '" role="tab" tabindex="0" aria-selected="' +
          (t === tab) +
          '" draggable="true" data-id="' +
          t.id +
          '" title="' +
          esc(t.title) +
          '">' +
          (t.asleep || t.suspended
            ? icon("sleep")
            : t.loading
              ? '<span class="fav spinner"></span>'
              : t.muted
                ? icon("mute")
                : t.audio
                  ? icon("audio")
                  : t.favicon
                    ? '<span class="fav"><img alt="" src="data:image/png;base64,' +
                      esc(t.favicon) +
                      '"></span>'
                    : t.url
                      ? fav(t.url)
                      : '<span class="fav"><img alt="" src="' +
                        art.vale +
                        '"></span>') +
          '<span class="label" dir="auto">' +
          esc(t.title) +
          '</span><button data-do="close" aria-label="Close tab" title="Close tab">' +
          icon("close") +
          "</button></div>",
      )
      .join("");
    if (switched) folded.delete(tab.group);
    renderGroups();
    if (switched)
      $(".tab.active").scrollIntoView({ block: "nearest", inline: "nearest" });
  }
  appearance();
  if (
    ["spaces", "saveSpace", "deleteSpace"].includes(popup) &&
    !same(old?.spaces, profile.spaces)
  )
    spaces();
  activity();
  $(".avatar").innerHTML = data.private
    ? icon("private")
    : data.persona === "Work"
      ? "W"
      : data.persona === "Personal"
        ? "P"
        : "V";
  $("#home").hidden = !home;
  if (switched || !old || old.clock !== profile.clock || homeChanged) {
    $("#clock").hidden = $("#today").hidden = !profile.clock;
    updateClock();
  }
  document.body.classList.toggle("dense", profile.dense);
  document.body.classList.toggle("loading", Boolean(tab.loading && !home));
  $("#recovery").hidden = !tab.crashed;
  if (switched || document.activeElement !== addr) {
    addr.value = tab.url;
  }
  for (let key of ["back", "forward"])
    $('[data-do="' + key + '"]').disabled = !tab[key];
  $("#reload").dataset.do = tab.loading ? "stop" : "reload";
  $("#reload").innerHTML = icon(tab.loading ? "close" : "reload");
  $("#reload").title = tab.loading ? "Stop loading" : "Reload (Ctrl+R)";
  $("#reload").setAttribute("aria-label", $("#reload").title);
  $("#site").innerHTML = home
    ? fav(profile.engine === "Google" ? "https://google.com/" : "")
    : icon(tab.url.startsWith("https:") ? "tune" : "warn");
  $("#site").classList.toggle("warn", tab.url.startsWith("http:"));
  const star = $("[data-do=bookmark]");
  star.classList.toggle(
    "saved",
    profile.bookmarks.some((b) => b.url === tab.url),
  );
  star.disabled = home;
  $("#bar").hidden = !profile.bar;
  if (
    !same(old?.bookmarks, profile.bookmarks) ||
    !same(old?.folders, profile.folders)
  ) {
    marks();
  }
  if (old?.wallpaper !== profile.wallpaper) {
    $("#scene").textContent = scenes[profile.wallpaper] || "Landscape";
    $("#home").dataset.scene = profile.wallpaper;
    $("#home").style.backgroundImage =
      profile.wallpaper === "plain"
        ? "none"
        : "url(" + art[profile.wallpaper] + ")";
    $("#home").classList.toggle("plain", profile.wallpaper === "plain");
  }
  if (old?.engine !== profile.engine) {
    addr.placeholder = query.placeholder =
      "Search " + profile.engine + " or type a URL";
    $("#engine").innerHTML =
      profile.engine === "Google" ? fav("https://google.com") : icon("search");
  }
  if (
    !same(old?.shortcuts, profile.shortcuts) ||
    old?.frequent !== profile.frequent ||
    (profile.frequent &&
      home &&
      (homeChanged || !same(old?.history, profile.history)))
  ) {
    const shortcuts = profile.frequent
      ? [...profile.history]
          .sort((a, b) => profile.visits[b.url] - profile.visits[a.url])
          .slice(0, 8)
      : profile.shortcuts;
    $("#shortcuts").innerHTML =
      shortcuts
        .map(
          (s) =>
            '<div class="tile"><button data-url="' +
            esc(s.url) +
            '" title="' +
            esc(s.url) +
            '">' +
            fav(s.url) +
            '<span class="caption">' +
            esc(s.title) +
            "</span></button>" +
            (profile.frequent
              ? ""
              : '<button class="unpin" title="Edit shortcut" data-edit="' +
                esc(s.url) +
                '">' +
                icon("more") +
                "</button>") +
            "</div>",
        )
        .join("") +
      (!profile.frequent && profile.shortcuts.length < 10
        ? '<div class="tile"><button data-do="add" aria-label="Add shortcut"><span class="fav">' +
          icon("plus") +
          '</span><span class="caption">Add shortcut</span></button></div>'
        : "");
  }
  if (popup === "menu") $("#percent").textContent = tab.zoom + "%";
  if (
    ["history", "bookmarks"].includes(popup) &&
    !same(old?.[popup], profile[popup])
  )
    list(popup);
  if (pendingFocus) {
    pendingFocus = false;
    focusBar();
  }
  resize();
}
function row(cmd, title, key = "", symbol = cmd) {
  return (
    '<button class="row" data-do="' +
    cmd +
    '">' +
    icon(symbol) +
    '<span class="label">' +
    esc(title) +
    "</span><span>" +
    esc(key) +
    "</span></button>"
  );
}
function list(name) {
  const isTabs = name === "tabs",
    isHistory = name === "history";
  const all = isTabs ? state.tabs : profile[name];
  const filter = panel.querySelector("input")?.value || "";
  const label = isTabs ? "Search tabs" : isHistory ? "History" : "Bookmarks";
  show(
    name,
    "<h2>" +
      label +
      '</h2><input aria-label="Filter" placeholder="Search ' +
      name +
      '">' +
      (name === "bookmarks"
        ? '<div class="tools"><button data-pick="import">Import HTML…</button><button data-do="export">Export HTML</button></div>'
        : "") +
      '<div id="items"></div>' +
      (isHistory && all.length
        ? "<hr>" + row("clear", "Clear browsing history", "", "close")
        : ""),
    $('[data-do="' + (isTabs ? "tabs" : "menu") + '"]'),
    true,
  );
  const input = panel.querySelector("input");
  input.value = filter;
  function update() {
    const matches = all.filter((b) =>
      (b.title + " " + b.url).toLowerCase().includes(input.value.toLowerCase()),
    );
    $("#items").innerHTML =
      matches
        .map(
          (b) =>
            '<div class="item"><button ' +
            (isTabs
              ? 'data-switch="' + b.id + '"'
              : 'data-url="' + esc(b.url) + '"') +
            ">" +
            fav(b.url) +
            '<span class="details"><b dir="auto">' +
            esc(b.title) +
            "</b><small>" +
            esc(b.url) +
            "</small></span></button>" +
            (name === "bookmarks"
              ? '<button title="Folder" data-organize="' +
                esc(b.url) +
                '">' +
                icon("folder") +
                "</button>"
              : "") +
            (isTabs
              ? ""
              : '<button title="Remove" data-' +
                (isHistory ? "forget" : "delete") +
                '="' +
                esc(b.url) +
                '">' +
                icon("close") +
                "</button>") +
            "</div>",
        )
        .join("") ||
      "<p>" +
        (input.value
          ? "No results"
          : isHistory
            ? "No pages visited yet."
            : "No saved bookmarks.") +
        "</p>";
    panel.style.top =
      Math.min(innerHeight - panel.offsetHeight - 8, isTabs ? 41 : 90) + "px";
    resize();
  }
  input.oninput = update;
  update();
  input.focus();
}
const colors = ["blue", "purple", "green", "orange"];
const systemDark = matchMedia("(prefers-color-scheme:dark)");
systemDark.onchange = () => {
  if (state) render(state);
};
function appearance() {
  document.body.classList.toggle(
    "dark",
    state.private || (profile.system ? systemDark.matches : profile.dark),
  );
  document.body.dataset.accent = profile.accent;
  document.body.classList.toggle("page", !!tab.url);
  $("#home").classList.toggle("compact", profile.compact);
  $("nav [data-do=new]").hidden = !profile.home_button;
}
function settings() {
  const check = (key, label) =>
    "<label>" +
    label +
    '<input type="checkbox" data-setting="' +
    key +
    '" ' +
    (profile[key] ? "checked" : "") +
    "></label>";
  const select = (key, label, values) =>
    "<label>" +
    label +
    '<select data-choice="' +
    key +
    '">' +
    values
      .map((v) => {
        const [value, text] = Array.isArray(v) ? v : [v, v];
        return (
          '<option value="' +
          value +
          '" ' +
          (String(profile[key]) === value ? "selected" : "") +
          ">" +
          text +
          "</option>"
        );
      })
      .join("") +
    "</select></label>";
  const block = (name, html) =>
    '<section class="setting"><h3>' + name + "</h3>" + html + "</section>";
  const palette = ["dawn", "dusk", "night", "plain"];
  if (art.custom) palette.push("custom");
  const themes =
    '<div class="themes">' +
    palette
      .map(
        (k, i) =>
          '<button data-theme="' +
          k +
          '" class="' +
          (profile.wallpaper === k ? "selected" : "") +
          '" style="background-image:' +
          (art[k]
            ? "url(" + art[k] + ")"
            : "linear-gradient(#cedbf6,#7587a8)") +
          '">' +
          ["Lake", "Rose", "Night", "Plain", "Photo"][i] +
          "</button>",
      )
      .join("") +
    "</div>";
  show(
    "settings",
    '<h2>Customize Vale</h2><input id="filter" placeholder="Search settings" aria-label="Search settings">' +
      block(
        "Appearance",
        themes +
          (!state.private
            ? '<button class="row" data-pick="photo">' +
              icon("pencil") +
              "Upload wallpaper…</button>"
            : "") +
          select(
            "accent",
            "Accent color",
            colors.map((c) => [c, c[0].toUpperCase() + c.slice(1)]),
          ) +
          check("system", "Use system theme") +
          check("dark", "Dark mode") +
          check("bar", "Show bookmarks bar") +
          check("home_button", "Show home button") +
          check("dense", "Compact toolbar") +
          check("clock", "Clock and date") +
          check("compact", "Minimal new tab") +
          check("frequent", "Use frequently visited pages"),
      ) +
      block(
        "Search and startup",
        select("engine", "Search engine", ["Google", "DuckDuckGo", "Bing"]) +
          check("suggestions", "Local address suggestions") +
          (state.private
            ? "<p>Preferences in this window are temporary.</p>"
            : check("restore", "Continue where you left off")) +
          row("systemSettings", "Default apps in Windows", "", "tune"),
      ) +
      block(
        "Performance",
        select("timeout", "Sleep idle tabs", [
          ["0", "Never"],
          ...["5", "15", "30", "60"].map((t) => [t, t + " minutes"]),
        ]) +
          select("limit", "Sleep tabs above", [
            ["0", "No threshold"],
            ...["512", "1024", "2048", "4096"].map((t) => [t, t + " MB"]),
          ]) +
          check("battery", "Sleep idle tabs after 5 min on battery") +
          row("stats", "Memory usage", "", "sleep"),
      ) +
      block(
        "Privacy and security",
        (state.private
          ? ""
          : select("tracking", "Tracking prevention", [
              ["basic", "Basic"],
              ["balanced", "Balanced"],
              ["strict", "Strict"],
            ])) +
          row("shield", "Ad blocking") +
          row("extensions", "Extensions") +
          row("clearPanel", "Clear browsing data…", "", "history") +
          row("cookieList", "Manage cookies by site…", "", "tune") +
          row("access", "Site permissions…", "", "tune"),
      ) +
      block(
        "Help and system",
        row("keys", "Keyboard shortcuts", "", "tabs") +
          row("resetPanel", "Reset settings…", "", "reload") +
          "<p>Vale 0.4.0 · Microsoft Edge WebView2<br>English · System text and motion preferences</p>",
      ),
    $("[data-do=menu]"),
    true,
  );
  $("#filter").oninput = (e) =>
    $$(".setting").forEach(
      (n) =>
        (n.hidden = !n.textContent
          .toLowerCase()
          .includes(e.target.value.toLowerCase())),
    );
}
// Keep a short in-memory history. A minimized window skips the native query.
let lastMemory, sampleTimer;
const samples = [];
function sample() {
  clearTimeout(sampleTimer);
  if (document.hidden || !state) return;
  send("memory");
  sampleTimer = setTimeout(sample, 8000);
}
document.addEventListener("visibilitychange", sample);
function amount(n) {
  return n >= 1e9 ? (n / 1e9).toFixed(2) + " GB" : Math.round(n / 1e6) + " MB";
}
function updateMemory(data) {
  lastMemory = data;
  const available = data.memory > 0;
  if (!available) samples.length = 0;
  const label = available ? amount(data.memory) : "—";
  $("#ram strong").textContent = label;
  $("#ram").title = available
    ? "RAM · " +
      label +
      " across " +
      data.processes +
      " processes" +
      (data.processes < data.expected ? " (partial estimate)" : "")
    : "RAM estimate unavailable";
  $("#ram").setAttribute("aria-label", $("#ram").title + ". Open performance");
  if (available) {
    samples.push({ bytes: data.memory, time: performance.now() });
    if (samples.length > 45) samples.shift();
  }
  paintMemory();
}
function paintMemory() {
  const region = $("#memory");
  if (!region) return;
  if (!lastMemory?.memory) {
    region.textContent = lastMemory
      ? "Memory estimate unavailable"
      : "Reading process totals…";
    return;
  }
  const { memory, host, processes, expected } = lastMemory;
  const peak = Math.max(...samples.map((s) => s.bytes));
  const duration = samples.at(-1).time - samples[0].time;
  const points = samples.map(({ bytes, time }) => [
    6 + 328 * (duration ? (time - samples[0].time) / duration : 1),
    62 - (53 * bytes) / peak,
  ]);
  const line = points.map((p) => p.join(",")).join(" ");
  region.innerHTML = `<div class="meta"><span>RAM in use</span><span>${processes < expected ? "Partial · " : ""}${processes} processes</span></div>
 <strong>${amount(memory)}</strong>
 <svg class="trend" viewBox="0 0 340 68" aria-hidden="true"><defs><linearGradient id="fillRam" x2="0" y2="1"><stop stop-color="currentColor" stop-opacity=".24"/><stop offset="1" stop-color="currentColor" stop-opacity="0"/></linearGradient></defs>
 <path d="M6 10H334 M6 36H334 M6 62H334" opacity=".2" stroke-dasharray="2 5"/>
 ${duration ? `<polygon points="6,64 ${line} 334,64" stroke="none" fill="url(#fillRam)"/><polyline points="${line}"/>` : ""}
 <circle cx="334" cy="${points.at(-1)[1]}" r="3" fill="currentColor"/></svg>
 <div class="meta"><span>${duration >= 1000 ? "Last " + Math.round(duration / 1000) + " s" : "Collecting samples"}</span><span>Peak ${amount(peak)}</span></div>
 <div class="split"><span>Vale <b>${amount(host)}</b></span><span>WebView2 <b>${amount(memory - host)}</b></span></div>`;
}
function stats() {
  show(
    "stats",
    `<div class="panelHead"><h2>Performance</h2><button data-do="statsRefresh" title="Refresh memory">${icon("reload")}</button></div>
 <div id="memory"></div><div class="panelHead"><h3 id="tabCount"></h3><button data-do="sleep">${icon("sleep")} Sleep eligible tabs</button></div><div id="activity"></div>
 <p>Estimated working sets for Vale and its WebView2 environment. Shared pages may count twice. Pinned, busy and playing tabs stay awake.</p>`,
    $("#ram"),
    true,
  );
  activity();
  paintMemory();
  sample();
}
function resultRow(action, symbol, title, hint, detail = "") {
  return `<button class="row result" ${action} title="${esc(detail || title)}">${symbol}<span class="label">${esc(title)}${detail ? `<small>${esc(detail)}</small>` : ""}</span><span>${esc(hint)}</span></button>`;
}
function activity() {
  if (!$("#activity")) return;
  $("#tabCount").textContent =
    state.tabs.length === 1 ? "1 tab" : state.tabs.length + " tabs";
  $("#activity").innerHTML = state.tabs
    .map((t) =>
      resultRow(
        `data-switch="${t.id}"`,
        fav(t.url),
        t.title,
        t === tab
          ? "Active"
          : t.crashed
            ? "Crashed"
            : t.asleep
              ? "Unloaded"
              : t.suspended
                ? "Sleeping"
                : t.audio
                  ? "Playing"
                  : "Background",
      ),
    )
    .join("");
}
const menuAnchor = () => $("nav [data-do=menu]");
function spaces() {
  const pages = new Set(state.tabs.map((t) => t.url).filter(Boolean)).size;
  const entries = Object.entries(profile.spaces);
  const why = state.private
    ? "Saving spaces is off in private windows."
    : entries.length >= 16
      ? "Remove a space to save another."
      : !pages
        ? "Open a website to save a space."
        : pages > 40
          ? "Close some tabs to save up to 40 pages."
          : "";
  const saved = entries
    .map(
      ([name, links]) => `<div class="spaceCard">
 <button data-space="${esc(name)}" title="Open space"><span class="stack">${links
   .slice(0, 3)
   .map((l) => fav(l.url))
   .join(
     "",
   )}</span><span class="label">${esc(name)}<small>${links.length} ${links.length === 1 ? "page" : "pages"}</small></span>${icon("forward")}</button>
 <button data-inspect="${esc(name)}" title="View saved pages">${icon("more")}</button></div>`,
    )
    .join("");
  show(
    "spaces",
    `<div class="panelHead"><h2>Spaces</h2>${why ? "" : `<button data-do="saveSpace" class="primary">${icon("plus")} Save ${pages === 1 ? "page" : pages + " pages"}</button>`}</div>
 ${saved || `<div class="emptySpace">${icon("layers")}<b>Pick up where you left off</b><p>Keep a set of pages together. Open a space to bring them back, loading background tabs only as you visit them.</p></div>`}
 ${why ? `<p>${why}</p>` : ""}
 <div class="panelHead"><h3>Recently closed</h3><kbd>Ctrl Shift T</kbd></div>
 ${state.closed.map((l, i) => resultRow(`data-recent="${i}"`, fav(l.url), l.title, "Reopen")).join("") || "<p>Tabs you close in this window appear here.</p>"}`,
    menuAnchor(),
    true,
  );
}
function saveSpace() {
  show(
    "saveSpace",
    `<h2>Save open pages</h2><form id="saveSpace"><input aria-label="Space name" maxlength="48" placeholder="Name your space" required autocomplete="off"><p>One copy of each web address is saved in this profile.</p><div class="tools"><button type="button" data-do="spaces">Cancel</button><button class="primary">Save space</button></div></form>`,
    menuAnchor(),
    true,
  );
  const input = $("#saveSpace input");
  input.focus();
  input.oninput = () =>
    input.setCustomValidity(
      !input.value.trim()
        ? "Choose a name"
        : Object.hasOwn(profile.spaces, input.value.trim())
          ? "That name is already in use"
          : "",
    );
  $("#saveSpace").onsubmit = (e) => {
    e.preventDefault();
    send("saveSpace", input.value.trim());
  };
}
function inspectSpace(name) {
  const links = profile.spaces[name];
  if (!links) return spaces();
  show(
    "inspect",
    `<h2>${esc(name)}</h2>
 ${links.map((l) => resultRow(`data-url="${esc(l.url)}"`, fav(l.url), l.title, "", l.url)).join("")}
 <div class="tools"><button data-do="spaces">Back</button><button data-erase="${esc(name)}">Delete…</button><button class="primary" data-space="${esc(name)}">Open space</button></div>`,
    menuAnchor(),
    true,
  );
}
function centerQuickFind() {
  panel.style.left = Math.round((innerWidth - panel.offsetWidth) / 2) + "px";
  panel.style.top = Math.min(140, innerHeight * 0.18) + "px";
}
function commands() {
  show(
    "commands",
    `<div class="prompt">${icon("search")}<input id="quick" aria-label="Quick find" aria-controls="matches" placeholder="Find a tab, space, page or action" autocomplete="off" spellcheck="false"><kbd>Esc</kbd></div><div id="matches"></div><div class="keys"><kbd>↑</kbd><kbd>↓</kbd> Navigate <kbd>Enter</kbd> Open</div>`,
    null,
    true,
  );
  centerQuickFind();
  const input = $("#quick"),
    list = $("#matches");
  let index = 0;
  const actions = [
    ["spaces", "Spaces & recently closed", "layers"],
    ["stats", "Performance & RAM", "pulse"],
    ["new", "New tab", "plus", "Ctrl+T"],
    ["private", "New private window", "private", "Ctrl+Shift+N"],
    ["customize", "Settings", "tune"],
    ["history", "History", "history", "Ctrl+H"],
    ["bookmarks", "Bookmarks", "star"],
    ["downloads", "Downloads", "download"],
    ["sleep", "Sleep eligible tabs", "sleep"],
    ["keys", "Keyboard shortcuts", "tune"],
    ["reopen", "Reopen closed tab", "reload", "Ctrl+Shift+T"],
  ];
  function select(i) {
    const choices = [...list.children];
    if (!choices.length) return;
    index = (i + choices.length) % choices.length;
    choices.forEach((el, j) => el.classList.toggle("chosen", j === index));
    choices[index].scrollIntoView({ block: "nearest" });
    input.setAttribute("aria-activedescendant", choices[index].id);
  }
  function find() {
    const term = input.value.trim().toLowerCase(),
      matches = [],
      seen = new Set();
    const match = (s) => s.toLowerCase().includes(term);
    for (const t of state.tabs)
      if (t !== tab && (t.url || term) && match(t.title + " " + t.url)) {
        matches.push(
          resultRow(
            `data-switch="${t.id}"`,
            fav(t.url),
            t.title,
            "Switch tab",
            t.title === t.url ? "" : t.url,
          ),
        );
        seen.add(t.url);
      }
    for (const [name, links] of Object.entries(profile.spaces))
      if (match(name))
        matches.push(
          resultRow(
            `data-space="${esc(name)}"`,
            icon("layers"),
            name,
            "Space · " + links.length,
          ),
        );
    for (const [cmd, label, symbol, key] of actions)
      if (match(label))
        matches.push(
          resultRow(`data-do="${cmd}"`, icon(symbol), label, key || "Action"),
        );
    if (term)
      for (const [category, links] of [
        ["Bookmark", profile.bookmarks],
        ["History", profile.history],
      ])
        for (const l of links) {
          if (matches.length >= 60) break;
          if (seen.has(l.url) || !match(l.title + " " + l.url)) continue;
          seen.add(l.url);
          matches.push(
            resultRow(
              `data-url="${esc(l.url)}"`,
              fav(l.url),
              l.title,
              category,
              l.url,
            ),
          );
        }
    if (term)
      matches.push(
        resultRow(
          'data-web="1"',
          icon("globe"),
          input.value.trim(),
          "Go or search",
        ),
      );
    list.innerHTML = matches.join("");
    [...list.children].forEach((el, i) => (el.id = "match-" + i));
    select(0);
    resize();
  }
  input.oninput = find;
  input.onkeydown = (e) => {
    if (e.isComposing) {
      e.stopPropagation();
      return;
    }
    if (["ArrowUp", "ArrowDown", "Enter"].includes(e.key)) {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Enter") list.children[index]?.click();
      else select(index + (e.key === "ArrowDown" ? 1 : -1));
    }
  };
  find();
  input.focus();
}
function editShortcut(previous) {
  const s = profile.shortcuts.find((l) => l.url === previous);
  show(
    "edit",
    '<h2>Edit shortcut</h2><form><input aria-label="Name" maxlength="36" value="' +
      esc(s.title) +
      '" required><input aria-label="URL" value="' +
      esc(s.url) +
      '" required><button class="primary" type="submit">Save</button> <button type="button" data-remove="' +
      esc(s.url) +
      '">Remove</button></form>',
    $("#customize"),
  );
  panel.querySelector("form").onsubmit = (e) => {
    e.preventDefault();
    const [name, url] = e.target.elements;
    try {
      let u = new URL(
        url.value.includes("://") ? url.value : "https://" + url.value,
      );
      if (
        !name.value.trim() ||
        !["https:", "http:"].includes(u.protocol) ||
        u.username ||
        u.password
      )
        throw Error();
      send("shortcut", u.href, { old: s.url, name: name.value });
      dismiss();
    } catch {
      toast("Use an HTTP or HTTPS address and a name.");
    }
  };
}
function pick(kind) {
  const input = document.createElement("input");
  input.type = "file";
  input.accept =
    kind === "photo" ? "image/png,image/jpeg,image/webp" : ".html,.htm";
  input.onchange = async () => {
    const f = input.files[0];
    if (!f) return;
    try {
      if (f.size > 12 * 1024 * 1024) throw Error();
      if (kind === "photo") {
        const image = await createImageBitmap(f);
        const canvas = document.createElement("canvas"),
          scale = Math.min(1, 1920 / image.width, 1200 / image.height);
        canvas.width = image.width * scale;
        canvas.height = image.height * scale;
        canvas
          .getContext("2d")
          .drawImage(image, 0, 0, canvas.width, canvas.height);
        image.close();
        const data = canvas.toDataURL("image/webp", 0.82);
        if (data.length > 1800000) throw Error();
        send("wallpaper", data);
        dismiss();
      } else {
        // Inert template content never joins the live DOM. Only plain strings
        // cross the bridge, where Rust validates and deduplicates web URLs.
        const template = document.createElement("template");
        template.innerHTML = await f.text();
        const items = [...template.content.querySelectorAll("a[href]")]
          .slice(0, 5000)
          .map((a) => ({
            url: a.getAttribute("href"),
            title: a.textContent.trim().slice(0, 200),
          }));
        send("import", "", { items });
      }
    } catch {
      toast("Unable to load file. Try a smaller supported file.");
    }
  };
  input.click();
}
function marks() {
  const folders = new Set();
  $("#bookmarks").innerHTML = profile.bookmarks
    .map((b, i) => {
      const folder = profile.folders[b.url];
      if (folder) {
        if (folders.has(folder)) return "";
        folders.add(folder);
        return (
          '<button data-folder="' +
          esc(folder) +
          '">' +
          icon("folder") +
          esc(folder) +
          "</button>"
        );
      }
      return (
        '<button draggable="true" data-position="' +
        i +
        '" title="' +
        esc(b.url) +
        '" data-url="' +
        esc(b.url) +
        '">' +
        fav(b.url) +
        '<span class="label">' +
        esc(b.title) +
        "</span></button>"
      );
    })
    .join("");
}
function folderMenu(url) {
  show(
    "folder",
    '<h2>Bookmark folder</h2><form><input placeholder="Folder name" aria-label="Folder name" maxlength="48" value="' +
      esc(profile.folders[url] || "") +
      '"><p>Leave empty to show on the bookmarks bar.</p><button class="primary" type="submit">Save</button> <button type="button" data-delete="' +
      esc(url) +
      '">Remove bookmark</button></form>',
    $("[data-do=bookmarks]"),
  );
  panel.querySelector("form").onsubmit = (e) => {
    e.preventDefault();
    send("folder", url, { name: e.target.elements[0].value });
    dismiss();
  };
}
let markIndex;
$("#bookmarks").ondragstart = (e) => {
  markIndex = +e.target.dataset.position;
  e.dataTransfer.setData("text/plain", "bookmark");
};
$("#bookmarks").ondragover = (e) => e.preventDefault();
$("#bookmarks").ondrop = (e) => {
  e.preventDefault();
  const el = e.target.closest("[data-position]");
  if (el && Number.isInteger(markIndex))
    send("sortmark", "", { from: markIndex, to: +el.dataset.position });
};
$("#bookmarks").ondragend = () => (markIndex = null);
$("#bookmarks").oncontextmenu = (e) => {
  const b = e.target.closest("[data-url]");
  if (b) {
    e.preventDefault();
    folderMenu(b.dataset.url);
  }
};
function focusBar() {
  dismiss();
  addr.focus();
  addr.select();
}
// The shell never opens an extension folder itself. The host owns selection,
// manifest inspection and the one-shot authorization for the reviewed folder.
const extButton = () => $("nav [data-do=extensions]");
function extensionsPanel(rows) {
  let body = "";
  if (state.private) body = "<p>Extensions are off in private windows.</p>";
  else {
    body =
      '<p>Install unpacked Manifest V3 extensions from folders you trust. Keep each folder in place.</p><button class="primary" data-do="pickExtension">' +
      icon("plus") +
      "Load unpacked</button><hr>";
    if (!rows) body += "<p>Reading installed extensions…</p>";
    else if (!rows.length) body += "<p>No extensions in this profile.</p>";
    else
      body += rows
        .map(
          (item) =>
            '<div class="extension"><div>' +
            icon("extensions") +
            "<strong>" +
            esc(item.name) +
            "</strong></div><p>" +
            esc(item.id) +
            '</p><div><label><input type="checkbox" data-extension="' +
            esc(item.id) +
            '" ' +
            (item.enabled ? "checked" : "") +
            '>Enabled</label><button data-uninstall="' +
            esc(item.id) +
            '">Remove</button></div></div>',
        )
        .join("");
  }
  show("extensions", "<h2>Extensions</h2>" + body, extButton(), true);
}
function extensionPrompt(review) {
  show(
    "review",
    "<h2>Add " +
      esc(review.name) +
      "?</h2><p>Version " +
      esc(review.version) +
      " · " +
      esc(review.path) +
      '</p><hr><p><b>Requested and optional access</b></p><ul class="access">' +
      (review.access.map((s) => "<li>" + esc(s) + "</li>").join("") ||
        "<li>No declared permissions</li>") +
      '</ul><p>Only continue if you trust this folder. Its code may change after installation. Some Chrome APIs and toolbar popups are unavailable.</p><button class="primary" data-do="installExtension">Add extension</button><button data-do="cancelExtension">Cancel</button>',
    extButton(),
    true,
  );
}
function protection(count) {
  const site = tab.url ? new URL(tab.url).hostname.replace(/\.$/, "") : "";
  const allowed = profile.allow_ads.includes(site);
  const yes = (v) => (v ? " checked" : "");
  const summary =
    count === undefined
      ? ""
      : "<p><b>" +
        Number(count) +
        "</b> requests blocked in this tab since it opened.</p>";
  const allow = site
    ? "<label>Allow ads on " +
      esc(site) +
      '<input data-setting="allowAds" type="checkbox"' +
      yes(allowed) +
      "></label>"
    : "";
  const exceptions = profile.allow_ads
    .map(
      (host) =>
        '<div class="row status"><span class="label">' +
        esc(host) +
        '</span><button data-unallow="' +
        esc(host) +
        '">Remove</button></div>',
    )
    .join("");
  show(
    "shield",
    "<h2>Ad blocking</h2>" +
      summary +
      '<label>Block known ad networks<input type="checkbox" data-setting="adblock"' +
      yes(profile.adblock) +
      "></label>" +
      allow +
      "<p>Uses a local list. Reload open pages after changing these settings. Ads served by the site itself may still appear.</p>" +
      (tab.url ? row("reload", "Reload this page") : "") +
      (exceptions ? "<hr><p><b>Allowed sites</b></p>" + exceptions : "") +
      '<hr><p><b>Additional blocked domains</b></p><form id="rule"><input placeholder="ads.example.org" aria-label="Domain" maxlength="253" required><button class="primary" type="submit">Add</button></form>' +
      profile.rules
        .map(
          (host) =>
            '<div class="row status"><span class="label">' +
            esc(host) +
            '</span><button data-deleterule="' +
            esc(host) +
            '">Remove</button></div>',
        )
        .join(""),
    $("nav [data-do=shield]"),
    true,
  );
  $("#rule").onsubmit = (e) => {
    e.preventDefault();
    send("ruleAdd", e.target.elements[0].value);
  };
}
function cookiesPanel(domains, error) {
  const entries = Object.entries(domains || {});
  show(
    "cookieList",
    "<h2>Cookies by site</h2>" +
      (error
        ? "<p>" + esc(error) + "</p>"
        : !domains
          ? "<p>Reading cookies…</p>"
          : entries.length
            ? '<p>Removing cookies can sign you out of a site.</p><input id="cookieSearch" placeholder="Search sites" aria-label="Search sites"><div id="domainRows"></div>'
            : "<p>No cookies in this profile.</p>"),
    $("[data-do=menu]"),
    true,
  );
  const input = $("#cookieSearch");
  if (!input) return;
  input.oninput = () => {
    const results = entries.filter(([host]) =>
      host.toLowerCase().includes(input.value.trim().toLowerCase()),
    );
    $("#domainRows").innerHTML =
      results
        .slice(0, 100)
        .map(
          ([host, n]) =>
            '<div class="item"><div class="details"><b>' +
            esc(host) +
            "</b><small>" +
            Number(n) +
            (n === 1 ? " cookie" : " cookies") +
            '</small></div><button data-cookiedomain="' +
            esc(host) +
            '">Remove</button></div>',
        )
        .join("") +
      (results.length > 100
        ? "<p>Showing the first 100 sites. Search to narrow the list.</p>"
        : results.length
          ? ""
          : "<p>No matching sites.</p>");
  };
  input.oninput();
}
function permissionsPanel(items) {
  show(
    "access",
    "<h2>Site permissions</h2><p>Reset a decision to be asked again next time.</p>" +
      (items?.length
        ? items
            .map(
              (o) =>
                '<div class="item"><div class="details"><b>' +
                esc(o.origin) +
                "</b><small>" +
                esc(o.label) +
                " · " +
                (o.allowed ? "Allowed" : "Blocked") +
                '</small></div><button data-permission="' +
                esc(o.origin) +
                '" data-kind="' +
                Number(o.kind) +
                '">Reset</button></div>',
            )
            .join("")
        : items
          ? "<p>No saved site decisions.</p>"
          : "<p>Checking this profile…</p>"),
    $("[data-do=menu]"),
    true,
  );
}

function act(cmd, el, id) {
  if (popup === cmd && el && !panel.contains(el)) {
    dismiss();
    return;
  }
  if (!["zoom", "plus", "minus"].includes(cmd)) dismiss();
  switch (cmd) {
    case "spaces":
      spaces();
      break;
    case "saveSpace":
      saveSpace();
      break;
    case "commands":
      commands();
      break;
    case "extensions":
      extensionsPanel();
      if (!state.private) send("extensions");
      break;
    case "shield":
      protection();
      send("blockCount");
      break;
    case "installExtension":
    case "cancelExtension":
      extensionsPanel();
      send(cmd);
      if (cmd === "cancelExtension") send("extensions");
      break;
    case "menu":
      show(
        cmd,
        row("new", "New tab", "Ctrl+T", "plus") +
          row("window", "New window", "Ctrl+N", "max") +
          row("private", "New private window", "Ctrl+Shift+N") +
          "<hr>" +
          row("commands", "Quick find", "Ctrl+K", "search") +
          row("spaces", "Spaces & recently closed", "", "layers") +
          row("history", "History", "Ctrl+H") +
          row("downloads", "Downloads", "Ctrl+J", "download") +
          row("bookmarks", "Bookmarks", "Ctrl+Shift+O", "star") +
          row("extensions", "Extensions") +
          row("shield", "Ad blocking") +
          '<hr><div class="zoom"><span class="label">Zoom</span><button data-do="minus" title="Zoom out">' +
          icon("min") +
          '</button><button data-do="zoom" id="percent" title="Reset zoom">' +
          tab.zoom +
          '%</button><button data-do="plus" title="Zoom in">' +
          icon("plus") +
          '</button><button data-do="full" title="Full screen">' +
          icon("full") +
          "</button></div><hr>" +
          (tab.url
            ? row("find", "Find in page", "Ctrl+F", "search") +
              row("save", "Save page as…", "Ctrl+S", "download") +
              row("print", "Print…", "Ctrl+P") +
              row("devtools", "Developer tools", "F12", "tune")
            : "") +
          row("stats", "Performance", "", "sleep") +
          row("reopen", "Reopen closed tab", "Ctrl+Shift+T", "reload") +
          "<hr>" +
          row("customize", "Settings", "", "tune") +
          row("quit", "Exit", "", "close"),
        el,
      );
      break;
    case "scene": {
      const cycle = [
        "dawn",
        "dusk",
        "night",
        "plain",
        ...(art.custom ? ["custom"] : []),
      ];
      send(
        "theme",
        cycle[(cycle.indexOf(profile.wallpaper) + 1) % cycle.length],
      );
      break;
    }
    case "customize":
      settings();
      break;
    case "history":
    case "bookmarks":
    case "tabs":
      list(cmd);
      break;
    case "profile":
      show(
        cmd,
        "<h2>" +
          (state.private
            ? "Private window"
            : "Vale · " + esc(state.persona || "Default")) +
          "</h2><p>" +
          (state.private
            ? "Visits won’t be saved to your Vale history. Downloads stay on disk."
            : "Each profile keeps separate bookmarks, settings, cookies and site data.") +
          "</p>" +
          ["Default", "Work", "Personal"]
            .filter((n) => n !== state.persona || state.private)
            .map(
              (n) =>
                '<button class="row" data-persona="' +
                n +
                '">' +
                icon("max") +
                "Open " +
                n +
                " profile</button>",
            )
            .join("") +
          "<hr>" +
          row("private", "New private window") +
          row("customize", "Preferences", "", "tune"),
        el,
      );
      break;
    case "apps":
      show(
        cmd,
        profileApps
          .map(
            ([s, u]) =>
              '<button class="row" data-url="https://' +
              u +
              '/">' +
              fav("https://" + u) +
              s +
              "</button>",
          )
          .join(""),
        el,
      );
      break;
    case "info":
      if (!tab.url) {
        focusBar();
        break;
      }
      show(
        cmd,
        "<h2>" +
          esc(new URL(tab.url).hostname) +
          "</h2><p>" +
          (tab.url.startsWith("https:")
            ? "HTTPS address"
            : "HTTP · Connection is not encrypted") +
          "</p>" +
          row("mute", tab.muted ? "Unmute tab" : "Mute tab"),
        el,
      );
      break;
    case "add":
      show(
        cmd,
        '<h2>Add shortcut</h2><form><input placeholder="Name" maxlength="36" aria-label="Name" required><input placeholder="URL" aria-label="URL" required><button class="primary" type="submit">Done</button></form>',
        el,
      );
      panel.querySelector("input").focus();
      panel.querySelector("form").onsubmit = (e) => {
        e.preventDefault();
        let [name, url] = e.target.elements;
        try {
          const text = url.value.trim();
          const u = new URL(text.includes("://") ? text : "https://" + text);
          if (
            !["http:", "https:"].includes(u.protocol) ||
            u.username ||
            u.password ||
            !name.value.trim()
          )
            throw Error();
          send("shortcut", u.href, { name: name.value });
          dismiss();
        } catch {
          toast("Enter a name and a valid web address.");
        }
      };
      break;
    case "go":
      navigate(query.value);
      break;
    case "focus":
      focusBar();
      break;
    case "plus":
    case "minus":
    case "zoom":
      send("zoom", cmd === "plus" ? "+" : cmd === "minus" ? "-" : "");
      break;
    case "bookmark":
      if (tab.url) send(cmd);
      break;
    case "stats":
    case "statsRefresh":
      stats();
      break;
    case "sleep":
      send("sleep");
      break;
    case "clearPanel":
      show(
        "clearPanel",
        "<h2>Clear browsing data</h2><p>Changes apply immediately. Clearing cookies may sign you out of websites.</p>" +
          row("clear", "Vale history and visit counts", "", "history") +
          row("cache", "Cached files", "", "close") +
          row("cookies", "Cookies", "", "close") +
          row("all", "All WebView2 profile data", "", "close"),
        $("[data-do=menu]"),
        true,
      );
      break;
    case "cache":
    case "cookies":
    case "all":
      show(
        "confirm",
        '<h2>Clear selected data?</h2><p>This cannot be undone.</p><button class="primary" data-clear="' +
          cmd +
          '">Clear data</button><button data-do="clearPanel">Cancel</button>',
        $("[data-do=menu]"),
      );
      break;
    case "cookieList":
      cookiesPanel();
      send(cmd);
      break;
    case "access":
      permissionsPanel();
      send("siteList");
      break;
    case "pickExtension":
      extensionsPanel([]);
      send("pickExtension");
      break;
    case "keys":
      show(
        "keys",
        "<h2>Keyboard shortcuts</h2>" +
          [
            ["New tab", "Ctrl+T"],
            ["Close tab", "Ctrl+W"],
            ["Reopen tab", "Ctrl+Shift+T"],
            ["New window", "Ctrl+N"],
            ["Private window", "Ctrl+Shift+N"],
            ["Search tabs", "Ctrl+Shift+A"],
            ["Address bar", "Ctrl+L"],
            ["Quick find", "Ctrl+K"],
            ["Find in page", "Ctrl+F"],
            ["Downloads", "Ctrl+J"],
            ["History", "Ctrl+H"],
            ["Bookmark", "Ctrl+D"],
            ["Developer tools", "F12"],
            ["Fullscreen", "F11"],
          ]
            .map(
              ([label, key]) =>
                '<div class="row status"><span>' +
                label +
                "</span><span>" +
                key +
                "</span></div>",
            )
            .join(""),
        $("[data-do=menu]"),
      );
      break;
    case "resetPanel":
      show(
        "resetPanel",
        '<h2>Reset Vale settings?</h2><p>Your history, shortcuts and bookmarks will be kept.</p><button class="primary" data-do="reset">Reset settings</button><button data-do="customize">Cancel</button>',
        $("[data-do=menu]"),
      );
      break;

    case "new":
      pendingFocus = true;
      send(cmd);
      break;
    case "clear":
      send(cmd);
      break;
    default:
      send(cmd, "", { id });
  }
}
const profileApps = [
  ["Gmail", "mail.google.com"],
  ["Drive", "drive.google.com"],
  ["Maps", "maps.google.com"],
  ["YouTube", "youtube.com"],
  ["Docs", "docs.google.com"],
  ["Calendar", "calendar.google.com"],
];
function navigate(s, newTab = false) {
  if (!s.trim()) return;
  dismiss();
  document.activeElement.blur();
  send(newTab ? "open" : "go", s);
}
document.addEventListener("click", (e) => {
  let b = e.target.closest("button"),
    t = e.target.closest(".tab");
  if (!b && t) {
    dismiss();
    send("switch", "", { id: +t.dataset.id });
    return;
  }
  if (!b) {
    if (!panel.contains(e.target)) dismiss();
    return;
  }
  const a = b.dataset;
  if (a.web) {
    navigate($("#quick").value);
    return;
  }
  if (a.space) {
    dismiss();
    send("openSpace", a.space);
    return;
  }
  if (a.recent) {
    dismiss();
    send("reopen", "", { index: Number(a.recent) });
    return;
  }
  if (a.inspect) {
    inspectSpace(a.inspect);
    return;
  }
  if (a.erase) {
    show(
      "deleteSpace",
      `<h2>Delete space?</h2><p>Remove “${esc(a.erase)}” from this profile? Open tabs will stay open.</p><div class="tools"><button data-inspect="${esc(a.erase)}">Cancel</button><button class="primary" data-confirmspace="${esc(a.erase)}">Delete space</button></div>`,
      menuAnchor(),
      true,
    );
    return;
  }
  if (a.confirmspace) {
    send("deleteSpace", a.confirmspace);
    return;
  }
  if (a.fold) {
    if (folded.has(a.fold)) folded.delete(a.fold);
    else folded.add(a.fold);
    $$(".group-chip").forEach((el) => el.remove());
    renderGroups();
    $$(".group-chip")
      .find((el) => el.dataset.fold === a.fold)
      ?.focus();
    return;
  }
  if (a.cookiedomain) {
    show(
      "confirmCookies",
      "<h2>Remove cookies?</h2><p>This can sign you out of " +
        esc(a.cookiedomain) +
        '.</p><button class="primary" data-forgetdomain="' +
        esc(a.cookiedomain) +
        '">Remove cookies</button><button data-do="cookieList">Cancel</button>',
      $("[data-do=menu]"),
      true,
    );
    return;
  }
  if (a.forgetdomain) {
    cookiesPanel();
    send("forgetCookies", a.forgetdomain);
    return;
  }
  if (a.permission) {
    send("resetSite", a.permission, { kind: Number(a.kind) });
    return;
  }
  if (a.deleterule) {
    send("ruleDelete", a.deleterule);
    return;
  }
  if (a.unallow) {
    send("unallow", a.unallow);
    return;
  }
  if (a.uninstall) {
    show(
      "removeExtension",
      '<h2>Remove extension?</h2><p>The local source folder will be kept.</p><button class="primary" data-confirmext="' +
        esc(a.uninstall) +
        '">Remove</button><button data-do="extensions">Cancel</button>',
      extButton(),
      true,
    );
    return;
  }
  if (a.confirmext) {
    extensionsPanel();
    send("removeExtension", a.confirmext);
    return;
  }
  if (a.persona) {
    send("profile", a.persona);
    dismiss();
  } else if (a.pick) pick(a.pick);
  else if (a.edit) editShortcut(a.edit);
  else if (a.organize) folderMenu(a.organize);
  else if (a.folder)
    show(
      "folder",
      profile.bookmarks
        .filter((l) => profile.folders[l.url] === a.folder)
        .map(
          (l) =>
            '<button class="row" data-url="' +
            esc(l.url) +
            '">' +
            fav(l.url) +
            '<span class="label">' +
            esc(l.title) +
            "</span></button>",
        )
        .join(""),
      b,
    );
  else if (a.clear) {
    send("clearData", a.clear);
    dismiss();
  } else if ("group" in a) {
    send("group", a.group, { id: +a.target });
    dismiss();
  } else if (a.url && e.shiftKey) {
    send("window", a.url);
    dismiss();
  } else if (a.url) navigate(a.url, e.ctrlKey);
  else if (a.do)
    act(
      a.do,
      b,
      t ? +t.dataset.id : b.dataset.target ? +b.dataset.target : undefined,
    );
  else if (a.switch) {
    dismiss();
    send("switch", "", { id: +a.switch });
  } else if (a.remove) {
    send("unpin", a.remove);
    dismiss();
  } else if (a.delete) {
    send("remove", a.delete);
    if (popup === "folder") dismiss();
  } else if (a.forget) send("forget", a.forget);
  else if (a.theme) {
    send("theme", a.theme);
    $$("[data-theme]").forEach((x) => x.classList.toggle("selected", b === x));
  }
});
panel.addEventListener("change", (e) => {
  if (e.target.dataset.extension) {
    send("toggleExtension", e.target.dataset.extension, {
      enabled: e.target.checked,
    });
    e.target.disabled = true;
    return;
  }
  if (e.target.dataset.setting) send(e.target.dataset.setting);
  if (e.target.tagName === "SELECT")
    send(e.target.dataset.choice, e.target.value);
  if (e.target.dataset.setting === "dark")
    panel.querySelector("[data-setting=system]").checked = false;
});
document.addEventListener("auxclick", (e) => {
  if (e.button !== 1) return;
  const t = e.target.closest(".tab"),
    b = e.target.closest("[data-url]");
  if (t) send("close", "", { id: +t.dataset.id });
  else if (b) navigate(b.dataset.url, true);
});
tabs.oncontextmenu = (e) => {
  const el = e.target.closest(".tab");
  if (!el) return;
  e.preventDefault();
  const t = state.tabs.find((t) => t.id === +el.dataset.id);
  show(
    "tabmenu",
    row("duplicate", "Duplicate", "", "plus") +
      row("pin", t.pinned ? "Unpin tab" : "Pin tab", "", "star") +
      (!t.pinned
        ? '<div class="row status"><span class="label">Tab group</span>' +
          [...colors, ""]
            .map(
              (c) =>
                '<button class="swatch" title="' +
                (c || "Ungroup") +
                '" data-group="' +
                c +
                '" data-color="' +
                c +
                '">' +
                (c ? "" : icon("close")) +
                "</button>",
            )
            .join("") +
          "</div>"
        : "") +
      row("mute", t.muted ? "Unmute" : "Mute tab") +
      row("reopen", "Reopen closed tab", "", "reload") +
      row("close", "Close tab", "Ctrl+W"),
    el,
  );
  panel.querySelectorAll("button").forEach((b) => (b.dataset.target = t.id));
};
let hoverTimer;
tabs.addEventListener("pointerover", (e) => {
  const el = e.target.closest(".tab");
  clearTimeout(hoverTimer);
  if (!el || popup || dragId) return;
  const t = state.tabs.find((t) => t.id === +el.dataset.id);
  if (!t?.url || t === tab) return;
  hoverTimer = setTimeout(() => {
    if (!el.matches(":hover") || popup || dragId) return;
    show(
      "preview",
      '<div class="row status">' +
        fav(t.url) +
        '<span class="label">' +
        esc(t.title) +
        "</span></div><p>" +
        esc(new URL(t.url).hostname) +
        (t.asleep || t.suspended ? " · Sleeping" : "") +
        "</p>",
      el,
    );
  }, 550);
});
tabs.addEventListener("pointerout", (e) => {
  if (e.target.closest(".tab") !== e.relatedTarget?.closest?.(".tab")) {
    clearTimeout(hoverTimer);
    if (popup === "preview") dismiss();
  }
});
tabs.ondragstart = (e) => {
  dragId = +e.target.closest(".tab").dataset.id;
  e.dataTransfer.setData("text/plain", "tab");
};
tabs.ondragover = (e) => e.preventDefault();
tabs.ondrop = (e) => {
  e.preventDefault();
  const to = $$(".tab").indexOf(e.target.closest(".tab"));
  if (to >= 0 && dragId) send("move", "", { id: dragId, to });
};
tabs.ondragend = () => (dragId = null);
tabs.onwheel = (e) => (tabs.scrollLeft += e.deltaY);
$("#drag").onmousedown = (e) => {
  if (!e.button) send(e.detail === 2 ? "maximize" : "drag");
};
// Send no typed text to the host until the user submits the address.
let preparedAt = -Infinity;
function preparePage(event) {
  if (!tab || tab.url || state.private || !event.target.value.trim()) return;
  if (performance.now() - preparedAt < 10000) return;
  preparedAt = performance.now();
  send("preparePage");
}
for (const field of [addr, query]) field.addEventListener("input", preparePage);
addr.onfocus = () => addr.select();
function highlight(value, term) {
  const i = value.toLowerCase().indexOf(term);
  return i < 0
    ? esc(value)
    : esc(value.slice(0, i)) +
        "<strong>" +
        esc(value.slice(i, i + term.length)) +
        "</strong>" +
        esc(value.slice(i + term.length));
}
addr.oninput = () => {
  if (!profile.suggestions) {
    dismiss();
    return;
  }
  let term = addr.value.trim().toLowerCase();
  const matches = [
    ...new Map(
      [...profile.bookmarks, ...profile.history]
        .filter((l) => (l.url + " " + l.title).toLowerCase().includes(term))
        .map((l) => [l.url, l]),
    ).values(),
  ].slice(0, 6);
  if (!term || !matches.length) {
    dismiss();
    return;
  }
  show(
    "suggest",
    matches
      .map(
        (l) =>
          '<div class="item"><button data-url="' +
          esc(l.url) +
          '">' +
          fav(l.url) +
          '<span class="details"><b>' +
          highlight(l.title, term) +
          "</b><small>" +
          highlight(l.url, term) +
          "</small></span></button></div>",
      )
      .join(""),
    $("#omni"),
    true,
  );
};
document.addEventListener("keydown", (e) => {
  if (e.ctrlKey && !e.altKey && e.key.toLowerCase() === "k") {
    e.preventDefault();
    commands();
    return;
  }
  if (e.shiftKey && e.key === "Delete" && popup === "suggest") {
    const url = e.target.dataset.url;
    if (url) {
      send("forget", url);
      dismiss();
      addr.focus();
    }
    return;
  }
  if (e.key === "Escape") {
    dismiss();
    addr.value = tab.url;
    document.activeElement.blur();
    send("escape");
    return;
  }
  if (e.key === "Enter") {
    if ([addr, query].includes(e.target)) {
      navigate(e.target.value, e.altKey);
      e.preventDefault();
    }
    if (e.target.matches(".tab")) e.target.click();
    if (e.target === panel.querySelector("input") && $("#items"))
      $("#items button")?.click();
  }
  if (["ArrowDown", "ArrowUp"].includes(e.key) && popup) {
    const choices = $$("#panel button");
    if (!choices.length) return;
    e.preventDefault();
    choices[
      (choices.indexOf(e.target) +
        (e.key === "ArrowDown" ? 1 : -1) +
        choices.length) %
        choices.length
    ].focus();
  }
});
bridge.addEventListener("message", ({ data }) => {
  if (data.extensions) {
    if (popup === "extensions") extensionsPanel(data.extensions);
    return;
  }
  if (data.extensionError) {
    if (popup === "extensions")
      show(
        "extensions",
        "<h2>Extensions</h2><p>" +
          esc(data.extensionError) +
          "</p>" +
          row("extensions", "Try again", "", "reload"),
        extButton(),
        true,
      );
    else toast(data.extensionError);
    return;
  }
  if (data.review) {
    extensionPrompt(data.review);
    return;
  }
  if (data.blocked !== undefined) {
    if (popup === "shield") protection(data.blocked);
    return;
  }
  if (data.cookieDomains || data.cookieError) {
    if (popup === "cookieList")
      cookiesPanel(data.cookieDomains, data.cookieError);
    return;
  }
  if (data.sites) {
    if (popup === "access") permissionsPanel(data.sites);
    return;
  }
  if (data.action && state) act(data.action);
  else if (data.photo) {
    art.custom = data.photo;
    if (profile?.wallpaper === "custom")
      $("#home").style.backgroundImage = "url(" + data.photo + ")";
  } else if (data.memory !== undefined) {
    updateMemory(data);
  } else if (data.dismiss) {
    dismiss();
    addr.blur();
    if (tab) addr.value = tab.url;
  } else if (data.error) toast(data.error);
  else {
    const firstRender = !state;
    render(data);
    if (firstRender) {
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          send("toolbarReady");
          sample();
        }),
      );
    }
  }
});
send("ready");
