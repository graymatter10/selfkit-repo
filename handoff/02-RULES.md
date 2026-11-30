# The user's rules (follow exactly; never ask the user to repeat them)

## Identity and git
- Commits as **"HD 189B" <contact@hd189b.space>**, unsigned (`commit.gpgsign=false`). Automated/snapshot
  commits on test branches as "no name" <noname@noemail.com>. Never write the user's real name or email
  anywhere (code, docs, commits, messages to services).
- Agent docs stay OUT of git (listed in `.git/info/exclude`): `CLAUDE.md`, `AGENTS.md`, `docs/STATUS.md`,
  `docs/templates/`, the bug lists `docs/bugs-*.md`, `docs/LEAD-ORDERS.md`, `docs/STATUS-bugs.md`, and this
  `handoff/` folder.
- Every change updates its docs in the same commit (what, files, data, status). Every decision goes into
  `docs/DECISIONS.md` (newest first, dated, with the reason).
- App ids `com.selfkit.<app>`.

## Compute and the laptop
- Prefer **GitHub Actions** for compiling and tests (repo is public → Actions are free; ~20 parallel jobs).
  The laptop is low-end: local builds only as a last resort, `cargo build -j 6` max, keep ≥1.5 GB RAM free.
- Temperature: short spikes over 70 °C are fine. If the CPU stays ≥70 °C for 2 minutes, all build/test
  work is paused (SIGSTOP) and resumes automatically after ~1 min below 60 °C — `dev/thermal-guard.sh`.
- Battery: unplugged and below 30 % → save work and shut down — `dev/power-guard.sh`.
- Start the guards after every reboot: `for s in thermal-guard power-guard disk-guard temp-log; do setsid nohup dev/$s.sh >/dev/null 2>&1 </dev/null & done`
- Never run the Android emulator (user preference: real phones only) and never run a Windows VM and an
  emulator at the same time.
- Don't delete user files. If disk runs out, stop and tell the user.

## Phones (personal devices)
- The OPPO phone (Android 15; adb serial in the local notes) is the user's REAL phone with real data. Ask the user
  before using a phone. Only `adb install -r` (never uninstall, clear data, change phone settings, touch
  other apps or enter the phone's PIN). Create test items only with a `SYNCTEST` prefix and delete them.
- Keep the phone awake during tests with `dev/keep-awake.sh` (wake + Shift every 2 min); stop it after.
- Sync stays OFF by default on the phone; turn it back off after any sync test.

## Design
- Modern, premium, clean, minimal; the app's own design inspired by (not copying) iOS/macOS. Agenda keeps
  its v0.3 look. New UI needs mockups, then screenshots in light AND dark for the user's approval before
  it ships.

## Working style the user asked for
- Batch bug fixes: collect many bugs, fix them all, then compile once (never fix–compile–fix).
- Never leave a device, the laptop or GitHub idle while there is useful work.
- Ask other running agent sessions before using the laptop, phone or GitHub heavily; never kill another
  session's processes (kill only PIDs you saved yourself; never `pkill -f`).
- Report everything important to the user in the main chat, in plain language.
