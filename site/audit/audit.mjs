// The browser audit for the built site: `node audit.mjs DIST OUT`.
//
// It serves DIST on a local port with the production content security policy (`csp.txt` in this directory), so a
// page that needs more than the policy allows fails here, and it fails on any policy violation or
// console error. It then checks the text version with axe, checks that Tab can leave the canvas,
// clicks through the live demo, and writes screenshots to OUT.
import { chromium } from "playwright";
import axe from "axe-core";
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { extname, join, normalize, resolve, sep } from "node:path";

const [distArg, outArg] = process.argv.slice(2);
if (!distArg || !outArg) {
  console.error("usage: node audit.mjs DIST OUT");
  process.exit(2);
}
const dist = resolve(distArg);
const out = resolve(outArg);
mkdirSync(out, { recursive: true });

const here = new URL(".", import.meta.url).pathname;
// The header production sends for ui.tokito.dev, word for word (the nginx config copies this file).
// `style-src` carries two hashes with `'unsafe-hashes'` because eframe 0.38.1 sets two inline style
// attributes when it starts (`Elements::new` in eframe's `web/embedded_views.rs`), for views below the
// canvas that this site does not use:
//   sha256-aMIH...  position: absolute; left: 0px; top: 0px; width: 0; height: 0; z-index: 0; pointer-events: none;
//   sha256-biLF...  display: none;
// The audit fails on any other violation, so an eframe update that changes these values turns it red.
const csp = readFileSync(join(here, "csp.txt"), "utf8").trim();
const targets = JSON.parse(readFileSync(join(here, "targets.json"), "utf8"));

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".css": "text/css",
  ".wasm": "application/wasm",
  ".json": "application/json",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".ico": "image/x-icon",
  ".txt": "text/plain; charset=utf-8",
  ".md": "text/markdown; charset=utf-8",
  ".xml": "application/xml",
  ".webmanifest": "application/manifest+json",
};

