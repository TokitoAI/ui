# AGENTS.md: ui

`tokito_ui`, the egui component library: the only place Tokito UI primitives are defined.

**Every rule and fact agents need lives in [tokito-brain](https://github.com/TokitoAI/tokito-brain), not in this repo.**
Before doing anything else:

1. Make sure the brain is cloned next to this repo and up to date:
   `gh repo clone TokitoAI/tokito-brain ../tokito-brain` if it's missing, then `git -C ../tokito-brain pull`.
   From a worktree or subfolder, the brain is the sibling of the repo's main checkout.
2. Read `../tokito-brain/AGENTS.md` in full and follow it. It is the single rulebook for every
   Tokito repo, including the work loop: your brain PR is opened and approved before any code.

## Keep Claude usage down

These rules are standing:

1. **Builders and fixers run on `sonnet`, from a detailed plan.**
   - The orchestrator writes the plan: exact files with line ranges, the steps, the tests to add, and the acceptance checks.
   - Joel: "sonnet is good, needs detailed plans".
   - **Strict:** plan properly before handing off to `sonnet`, and never give it complex decisions or planning. The orchestrator makes every design and technical call in the plan, so the builder only executes. If a builder hits an open question, it stops and asks; it never decides. (Joel, 2026-12-16)
   - `opus` only for first-round adversarial reviews, hard design questions and tricky debugging.
   - `haiku` for mechanical work.
2. **One slice per agent.**
   - Start a fresh agent for each PR-sized slice, never one agent for a whole phase.
   - Keep a builder's context under about 150k tokens.
   - Never read a huge file whole: grep, then read line ranges.
3. **Review rounds are capped.**
   - Round 1 is a full review.
   - From round 2, the reviewer checks only the earlier findings and the new diff (`sonnet` is enough), never a full re-review.
   - After round 4, stop and report what still disagrees.
4. **Orchestrators stay small.**
   - Keep live state in a file.
   - Compact or hand off to a fresh session before about 200k tokens of context.
   - Don't poll in loops. Wait on one background command or notification.

This repo is public. The brain is private, so outside contributors follow `README.md` and `CONTRIBUTING.md`.
