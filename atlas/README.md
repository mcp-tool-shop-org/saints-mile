# saints-mile: how it works

Mapped at 2027-01-01 from commit d5bd15a by Atlas 1.28.0.

## What this is

7 parts, mostly Rust (111 files), Astro (4), JavaScript (3), CSS (2), TypeScript (2), PowerShell (1) and shell (1). Work enters through 6 doors; CI, Release Binaries and fuzz_target_1 each reach 2 parts, and CI is followed because a pull request goes through it. It publishes to crates.io. It deploys a site to GitHub Pages. People run saints-mile. fuzz_target_1 is a command built from fuzz (nothing ships it).

## What changed since 2026-12-08 (caf565c)

- CI now also runs src/ui/widgets/dialogue.rs.
- In src/ui/screens/scene.rs, `render_end_scene` gained a step, `render_dialogue`, before `dim_style`.
- In src/ui/screens/scene.rs, `render_end_scene` lost a step, `render_dialogue`.
- In src/ui/screens/scene.rs, `render_scene` gained a step, `render_dialogue`, before `render_choice_menu`.
- And 1 more change to the order of work.
- 4 files added and 15 changed content, across 3 parts.

## What comes in

1. **CI.** On a pull request to main; on a push to main touching 10 paths; or by hand. Runs src/combat/convoy.rs, src/combat/crowd.rs, src/combat/engine.rs and 46 more; checks src/lib.rs.
2. **Release Binaries.** When a tag matching `v*` is pushed; or by hand. Runs msix/gen-assets.mjs; builds src/main.rs; checks src/lib.rs.
3. **Deploy site to GitHub Pages.** On a push to main touching 2 paths; or by hand. Runs site/astro.config.mjs and site/src/.
4. **OpenSSF Scorecard.** On a `branch_protection_rule` event; on a schedule (`19 21 * * 6`), Saturday at 21:19 UTC; or by hand. Runs no file this map can see.
5. **fuzz_target_1** (a command built from fuzz, which nothing ships). Runs fuzz/fuzz_targets/fuzz_target_1.rs.
6. **saints-mile** (a command people run). Runs src/main.rs.

## What happens through CI

1. The workflow runs 14 files in src and 35 files in tests; it checks src/lib.rs in src.

## Who reads the results

CI writes nothing this map can see.

## The other doors

**Release Binaries** runs msix/gen-assets.mjs, checks src/lib.rs, writes to msix/Assets/, creates a GitHub release, builds src/main.rs into an MSIX package and binaries for darwin-arm64, linux-x64 and win-x64, and uploads them to the release, and publishes to crates.io on a tag push.

**Deploy site to GitHub Pages** runs site/astro.config.mjs and site/src/, and deploys the site.

**OpenSSF Scorecard** runs no file this map can see and uploads a SARIF report to code scanning.

**fuzz_target_1** (a command built from fuzz, which nothing ships) runs fuzz/fuzz_targets/fuzz_target_1.rs and reaches src.

**saints-mile** (a command people run) runs src/main.rs.

## What breaks what

- **src** is imported by 1 part (fuzz), and by 1 more only from tests; it sits on the path of 4 doors.
- **msix/Assets/** is written by msix and read by msix; a hand edit reaches every reader.

## What tends to change together

No two source files changed together often enough to name.

Window: 180 days; a pair counts from 3 shared commits, since the window holds fewer than 30 qualifying commits.

## What no test touches

- **msix** is imported by no test.

verify.sh runs in no workflow.

## Written but never read

Every written place has a reader.

## Helpers that look duplicated

No two parts export a helper that looks alike.

## Generated, never hand-edited

- **msix/Assets/** is written by msix/gen-assets.mjs and msix/resize-logo.mjs.

## Hand-authored

People write .github/, the repository root and site/. Nothing in this repository writes to them.

## Where to start

Start at fuzz/fuzz_targets/fuzz_target_1.rs, which leads on to src/dev/event_log.rs, src/state/settings.rs, src/state/store.rs and src/state/types.rs; this map records no order among them, so the path ends there. This path follows fuzz_target_1 (a command built from fuzz, which nothing ships) from its entry, since CI runs only tests and checks.

## What this map cannot see

- 1 import could not be resolved: `msix/resize-logo.mjs` imports `sharp`, which is not declared.
- 6 writes and 2 reads go to a path their caller passes, not to this repository.
- 4 writes go to the directory the command is run in (saves/) or a path their caller passes, not to this repository.
- 1 read goes to the directory the command is run in (saves/), not to this repository.
- Statistics confidence is low: fewer than 30 qualifying commits in the window, and fewer than 25 source files reach 10 revisions.

Regenerate with `npx --yes @dogfood-lab/atlas map`.