const server = createServer((req, res) => {
  const url = new URL(req.url, "http://localhost");
  let path = normalize(decodeURIComponent(url.pathname));
  if (path.endsWith(sep) || path.endsWith("/")) path = join(path, "index.html");
  let file = join(dist, path);
  let status = 200;
  if (!file.startsWith(dist) || !existsSync(file) || !statSync(file).isFile()) {
    file = join(dist, "404.html");
    status = 404;
  }
  const headers = {
    "Content-Type": TYPES[extname(file)] ?? "application/octet-stream",
    "Content-Security-Policy": csp,
  };
  let body;
  if (String(req.headers["accept-encoding"]).includes("gzip") && existsSync(`${file}.gz`)) {
    body = readFileSync(`${file}.gz`);
    headers["Content-Encoding"] = "gzip";
  } else {
    body = readFileSync(file);
  }
  headers["Content-Length"] = body.length;
  res.writeHead(status, headers);
  res.end(req.method === "HEAD" ? undefined : body);
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const base = `http://127.0.0.1:${server.address().port}`;

const failures = [];
const notes = [];
const fail = (where, what) => {
  failures.push(`${where}: ${what}`);
  console.error(`FAIL ${where}: ${what}`);
};
const note = (text) => {
  notes.push(text);
  console.log(text);
};

const browser = await chromium.launch({
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--use-gl=angle", "--ignore-gpu-blocklist"],
});

const READY_MS = 120_000;

// A page in a fresh context that records every console error, page error, failed request and policy violation.
async function open(where, { width, height, scheme = "light", theme, reducedMotion = "reduce", init } = {}) {
  const context = await browser.newContext({
    viewport: { width, height },
    colorScheme: scheme,
    reducedMotion,
    serviceWorkers: "block",
  });
  await context.addInitScript(
    ({ theme }) => {
      window.__violations = [];
      document.addEventListener("securitypolicyviolation", (e) =>
        window.__violations.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} (${e.sourceFile}:${e.lineNumber})`),
      );
      if (theme) {
        try {
          localStorage.setItem("tokito-ui-site-theme", theme);
        } catch {}
      }
    },
    { theme },
  );
  if (init) await context.addInitScript(init);
  const page = await context.newPage();
  page.on("console", (m) => {
    const text = m.text();
    if (m.type() === "error" || /content security policy|refused to/i.test(text)) fail(where, `console ${m.type()}: ${text}`);
  });
  page.on("pageerror", (e) => fail(where, `page error: ${e.message}`));
  page.on("requestfailed", (r) => fail(where, `request failed: ${r.url()} ${r.failure()?.errorText}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && r.request().resourceType() !== "document") fail(where, `${r.status()} for ${r.url()}`);
  });
  return { context, page };
}

async function violations(where, page) {
  const list = await page.evaluate(() => window.__violations ?? []);
  for (const v of list) fail(where, `content security policy violation: ${v}`);
}

const AXE_TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"];
async function runAxe(where, page) {
  await page.evaluate(axe.source);
  const result = await page.evaluate(
    (tags) => window.axe.run(document, { runOnly: { type: "tag", values: tags }, resultTypes: ["violations"] }),
    AXE_TAGS,
  );
  for (const v of result.violations) {
    fail(where, `axe ${v.id} (${v.impact}): ${v.help} at ${v.nodes.map((n) => n.target.join(" ")).slice(0, 4).join(" | ")}`);
  }
  note(`${where}: axe ${result.violations.length} violations`);
}

// Waits for a few animation frames, so the canvas has handled the key that was just pressed.
const frames = (page, count = 4) =>
  page.evaluate(
    (count) =>
      new Promise((done) => {
        let seen = 0;
        const tick = () => (++seen >= count ? done() : requestAnimationFrame(tick));
        requestAnimationFrame(tick);
      }),
    count,
  );

// A screenshot of the window, not of the whole page: each section scrolled to the top of the window,
// with its pictures and the font loaded, so a reviewer can read what a reader would see.
async function sectionShots(where, page, prefix) {
  await page.evaluate(() => document.activeElement?.blur());
  const ids = await page.evaluate(() => [...document.querySelectorAll("main > section[id]")].map((s) => s.id));
  for (const id of ids) {
    await page.evaluate((id) => document.getElementById(id).scrollIntoView({ block: "start", behavior: "instant" }), id);
    // The page keeps loading="lazy" for readers. A section scrolled to its top leaves its lower pictures
    // outside the browser's lazy-load margin, so the audit loads them now; each file must still load and decode.
    await page.evaluate((id) => document.querySelectorAll(`#${id} img`).forEach((img) => { img.loading = "eager"; }), id);
    await page
      .waitForFunction(
        (id) => [...document.querySelectorAll(`#${id} img`)].every((img) => img.complete && img.naturalWidth > 0),
        id,
        { timeout: 30_000 },
      )
      .catch(() => fail(where, `the pictures in #${id} did not load`));
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(150);
    await page.screenshot({ path: join(out, `${prefix}-${id}.png`) });
  }
}

async function live(where, page) {
  await page.waitForSelector("html[data-view=live]", { timeout: READY_MS });
  await page.waitForTimeout(1500);
}

// Observe the final cancellation state even if eframe stops propagation at the canvas.
async function checkCommandShortcut(where, page, expected) {
  await page.evaluate(() => {
    window.commandKey = null;
    const observe = (event) => {
      if (event.key.toLowerCase() !== "k") return;
      window.removeEventListener("keydown", observe, true);
      window.commandKey = event;
    };
    window.addEventListener("keydown", observe, true);
  });
  await page.keyboard.press("Control+k");
  await frames(page);
  if (await page.evaluate(() => window.commandKey?.defaultPrevented) !== expected) {
    fail(where, expected ? "Ctrl+K also ran browser search" : "Ctrl+K blocked browser search while the shortcut was inactive");
  }
}

// 1. The text version: axe, first Tab stop, no sideways scroll.
for (const scheme of ["light", "dark"]) {
  for (const [width, height] of [
    [320, 700],
    [768, 900],
    [1280, 800],
  ]) {
    const where = `text ${scheme} ${width}`;
    const { context, page } = await open(where, { width, height, scheme });
    await page.goto(`${base}/?view=text`, { waitUntil: "load" });
    await page.waitForSelector("#theme-select");
    if (await page.evaluate(() => document.documentElement.dataset.view === "live")) fail(where, "the text view started the live demo");
    await runAxe(where, page);
    const font = await page.evaluate(async () => {
      await document.fonts.ready;
      return [...document.fonts].some((f) => f.family === "Inter" && f.status === "loaded");
    });
    if (!font) fail(where, "the Inter font did not load");
    if (!(await page.evaluate(() => [...document.querySelectorAll("[data-open-live]")].some((el) => !el.hidden && el.offsetParent)))) {
      fail(where, "the text view has no visible control to open the live demo");
    }
    await page.keyboard.press("Tab");
    const first = await page.evaluate(() => document.activeElement?.textContent?.trim());
    if (first !== "Skip to content") fail(where, `the first Tab stop is "${first}", not "Skip to content"`);
    const sideways = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    if (sideways > 0) fail(where, `the page scrolls sideways by ${sideways}px`);
    await violations(where, page);
    if (width === 1280 || width === 320) {
      await page.evaluate(() => window.scrollTo(0, 0));
      await sectionShots(where, page, `text-${scheme}-${width}`);
    }
    await context.close();
  }
}

// 2. The live demo at its start: keyboard exit, every family, every block, the toast.
{
  const where = "live keyboard";
  const { context, page } = await open(where, { width: 1280, height: 800, scheme: "dark", theme: "dark" });
  await page.goto(`${base}/#components`, { waitUntil: "load" });
  await live(where, page);
  const canvas = await page.evaluate(() => {
    const c = document.getElementById("app");
    const r = c.getBoundingClientRect();
    return { w: r.width, h: r.height, hidden: document.getElementById("text").hidden };
  });
  if (canvas.w < 1000 || canvas.h < 700) fail(where, `the canvas is ${canvas.w}x${canvas.h}`);
  if (!canvas.hidden) fail(where, "the text layer is still showing under the canvas");
  if (!(await page.evaluate(() => document.querySelector("a.skip[href='#main']").hidden))) {
    fail(where, "Skip to content is still offered while the demo is open, and its target is hidden");
  }
  await runAxe("live 1280 dark", page);

  let reached = 0;
  for (let i = 1; i <= 400; i += 1) {
    await page.keyboard.press("Tab");
    await frames(page);
    if (await page.evaluate(() => document.activeElement?.id === "to-text-end")) {
      reached = i;
      break;
    }
  }
  if (!reached) fail(where, "Tab did not leave the canvas through the end within 400 presses (keyboard trap)");
  else note(`${where}: Tab left the canvas after ${reached} presses`);
  await page.keyboard.press("Shift+Tab");
  await page.waitForTimeout(300);
  const back = await page.evaluate(() => document.activeElement?.id);
  note(`${where}: Shift+Tab from the end link lands on "${back}"`);
  await violations(where, page);
  await context.close();
}

{
  const where = "live clicks";
  const { context, page } = await open(where, { width: 1280, height: 800, scheme: "dark", theme: "dark" });
  await page.goto(`${base}/#components`, { waitUntil: "load" });
  await live(where, page);
  for (const family of targets.families) {
    await page.mouse.click(family.tab.x, family.tab.y);
    await page.waitForTimeout(500);
    if (family.toast) {
      await page.mouse.click(family.toast.x, family.toast.y);
      await page.waitForTimeout(700);
      await page.screenshot({ path: join(out, "live-toast-dark-1280.png") });
    }
  }
  await page.waitForTimeout(1500);
  if (!(await page.evaluate(() => document.documentElement.dataset.view === "live"))) fail(where, "the demo fell back to the text version after the clicks");
  await violations(where, page);
  await context.close();
}

{
  const where = "live blocks";
  const { context, page } = await open(where, { width: 1280, height: 800, scheme: "dark", theme: "dark" });
  await page.goto(`${base}/#blocks`, { waitUntil: "load" });
  await live(where, page);
  for (const block of targets.blocks) {
    await page.mouse.click(block.at.x, block.at.y);
    await page.waitForTimeout(600);
    if (block.name === "Dashboard" || block.name === "Command palette") {
      const opens = block.name === "Command palette";
      await checkCommandShortcut(where, page, opens);
      if (opens) {
        await page.waitForSelector("#app-root input:focus", { state: "attached", timeout: 5000 });
        // The open dialog disables the palette shortcut until it closes.
        await checkCommandShortcut(where, page, false);
        await page.keyboard.press("Escape");
        await frames(page);
      }
    }
  }
  await page.waitForTimeout(1500);
  if (!(await page.evaluate(() => document.documentElement.dataset.view === "live"))) fail(where, "the demo fell back to the text version after the block clicks");
  await violations(where, page);
  await context.close();
}

// 3. Screenshots of the live demo: the top at three widths and the main sections at two, in both themes.
const LIVE_SECTIONS = ["components", "blocks", "theming", "accessibility", "install", "faq"];
for (const theme of ["dark", "light"]) {
  for (const [width, height] of [
    [390, 844],
    [820, 1180],
    [1280, 800],
  ]) {
    const where = `live ${theme} ${width}`;
    const { context, page } = await open(where, { width, height, scheme: theme, theme });
    await page.goto(`${base}/`, { waitUntil: "load" });
    await live(where, page);
    await page.screenshot({ path: join(out, `live-${theme}-${width}-top.png`) });
    await violations(where, page);
    await context.close();
    if (width === 820) continue;
    for (const id of LIVE_SECTIONS) {
      const at = `live ${theme} ${width} #${id}`;
      const shot = await open(at, { width, height, scheme: theme, theme });
      await shot.page.goto(`${base}/#${id}`, { waitUntil: "load" });
      await live(at, shot.page);
      await shot.page.screenshot({ path: join(out, `live-${theme}-${width}-${id}.png`) });
      await violations(at, shot.page);
      await shot.context.close();
    }
  }
}

// A malformed hash must not stop the demo from starting.
{
  const where = "malformed hash";
  const { context, page } = await open(where, { width: 1280, height: 800, scheme: "dark", theme: "dark" });
  await page.goto(`${base}/#%E0%A4%A`, { waitUntil: "load" });
  await live(where, page);
  await violations(where, page);
  await context.close();
}

// 4. A reader who touched the page before the demo was ready keeps the text version and chooses to open the demo.
{
  const where = "touched before ready";
  const { context, page } = await open(where, { width: 1280, height: 800 });
  await page.goto(`${base}/`, { waitUntil: "domcontentloaded" });
  await page.mouse.wheel(0, 300);
  await page.waitForSelector("#status button", { timeout: READY_MS });
  const text = await page.evaluate(() => document.querySelector("#status button").textContent);
  if (!/open it/i.test(text)) fail(where, `the status button says "${text}"`);
  if (await page.evaluate(() => document.documentElement.dataset.view === "live")) fail(where, "the demo took over a page the reader had scrolled");
  await page.click("#status button");
  await page.waitForSelector("html[data-view=live]", { timeout: 10_000 });
  await violations(where, page);
  await context.close();
}

// 5. Without WebGL the page stays a text page.
{
  const where = "no webgl";
  const { context, page } = await open(where, {
    width: 1280,
    height: 800,
    init: () => {
      const get = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
        return /webgl/.test(kind) ? null : get.call(this, kind, ...rest);
      };
    },
  });
  await page.goto(`${base}/`, { waitUntil: "load" });
  await page.waitForTimeout(2000);
  if (await page.evaluate(() => document.documentElement.dataset.view === "live")) fail(where, "the demo started without WebGL");
  if (!(await page.evaluate(() => !document.getElementById("text").hidden))) fail(where, "the text version is hidden");
  await runAxe(where, page);
  await violations(where, page);
  await context.close();
}

await browser.close();
server.close();
writeFileSync(join(out, "report.json"), JSON.stringify({ failures, notes }, null, 2) + "\n");
if (failures.length) {
  console.error(`\n${failures.length} failure(s)`);
  process.exit(1);
}
console.log("\nThe audit passed.");
