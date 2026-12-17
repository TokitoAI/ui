# The TokitoUI website

The site at ui.tokito.dev is built with TokitoUI. The page you see is an eframe app compiled to
WebAssembly and drawn on a canvas. A generated HTML version of the same content sits underneath it for
crawlers, screen readers and browsers that cannot run the demo.

This crate is a workspace member of the library repository and is never published to crates.io.

## One source for everything

All the copy is in `src/content.rs` and `src/content/`. The same Rust values produce:

- the egui app that draws the live page (`src/app.rs`, `src/sections/`, `src/widgets/`, `src/demos/`),
- `index.html`, the text version, with the meta tags, Open Graph tags and JSON-LD,
- `index.md`, `llms.txt` and `llms-full.txt` for AI crawlers,
- `sitemap.xml`, `robots.txt`, `404.html` and `release.json`,
- the CSS, which comes from the library's `Tokens` so the text version matches the live page.

`tests/content.rs` ties the prose to the library: the component counts, the families, the install and
quick start code and the block text must equal what the README and the blocks guide say.

## Build and check

Everything runs from the repository root with `just`. Use `. ~/.local/lavapipe/env.sh` first on a machine
without a GPU, so the snapshot tests render the same pixels as CI.

| Command | What it does |
|---|---|
| `just site` | Build the dist, check it, run the site's tests. `just ci` runs this. |
| `just site-tools` | Install `wasm-bindgen-cli` at the version in `Cargo.lock` and a pinned `wasm-opt`, under the target directory. |
| `just site-wasm` | Build the wasm with the `site` profile, then run `wasm-bindgen` and `wasm-opt -Oz`. |
| `just site-dist` | Write the deployable directory, `$CARGO_TARGET_DIR/site-out/dist`. |
| `just site-check` | Check the dist: HTML, meta, JSON-LD, links, contrast, the content security policy and the size budgets. |
| `just site-test` | Run the site's tests: content, share image and the view snapshots. |
| `just site-snapshots` | Rewrite the snapshots, the share image, the touch icon and `audit/targets.json`. Look at every image before you commit it. |
| `just site-serve` | Serve the dist on `127.0.0.1:8080` with the production content security policy. |
| `just site-audit` | Run the browser audit. It needs Node and Playwright's Chromium. |

The wasm size budget is in `scripts/check-site.py` (`WASM_GZIP_BUDGET`), with a hard cap of 3,500,000
bytes gzipped. The build uses `opt-level = "z"` and `wasm-opt -Oz`, which gave a smaller gzip than
`"s"` (3,257,697 bytes against 3,476,263).

## The browser audit

`audit/audit.mjs` serves the dist with the production content security policy and runs Chromium on
software GL. It fails on:

- any axe violation of WCAG 2.0, 2.1 and 2.2 level A and AA, in the text version at 320, 768 and 1280
  pixels in light and dark, and in the live page,
- a first Tab stop other than "Skip to content", or sideways scrolling at 320 pixels,
- Tab not leaving the canvas (a keyboard trap),
- any console error, page error, failed request or content security policy violation,
- the live demo not starting, or stopping after clicking every family, every block and the toast,
- a page the reader had touched before the demo was ready being taken over.

It writes screenshots to the output directory. Buildkite runs it in the Playwright image after `ci`, and
attaches the screenshots to the build.

`audit/targets.json` holds the click points of the controls the audit presses. A canvas has no
selectors, so `tests/targets.rs` records them from the same code that draws the page, and fails when a
layout change moves one.

`audit/csp.txt` is the `Content-Security-Policy` header production sends, word for word. The audit and
`just site-serve` read it, and the nginx configuration on the host copies it. Its `style-src` allows two
exact inline style values that eframe sets when it starts (see the comment in `audit/audit.mjs`). Update
the file, and the nginx configuration with it, whenever an eframe update changes them.

## Releasing the site

Site tags are `site-vMAJOR.MINOR.PATCH`, starting at `site-v1.0.0`, and the version must equal `version`
in `site/Cargo.toml`. A library tag (`vX.Y.Z`) never publishes the site. When a library release changes a
fact the site states, cut a site tag too.

Pushing a site tag on a commit of `master` starts a Buildkite build that:

1. uploads `.buildkite/site-release.yml` (`.buildkite/upload.sh` makes that decision and prints it),
2. builds and checks the site with `just site`,
3. packs `dist` into `tokito-ui-site-<tag>.tar.gz` byte for byte reproducibly, with its `.sha256`. Every member is a plain file or a directory, owned by 0:0, with no setuid, setgid or sticky bit; `scripts/check-site-archive.py` lists the archive and fails the build otherwise, because the deploy host refuses such an archive whole,
4. creates a GitHub release named "Website <tag>", not marked latest, and uploads both files.

The deploy host notices the release, verifies the checksum, swaps the new directory in and probes the
site. Those scripts live in the infrastructure repository.

### Steps for a maintainer

Agents do not touch production, so these are yours.

1. **Buildkite:** turn on tag builds for the pipeline with a tag filter that allows `site-v*`. Confirm
   the build host's `tokito-gh-token` can create releases on this repository (`contents: write`).
2. **Deploy host:** create `/opt/tokito-ui-site/releases`, copy the compose file and `nginx.conf` from
   the infrastructure repository's `ci/deploy/ui-site/`, pin the nginx image digest, and install the
   deploy script, the release watcher and their systemd units from the same place.
3. **Cloudflare:** in Zero Trust, open the tunnel that serves `tokito.dev` and add the public hostname
   `ui.tokito.dev`, pointing at the `tokito-ui-site-proxy` container the same way the `tokito.dev` route points at its
   nginx container (straight to the container, with no Caddy in between).
4. **First release:** after the pull request merges, push `site-v1.0.0` on `master`, then follow
   `journalctl -u tokito-ui-site-release-watch -f` on the host.
5. **Verify:**
   - `curl -sI -H 'Accept-Encoding: br, gzip' https://ui.tokito.dev/assets/<the .wasm file>` shows
     `content-type: application/wasm` and a `content-encoding`,
   - `https://ui.tokito.dev/llms.txt` loads and `https://ui.tokito.dev/release.json` shows the tag,
   - add `ui.tokito.dev` in Google Search Console (a DNS TXT record through Cloudflare) and submit
     `https://ui.tokito.dev/sitemap.xml`.
