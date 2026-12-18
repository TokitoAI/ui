// Chooses between the text version and the live demo, and starts the demo when it is safe to.
// No dependencies. The generator replaces __GLUE__ with the hashed file name.
const GLUE = "__GLUE__";
const VIEW_KEY = "tokito-ui-site-view";
const THEME_KEY = "tokito-ui-site-theme";
// How long the demo gets to draw its second frame before the page gives up and stays as text.
const READY_TIMEOUT_MS = 20000;
const THEMES = ["system", "dark", "light", "high-contrast-dark", "high-contrast-light"];

const root = document.documentElement;
const $ = (id) => document.getElementById(id);
const store = {
  get(key) { try { return localStorage.getItem(key); } catch { return null; } },
  set(key, value) { try { localStorage.setItem(key, value); } catch { /* private mode */ } },
  remove(key) { try { localStorage.removeItem(key); } catch { /* private mode */ } },
};

// "Skip to content" targets the text version, which is hidden while the demo is open.
const skipLink = () => document.querySelector("a.skip[href='#main']");

const status = (text, button) => {
  const box = $("status");
  box.replaceChildren();
  if (button) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.addEventListener("click", button);
    box.append(b);
  } else if (text) {
    const p = document.createElement("p");
    p.textContent = text;
    box.append(p);
  }
};

// The picture sources follow an explicit theme choice, and the system setting otherwise.
const applyTheme = (theme) => {
  if (theme === "system") root.removeAttribute("data-theme"); else root.dataset.theme = theme;
  const dark = theme.endsWith("dark");
  document.querySelectorAll("source[media*='prefers-color-scheme']").forEach((s) => {
    s.dataset.media ??= s.media;
    s.media = theme === "system" ? s.dataset.media : dark ? "all" : "not all";
  });
};
const storedTheme = () => (THEMES.includes(store.get(THEME_KEY)) ? store.get(THEME_KEY) : "system");

const select = $("theme-select");
select.value = storedTheme();
select.addEventListener("change", () => { store.set(THEME_KEY, select.value); applyTheme(select.value); });
select.closest("label").hidden = false;
applyTheme(storedTheme());

const hasWebGl = () => {
  const c = document.createElement("canvas");
  return Boolean(c.getContext("webgl2") || c.getContext("webgl"));
};
const params = new URLSearchParams(location.search);
if (params.get("view") === "text") store.set(VIEW_KEY, "text");

const openLive = () => {
  store.remove(VIEW_KEY);
  location.assign("/" + location.hash);
};
document.querySelectorAll("[data-open-live]").forEach((el) => el.addEventListener("click", (e) => { e.preventDefault(); openLive(); }));

const reason =
  params.get("view") === "text" ? "text"
  : store.get(VIEW_KEY) === "text" ? "preference"
  : typeof WebAssembly !== "object" ? "no-wasm"
  : !hasWebGl() ? "no-webgl"
  : navigator.connection?.saveData ? "save-data"
  : null;

if (reason) {
  if (reason === "text" || reason === "preference" || reason === "save-data") {
    document.querySelectorAll("[data-open-live]").forEach((el) => { el.hidden = false; });
  }
} else {
  document.querySelectorAll("[data-open-live]").forEach((el) => { el.hidden = false; });
  start();
}

async function start() {
  status("Loading the live demo");
  let touched = false;
  const touch = () => { touched = true; };
  const watch = ["keydown", "pointerdown", "wheel", "touchstart", "focusin"];
  watch.forEach((name) => addEventListener(name, touch, true));
  document.addEventListener("selectionchange", () => { if (String(getSelection()).length > 0) touch(); });

  let handle;
  let stopped = false;
  // Back to the text version, whether the demo failed to start, never drew, or panicked later.
  const fallBack = (message) => {
    if (stopped) return;
    stopped = true;
    clearInterval(watcher);
    watch.forEach((name) => removeEventListener(name, touch, true));
    handle?.destroy();
    $("app-root").hidden = true;
    $("text").hidden = false;
    $("text").inert = false;
    skipLink().hidden = false;
    root.dataset.view = "text";
    status(message);
  };
  // The panic watcher starts with the demo, so a panic while it loads is caught too.
  const watcher = setInterval(() => {
    if (handle?.has_panicked()) fallBack("The live demo stopped because of an error. This is the text version.");
  }, 1000);
  try {
    const glue = await import(GLUE);
    await glue.default();
    handle = new glue.WebHandle();
    const text = $("text");
    let hash = "";
    try { hash = decodeURIComponent(location.hash.slice(1)); } catch { /* a malformed escape means no section */ }
    const topmost = [...text.querySelectorAll("main > section[id]")].find((s) => s.getBoundingClientRect().bottom > 64);
    const section = text.querySelector(`main > section[id="${CSS.escape(hash)}"]`) ? hash : scrollY > 0 && topmost ? topmost.id : "";
    $("app-root").hidden = false;
    $("app-root").dataset.state = "loading";
    const ready = new Promise((resolve) => addEventListener("tokito-ui-site:ready", resolve, { once: true }));
    await handle.start(
      $("app"), section, storedTheme(),
      matchMedia("(prefers-reduced-motion: reduce)").matches,
      matchMedia("(prefers-contrast: more)").matches,
    );
    // eframe forwards the key to egui but leaves the browser's search action enabled.
    // Capture it on the way to the canvas or its hidden text input.
    $("app-root").addEventListener("keydown", (event) => {
      if (root.dataset.view !== "live" || event.isComposing || event.altKey || event.shiftKey
          || event.ctrlKey === event.metaKey || event.key.toLowerCase() !== "k"
          || !(event.target === $("app") || event.target instanceof HTMLInputElement)
          || !handle.has_command_shortcut()) return;
      if (event.cancelable) event.preventDefault();
      else event.stopPropagation();
    }, true);
    await Promise.race([
      ready,
      new Promise((_, reject) => setTimeout(() => reject(new Error("the live demo did not draw in time")), READY_TIMEOUT_MS)),
    ]);
    // eframe adds a text input for mobile keyboards and input methods. It is invisible, so it needs a name.
    $("app-root").querySelector("input")?.setAttribute("aria-label", "Text entry for the live demo");
  } catch (error) {
    console.error(error);
    fallBack("The live demo could not start. This is the text version.");
    return;
  }
  if (stopped) return;
  watch.forEach((name) => removeEventListener(name, touch, true));

  const swap = () => {
    const text = $("text");
    root.dataset.view = "live";
    text.hidden = true;
    text.inert = true;
    skipLink().hidden = true;
    $("app-root").dataset.state = "live";
    status("The live demo is open. Screen readers can't read it. The Text version link at the start of the page opens the same content as text.");
  };
  if (touched) status("The live demo is ready. Open it", swap); else swap();
}
