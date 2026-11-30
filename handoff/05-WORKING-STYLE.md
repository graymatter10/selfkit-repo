# How the last big push was run, and lessons learned (2026-11-20 … 11-30)

The lead session acted as command channel; parallel sessions did the work:
bug hunts on Linux (4 testers, one app each, off-screen Xvfb displays :77–:80), an OPPO phone tester,
a sync tester (phone ↔ laptop), a code reviewer, one bug fixer (its own git worktree/branch, no local
builds), a Windows-installer session (CI only), a long-run simulation (years of use, CI only), and a
feature session (Chrono Websites). ~150 bugs were found and fixed in batches a1…a14+.

## What worked
- **Pipeline:** hunters log bugs in `docs/bugs-<area>.md` → fixer fixes continuously → the lead pushes
  the fixer's tip to `test/sync-fixes-aN` (runs ci + sync-e2e + linux + windows) → APKs via
  `CI_APK_COMMIT=<rev> dev/ci-apk.sh <app> <label>` → install with `adb install -r` → retest.
- **Code review of the fixer's diffs** caught several regressions (P37, C85, C95) before users did.
- **The long-run simulation** (`selfkit-appsync/tests/longrun.rs` on branch `claude/longrun-sim-56eed2`)
  found the worst bugs: R-1 (server records keyed by id only → apps overwrote each other) and R-2/R-6
  (passphrase change). Keep running it before releases (30 d / 1 y / 3 y jobs in sync-e2e).
- `cargo test --no-fail-fast` in CI shows every failure in one run.

## Pitfalls (avoid them)
- **App message cap:** a session that sends 20 messages to other sessions without the user typing gets
  paused. Use a shared orders file (`docs/LEAD-ORDERS.md`) that sessions re-read, and message only for
  decisions/push requests.
- **GitHub concurrency:** cumulative batches make older test-branch runs redundant — cancel them, or the
  newest batch queues behind 20 busy jobs. Cancel linux/windows jobs on branches that only need tests.
- **Single-instance apps:** each Tauri app allows one instance per machine (D-Bus). Two testers can't run
  the same app unless one uses `dbus-run-session --`. Assign apps to testers.
- **AppImages + RAM:** `APPIMAGE_EXTRACT_AND_RUN=1` unpacks ~254 MB per launch into `/tmp` (RAM, tmpfs).
  Delete `/tmp/appimage_extracted_*` after testing (2.8 GB piled up once).
- **Usage-limit pauses:** sessions stop mid-test and leave apps/browsers/Xvfb running — clean up stale
  processes on test displays only.
- **R8 resource shrinking** in release Android builds strips drawables only referenced by name
  (notification icons). Keep them with `res/raw/selfkit_keep.xml` and an `R.drawable` reference.
- **NTFS /shared:** git on `/shared` sees file-mode changes; use `-c core.fileMode=false` for temporary
  worktrees there and never write that setting into the shared `.git/config`.
- **Thermal guard:** a soft-throttle release point below the idle temperature froze all tests for
  minutes; the guard now only pauses after 2 min ≥70 °C.
- **gh CLI** loses its login after some reboots — the user runs `gh auth login -h github.com`.
