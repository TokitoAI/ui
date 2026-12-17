# Contributing to TokitoUI

Thanks for helping. We welcome bug reports, fixes, new components, tests and documentation. This page covers setup, the checks your change has to pass, and what we look for in a pull request.

Please follow the [code of conduct](CODE_OF_CONDUCT.md). To report a security problem, use [SECURITY.md](SECURITY.md), not a public issue.

## Before you start

For a bug fix or a small change, open a pull request straight away. For a new component or a change to a public API, open an issue first and describe what you want to build. Most components follow a [shadcn/ui](https://ui.shadcn.com) counterpart and use its name, so say which one. Agreeing on the API first saves you a rewrite.

## Setup

You need:

- Rust, installed with [rustup](https://rustup.rs). `rust-toolchain.toml` pins Rust 1.96.0, and rustup installs it the first time you build.
- [just](https://github.com/casey/just), which runs the project's commands: `cargo install just`.
- Python 3, for the gallery and Markdown checks. They use only the standard library.
- On Linux, the libraries egui needs to open a window. On Debian or Ubuntu: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev pkg-config`.

Then:

```sh
git clone https://github.com/TokitoAI/ui
cd ui
cargo run --example gallery
```

## Commands

| Command | What it does |
|---|---|
| `just ci` | Everything CI runs. Run it before you push. |
| `just pre-push` | Formatting, Clippy and the tests: the quick loop. |
| `just test` | The tests, screenshot tests included. |
| `just snapshots` | Rewrites the screenshot baselines that changed, and the images in `docs/images/`. |
| `just screenshots` | Rewrites only the images in `docs/images/`. |
| `just fmt` | Formats the code. |
| `just doc` | Builds the API docs, with warnings as errors. |
| `just docs-check` | Checks the Markdown files: links, images, naming and style. |
| `just docs-online` | Also checks that every external link loads. Needs the network. |

`just ci` also builds the library on Rust 1.95, the oldest version we support, and for `wasm32-unknown-unknown`. The first run installs that toolchain and target with rustup.

## Screenshot tests

Most tests render a component with egui_kittest, check its accessibility tree and its behaviour, and compare the picture with a PNG under `tests/snapshots/`. Each test runs in the dark and the light theme. The comparison is exact: one different pixel fails it.

Exact comparison only works when everyone renders the same way. CI renders on the CPU with lavapipe, the software Vulkan driver in Mesa 25.0.7, and that is the reference.

- Debian 13 ships Mesa 25.0.7, and Debian 12 has it in `bookworm-backports`. Install `mesa-vulkan-drivers` and `libvulkan1`, then `export WGPU_BACKEND=vulkan`.
- Without root, download those two packages, unpack them with `dpkg -x` into `~/.local/lavapipe`, and write `~/.local/lavapipe/env.sh`. It exports `VK_DRIVER_FILES` and `VK_ICD_FILENAMES` (both the path of the unpacked `lvp_icd.json`), `WGPU_BACKEND=vulkan`, and an `LD_LIBRARY_PATH` that starts with the unpacked `usr/lib/x86_64-linux-gnu`. `just test`, `just snapshots` and `just screenshots` load that file when it exists.

When your change is meant to alter how something looks:

1. Run `just snapshots`. It rewrites only the baselines that changed.
2. Look at every changed PNG, in both themes, before you commit it. `git status` lists them.
3. If the change shows in the README or in `docs/`, look at the changed images under `docs/images/` as well. They are rendered by the same test run, from the real components, and a test fails when one is out of date.

On macOS, on Windows, or with another Mesa version, a few pixels can differ from CI. That's fine. Don't commit baselines your change didn't mean to touch. Say so in the pull request, and a maintainer will regenerate them on the reference renderer.

## Writing a component

- Take every colour, size, spacing, radius, font and duration from `Tokens`.
- Report an AccessKit role, a name and whichever state applies: checked, expanded, selected, disabled, invalid or busy.
- Follow the [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/) keyboard pattern for the widget. Draw the shared focus ring, and keep the hit target at least 24 by 24 points with `focus::target`.
- Respect reduced motion (`tokens.motion.reduced`) and right-to-left layouts (`theme::direction`).
- Take ids from the caller. Don't derive an id from the layout.
- Mark builders and response types `#[must_use]`, and public enums and option structs `#[non_exhaustive]`.
- Document every public item with an example. The crate denies `missing_docs`, so an undocumented item fails the build.
- Add the component to its family's page in `examples/gallery/pages/`. `just ci` fails when a public component is missing from the gallery.
- Add tests in `tests/visual/<family>/` for each variant and state, with the behaviour checks in the same test.

## Pull requests

- Keep each pull request to one topic.
- Add a line to `CHANGELOG.md` under `Unreleased` for anything a user of the crate would notice.
- For a visual change, put before and after screenshots, dark and light, in the description.
- Run `just ci` before you push.
- A maintainer reviews every pull request. On a pull request from a fork, a maintainer starts CI after a first read.
- We merge with a rebase, so make each commit message say what that commit changes.

## Where things live

| Path | What's there |
|---|---|
| `src/components/<family>/` | The components: actions, forms, overlays, layout, data and feedback |
| `src/studio/` | Tokito's own controls, behind the `studio` feature |
| `src/tokens.rs`, `src/tokens/`, `src/theme.rs` | The theme |
| `src/a11y.rs`, `src/focus.rs`, `src/keyboard.rs`, `src/motion.rs` | Shared accessibility, focus, keyboard and animation code |
| `src/testing.rs` | The screenshot harness, behind the `testing` feature |
| `examples/gallery/` | The gallery |
| `examples/blocks/` | The blocks |
| `tests/visual/` | The tests |
| `tests/snapshots/` | The tests' baseline images |
| `docs/` | The blocks page and the images for the documentation |
| `scripts/` | The gallery and Markdown checks, with their own tests |

## Licence

TokitoUI is MIT licensed. By opening a pull request, you agree that your contribution is released under the same licence.
