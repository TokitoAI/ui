# AGENTS.md

Instructions for coding agents working in this repository. People should read [CONTRIBUTING.md](CONTRIBUTING.md). If this file and CONTRIBUTING.md disagree, CONTRIBUTING.md wins.

## What this is

TokitoUI, a component library for egui 0.38. The crate is `tokito_ui`. Components are in `src/components/<family>/`. Tokito's own controls are in `src/studio/`, behind the `studio` feature.

## Commands

- Run `just ci` before every push. It must pass.
- `just pre-push` runs formatting, Clippy and the tests. Use it while you work.
- Screenshot tests match CI only when rendered with lavapipe from Mesa 25.0.7. `just test` loads `~/.local/lavapipe/env.sh` when it exists. CONTRIBUTING.md explains the setup.

## Rules

- Don't edit PNGs under `tests/snapshots/` or `docs/images/` by hand. Run `just snapshots` or `just screenshots`, then look at every changed image.
- Only update a snapshot when the visual change is intended, and say why in the commit message.
- Document every public item, and add an example where one helps. The crate denies `missing_docs`.
- When you add or change a component, update its gallery page and its tests in `tests/visual/<family>/` in the same change.
- Take every colour and size from `Tokens`. Take widget ids from the caller.
- In Markdown, the library is TokitoUI. Write `tokito_ui` only in code. `just docs-check` enforces this. It also checks links, images and wording.
- Add a CHANGELOG entry under `Unreleased` for changes a user would notice.

## TokitoAI maintainers

If a `tokito-brain` checkout sits next to this repository, read `../tokito-brain/AGENTS.md` in full before anything else, and follow its work loop.
