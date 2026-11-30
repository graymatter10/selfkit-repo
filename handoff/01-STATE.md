# Current state (2026-11-30)

## Summary
A large multi-session bug hunt (Nov 20–21) found ~170 bugs across Linux, the user's Android phone, code
review, real-device sync tests and a multi-year sync simulation. All high/medium bugs were fixed in batches
on fixer branches; the final fixes (Nov 30) were merged into **`release/2026-11`** together with the Windows
installer work. That branch is the release candidate for **v2026.11.0**. It is NOT merged into `master` yet
because its CI is not green (see "Release blocker").

## Branches (GitHub `graymatter10/selfkit-repo`)
| Branch | What | State |
|---|---|---|
| `master` | last released-to-master state (Nov 20 fixes + dev scripts + decisions) | green |
| `release/2026-11` | **release candidate**: master + all fixer batches (a1…a14) + final core/UI fixes + Windows installers + release notes + this handoff | compile fixed; ci PASSED on `test/sync-release-2`; sync-e2e/linux/windows were running at handoff |
| `claude/chrono-web-categories-853aea` | NEW FEATURE, not in the release: Chrono "Websites" tab + time-based category rules (apps and sites), help text, tests, release-notes draft. Needs the user's screenshot approval before merging | CI green on its own |
| `claude/longrun-sim-56eed2` | Multi-year sync simulation test (`selfkit-appsync/tests/longrun.rs`, 30 d / 1 y / 3 y jobs in `sync-e2e.yml` on `test/sync-longrun-*` branches) | 30 d + 1 y passed earlier; 3 y not finished |

All other `test/*`, `ci/*`, `wip/*` branches were temporary and have been deleted (only `test/sync-release-2`, the
last CI round of the release candidate, is kept until it's read).

## Release blocker (do this first)
CI run on `release/2026-11` (Nov 30) failed in every workflow with exit 101 (Rust compile).
1. Found locally: `selfkit-core/src/conflict.rs` `null_eq` — closure lifetime error
   ("lifetime may not live long enough"). Fixed in the release branch by using a named fn.
2. After that fix `cargo check --workspace --tests` is clean locally, and on `test/sync-release-2` the **ci workflow
   PASSED** (all Rust unit tests, frontends, extension tests; run 46442956509, Nov 30). sync-e2e (46442956080),
   linux (46442956087) and windows (46442956085) were still running at handoff — check them first. The final fixes were written without
   compiling and merged with 8 conflicting Rust files, so TESTS may still fail at runtime: read the CI round on
   `test/sync-release-2` (`gh run list --branch test/sync-release-2`, `gh run view <id> --log-failed`), fix,
   push again to `test/sync-release-<n+1>`.
3. When CI is green: merge `release/2026-11` into `master`, tag `v2026.11.0`, follow `03-BUILD-RELEASE.md`.

## Devices
- The user's phone (OPPO, Android 15) has test builds of all five apps from batch a9 installed. Release APKs
  must be signed with the same (laptop debug) key and installed with `adb install -r` (see DECISIONS 2026-11-30).
- Sync is OFF on the phone. Test builds use a public test key; release builds don't.
- Laptop: Linux i3/X11, low-end; guards in `dev/` (start after each reboot).

## Docs that matter for the release
- `docs/release-notes-2026-11.md` (user-facing notes, per app) — on `release/2026-11`.
- `docs/KNOWN-ISSUES.md` (plain-language known limits shipped with this release) — on `release/2026-11`.
- `docs/DECISIONS.md` newest entries (signing, thermal guard, sync merge rules, release guard).
- `docs/bugs-fixed.md` on the fixer branches: every bug id → fix → files.

## Tools
- `gh` CLI is logged in again (account with `repo` scope) as of Nov 30. If it fails with 401, the user runs `gh auth login -h github.com`.
- The user decided to leave the actual release (tag, sign APKs, publish) to the next assistant.
