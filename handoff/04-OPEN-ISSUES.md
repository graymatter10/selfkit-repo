# Open issues and future work

## Compile status of `release/2026-11` (update this section when you fix things)
- FIXED (Nov 30): `selfkit-core/src/conflict.rs` `null_eq` closure lifetime error.
- After that fix, `cargo check --workspace --tests` passes locally (Nov 30). The full CI round (tests, sync-e2e,
  Linux and Windows packages) on the fixed branch is the next step: branch `test/sync-release-2` was pushed for it —
  check its result first (`gh run list --branch test/sync-release-2`): ci already PASSED; read sync-e2e, linux and windows, fix any failures there.

## Known limits shipped with this release
Plain-language list for users: `docs/KNOWN-ISSUES.md` on `release/2026-11`. Main ones:
- Sync: a removed list item (step, tag, repayment, rule) can come back if both devices changed the same list
  before syncing; a cleared field can come back on records edited >16 times on each device while apart; a PC
  without the agent rarely meets a phone over LAN; "changes waiting" isn't shown for LAN-only sync.
- Android (ColorOS): reminders can be up to ~2 min late (the OS aligns exact alarms); time in an app that was
  uninstalled before Chrono's next background import can be missing (Android only keeps a daily total).
- Hisab PDF export is Latin-only (Bangla needs a shaping engine) — use CSV for Bangla.
- Linux without a system keyring: sync secrets fall back to a 0600 file in the data folder (Sync page says so).
- Browser extension: on Wayland or without the agent, Firefox may count a site up to a minute after you switch apps.
- Accessibility gaps (focus traps, a few focus rings, Esc in some dialogs, small grey text contrast).
- Windows installers are not code-signed (SmartScreen warning).

## Future work (ordered)
1. **Finish the release** (`01-STATE.md` → Release blocker).
2. **Chrono Websites feature** (`claude/chrono-web-categories-853aea`): get the user's approval of real-app
   screenshots (light + dark: Sites tab, site detail, time-rule sheet, Settings → Categories), fix the Android
   pre-check items (Back while the limit picker is open, "Discard?" on the rule sheet, cleared time field → 00:00,
   empty state at 360 dp), rebase on master, ship in the next release.
3. **Per-item list merge** (design written in `docs/PLANNING.md` → "Next (after release)" on the Chrono feature
   branch): item clocks + tombstones inside `fclock` ("field#key", "field!key"), fixes the "removed item comes
   back" and "older item edit lost" limits for every app's lists.
4. **Chrono accuracy on Android**: reconcile from `queryUsageStats(INTERVAL_DAILY)` aggregates (store "untimed"
   app time when the aggregate beats the imported events by ≥5 min) — fixes the uninstalled-app gap.
5. **Exact reminders on ColorOS**: own Kotlin scheduler using `AlarmManager.setAlarmClock` for Agenda.
6. **Send keys.json over LAN** so a passphrase change reaches the agent without a server (R-6 remainder).
7. **Long-run simulation**: run the 3-year job green on the final code; keep it in CI before each release.
8. **Release signing key**: move Android to a dedicated release key with a data-preserving migration path.
9. **Windows**: code-sign installers; confirm the native-messaging host round trip on a real Windows PC.
10. Accessibility fixes listed in KNOWN-ISSUES; Hisab Insights budget line, PDF rounding; Reflect Health
    agent status wording; Chrono weekly-report comparison with sparse weeks; device names (one id, one name).
11. Not tested on hardware: phone ↔ phone sync (only one phone available), real Windows PC, Wayland.

## Where the evidence lives (local laptop only, contains the user's real data — never commit)
`/home/rick/selfkit/docs/bugs-{linux,phone,code,sync,longrun}.md` (all ~170 bug rows with steps),
`docs/STATUS.md`, `docs/LEAD-ORDERS.md`, screenshots in `/shared/selfkitextra/testkit/`.
