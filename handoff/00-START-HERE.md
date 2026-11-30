# Selfkit — handoff for the next AI assistant (start here)

You are taking over **Selfkit**: five personal, offline-first, end-to-end-encrypted apps for ONE user,
on Android (OPPO phone), Linux (i3/X11 laptop) and Windows. Built with **Tauri 2 + Rust + Svelte**
on one shared Rust core. The user is the only customer; there are no other users.

| App | What it does | Version (this release) |
|---|---|---|
| Agenda | tasks, repeats, reminders, board/calendar | 0.4.5 |
| Hisab | money: expenses, accounts, currencies, loans, budgets, CSV import | 0.1.5 |
| Chrono | screen time (Android usage stats, desktop agent, browser extension) | 0.1.5 |
| Dusk | sleep estimated from screen use, naps, ratings | 0.1.5 |
| Reflect | read-only stats across the other four | 0.1.3 |
| selfkit-agent | desktop background service: tracking, sync, backups, native-messaging host | 0.1.0 |
| browser extension | Chromium + Firefox, records active-tab domains for Chrono | (manifest) |

## Read order
1. This folder, in number order: `01-STATE.md` (where things are now), `02-RULES.md` (the user's rules —
   follow them exactly), `03-BUILD-RELEASE.md`, `04-OPEN-ISSUES.md`, `05-WORKING-STYLE.md`.
2. In the repo: `CLAUDE.md` (agent rules), `docs/README.md` (docs index), then only the docs for the
   area you touch. Each app has `docs/apps/<app>/README.md` with a **code map**.
3. Code only when the docs don't answer the question.

## Repo
- GitHub: `graymatter10/selfkit-repo` (public). Local checkout: `/home/rick/selfkit`.
- Layout: `selfkit-core/` (store, merge, crypto, LAN + server sync), `selfkit-appsync/` (app-side sync +
  Tauri commands + app lock commands), `selfkit-agent/`, `apps/<app>/` (Svelte `src/`, Rust `src-tauri/`,
  Android in `src-tauri/gen/android`), `ui/` (shared Svelte: sync page, conflict screen, lock),
  `android-plugins/selfkit-sync/` (Kotlin: WorkManager sync, provider mirrors, biometric lock),
  `extension/` (browser extension), `installer/` (NSIS, Linux packages), `dev/` (helper scripts),
  `.github/workflows/` (ci, sync-e2e, android, linux, windows, release).
- Extra storage on the laptop: `/shared/selfkitextra` (build output, installers, test data, locks).
  The root disk is small — never put big files under `/home`.

## The most important facts
- Data is stored locally in SQLite per app; sync is encrypted (XChaCha20-Poly1305) over the LAN
  and/or a Postgres + S3 server the user owns. Per-field clocks + field merge; a conflict screen for
  what can't merge. See `docs/data-and-sync.md`, `docs/lan-sync.md`, `docs/security.md`.
- Test builds contain a PUBLIC test key and a 3-second app-lock auto-unlock (`lock-test`); release
  builds (`SELFKIT_RELEASE=1`, set by `release.yml`) disable both. Never ship a test build as a release.
- Android APKs are signed with the laptop's debug key on purpose (the phones' installed apps use it;
  a new key would force an uninstall = data loss). See `docs/DECISIONS.md` 2026-11-30.
