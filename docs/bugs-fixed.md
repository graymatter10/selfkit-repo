# Bug fixes (branch claude/batch-fixes-1655a1, 2026-11-20)

Fixes for bugs logged in `docs/bugs-linux.md` (L*), `docs/bugs-phone.md` (P*, lead B*) and `docs/bugs-code.md` (C*). Not built per fix; CI builds `test/fixes-*` copies of this branch.

## Final core/sync fixes (branch claude/final-fix-core-5a54dc, 2026-11-30, not built locally)

| Bug | Fix | Files | Needs device retest |
|-----|-----|-------|---------------------|
| S-7 / C114 (high) | (a) editors send the record as they loaded it (`base`); the save applies only fields changed from it onto the stored copy (`conflict::edited_fields` for Agenda's patch, `conflict::rebase_edit` for Hisab's whole-record save), so untouched fields keep another device's newer value and clock; tests `stale_editor_save_keeps_a_newer_peer_edit`, `stale_editor_save_keeps_the_other_devices_fields`, `edited_fields_drops_untouched_entries`, Agenda `stale_form_saves_only_what_the_user_changed`. (b) desktop apps watch their DBs (`spawn_db_watch`, every 3 s, read-only): records written by another device or a changed conflict count → `data-changed`; all five frontends already reload on it. Dusk applies patches on the stored copy and Chrono's day note is one text field, so they need no base | `selfkit-core/src/{conflict,store}.rs`, `selfkit-appsync/src/{lib,tauri_cmds}.rs`, `apps/agenda/src-tauri/src/{lib,tasks,ics}.rs`, `apps/agenda/src/{lib/api.ts,lib/state.svelte.ts,components/TaskForm.svelte}`, `apps/hisab/src-tauri/src/lib.rs`, `apps/hisab/src/lib/{api.ts,state.svelte.ts}`, Hisab sheets (one argument each) | PC app open + agent pulls a phone edit: list updates within ~3 s; edit another field in a form opened before → phone's edit kept |
| R-7 (long-run sim, suspected) | not reproduced, no code change: Merge builds the result from A (this device), takes each field picked "b" from the other device and applies line picks to long text; tests `merge_take_b_text_on_either_device` (resolved on A and on B, the other device fast-forwards and its conflict clears) and `merge_with_b_lines_ticked`. The conflict screen sends `picks` "a" + this device's lines by default, so line picks decide long text. The sim's check (C101) compares raw JSON (`!=`, 5000 vs 5000.0) and reads through a second connection, which can produce this finding without a store bug; to be confirmed by the next long-run run | `selfkit-appsync/src/conflicts.rs` (tests) | long-run sim |
| S-10 / C115 | Keep B (`Resolution::KeepRemote`) stores the other side's content as a new version by this device (history with both sides, dirty), so LAN sends it back and the server gets it; `apply_peer`/`apply_remote` also clear a conflict when an already-known or same-content copy holds its other side; tests `keep_b_clears_the_conflict_on_the_other_device` (Agenda notes line + Hisab-style delete), `same_version_arriving_clears_a_settled_conflict` | `selfkit-core/src/store.rs` | phone ↔ PC: same line edited on both, Keep B on one → other clears after its next pass |
| C96 (2nd half) | agent reads/writes secrets with `keychain::get_or_file` / `set_or_file` (selfkit-core): keychain first, the apps' shared `<data_dir>/sync/secrets.json` (0600, same JSON format as appsync's `FileSecrets`) only when the keychain service is missing; `unlock` / `set-secret` say where it went; test `shared_file_round_trip_and_absent_detection` | `selfkit-core/src/keychain.rs`, `selfkit-agent/src/{sync_loop,backup,main}.rs`, docs security/linux/appsync | Linux i3 without keyring: agent `unlock` then the app's Sync page shows the same key |
| C110 | `dev_hooks` returns nothing in release builds (`selfkit_appsync::release_build()`), so a leftover `*_DEMO` variable can't drive a user's app | `apps/*/src-tauri/src/lib.rs` | — |
| C111 | (merged with the UI batch's fix: one list, `model::known_currency`) Hisab `model::currency()` accepts only ISO 4217 codes or the main currency, so CSV rows/older entries with "TKA"/"UDS" are refused instead of counted 1:1; recurring generation skips an item that no longer validates instead of stopping all | `apps/hisab/src-tauri/src/{model,recur}.rs`, csv-import.md | Hisab: import a CSV with currency "TKA" → error row |
| C112 | (merged with the UI batch's fix) any mapped kind column: bank words map (debit/DR/… → expense, credit/CR/… → income, also in the guess), anything else ("Refund") is an error row; test `mapped_kind_column_bank_words_and_unknown` | `apps/hisab/src-tauri/src/csvimport.rs`, csv-import.md | — |
| S-8 / C117 | owner agent: the agent's server and LAN state (newest peer `last_sync` from its status) replace the app's own old/failed pass state → "Synced locally with OPPO … · just now"; test `agent_lan_sync_shows_in_the_headline` | `selfkit-appsync/src/lib.rs` | PC app Sync page while the agent syncs with the phone |
| C109 (part) | `selfkit-appsync/build.rs` declares `rerun-if-env-changed=SELFKIT_RELEASE`. The release-job check (assert `release_build()` in the shipped binary) is workflow work, left to the release session | `selfkit-appsync/build.rs` | — |
| C113, C116, S-2, list/map removals | not fixed (too large or risky for the release), written up for users in `docs/KNOWN-ISSUES.md` | `docs/KNOWN-ISSUES.md` | — |
| C100 | not in this branch: the ignored Windows round-trip test lives on the installers branch; guard it with an env var there | — | — |

## Earlier batch

| Bug | Fix | Files | Needs device retest |
|-----|-----|-------|---------------------|
| L1 / P1 | Starts/Ends picker opens on the day of its default time (next full hour / start + 1 h), not always today | `apps/agenda/src/components/WhenSheet.svelte` | Linux (set clock or wait until 23:xx) |
| B3 | PIN set-up sheet keeps message, Next and "Use a passphrase instead" rows on every step (hidden, not removed), so the pad stays put at "Repeat the PIN" | `ui/src/lock/LockSettings.svelte` | OPPO (all 5 apps share it) |
| B5 | Lock screen no longer keeps a fixed "Wrong PIN. Try again in 30 s." after the wait ends; the live countdown line shows the wait, then "Wrong PIN." | `ui/src/lock/LockGate.svelte` | OPPO (5 wrong PINs, wait, fingerprint cancel) |
| B2 | Lead chose option 2: Dusk's provider serves the local `dusk_nights` table (`/table?name=`), `SelfkitMirror` copies it into Reflect's `dusk.db`. Phone-local, no sync change (DECISIONS 2026-11-20) | `selfkit-appsync/src/android.rs`, `android-plugins/selfkit-sync/.../SelfkitDataProvider.kt`, `SelfkitMirror.kt` | OPPO: Dusk and Reflect APKs both new; open Dusk once, then Reflect → Today sleep tile |
| B4 | Lead chose option 1: Dusk mirrors `agenda,hisab` on Android (manifest + page call on open/foreground); Settings row shows Found / Agenda only / Hisab only / Not found | `apps/dusk/src-tauri/gen/android/app/src/main/AndroidManifest.xml`, `apps/dusk/src/lib/state.svelte.ts`, `SettingsPage.svelte` | OPPO: Dusk Settings + Connections next-day cards |
| B5 / L7 | (updated) after the wait the lock screen says "Enter your PIN" again | `ui/src/lock/LockGate.svelte` | OPPO + Linux |
| P1 | same as L1 | — | — |
| L2 | no text caret in buttons (task rows) | `apps/agenda/src/app.css` | Linux |
| L3 | Esc in a task form field closes / asks to discard | `apps/agenda/src/App.svelte` | Linux |
| L4 | server form checked before secure storage; keyring hint on Linux | `selfkit-appsync/src/tauri_cmds.rs`, `explain.rs`, `ui/src/sync/SyncSettings.svelte` | Linux without keyring |
| L5 | not a code bug: release installers must be built by the release workflows (`SELFKIT_RELEASE=1`, which disables `lock-test`/test key) | — | lead |
| L6 | lock screen shows the full lock file path | `selfkit-appsync/src/lock_cmds.rs`, `selfkit-core/src/applock.rs`, `ui/src/lock/*` | Linux |
| L8 | search Cancel fits in the desktop header | `apps/agenda/src/App.svelte` | Linux |
| L9 | Esc closes the "…" menu; view keys wait while it is open | `apps/agenda/src/App.svelte` | Linux |
| L10 | .ics re-import of an unchanged export = unchanged (empty fields ignored, numbers by value) | `apps/agenda/src-tauri/src/ics.rs` | Linux |
| L11 / P7 | real version in the Settings footer; PRODID without version | `SettingsSheet.svelte`, `ics.rs` | both |
| L2-1 / C31 | Enter in the note saves on desktop + capture popup | `apps/hisab/src/components/AddPanel.svelte` | Linux |
| L2-2 / C32 | number pad stays on desktop while the note has focus | same | Linux |
| P2 | ColorOS alarm alignment (permission fine, plugin schedules exact). Documented: Agenda README + Android Settings hint; setAlarmClock planned post-release (PLANNING, DECISIONS) | `SettingsSheet.svelte`, docs | — |
| P3 | reminder notifications use monochrome app icons (Agenda new `ic_stat_agenda`, Hisab existing `ic_stat_hisab`, Dusk new `ic_stat_dusk`) | `apps/*/src-tauri/src/lib.rs`, `res/drawable/ic_stat_*.xml` | OPPO |
| P4 | done tasks without a completion record are listed from the task (`task-<id>`) in History/Stats | `apps/agenda/src-tauri/src/tasks.rs` | OPPO |
| P5 | unsaved New Task input kept in localStorage and reopened after a kill | `TaskForm.svelte`, `App.svelte`, `state.svelte.ts` | OPPO |
| P6 | long words wrap in the details title and steps | `TaskDetail.svelte` | OPPO |
| P8 | not fixed: needs profiling (no concrete cause) | — | — |
| C1–C3 | clockless records stamp only changed fields; one clockless side = conflict; imports stamp restored fields | `selfkit-core/src/store.rs` | sync tests |
| C4 | not fixed: reminders after a WorkManager sync with Agenda closed need an Agenda-specific hook (Kotlin → Agenda JNI to reschedule, or SyncWorker hook); bigger than a bug fix — lead decision | — | — |
| C5 | lock stop time kept per process (companion object) | `apps/*/…/SelfkitLock.kt` | OPPO ("Don't keep activities") |
| C6 | Forgot PIN wrong passphrase counts as a wrong attempt with waits | `lock_cmds.rs`, `applock.rs` | both |
| C7 | newest reply wins (Overview, Insights, History) | `apps/hisab/src/lib/state.svelte.ts`, `Insights.svelte`, `History.svelte` | Linux |
| C8 | read-only stores on DBs without `fclock` (temp view) | `selfkit-core/src/store.rs` | Windows mixed versions |
| C9 | merged record pushed again in the same pass | `selfkit-core/src/sync/mod.rs` | sync |
| C10 | pending draft write flushed before Save | `apps/hisab/src/lib/state.svelte.ts` | — |
| C11 | not fixed (documented limit): clock set forward ends a lock wait; monotonic clocks stop in deep sleep / restart with the process | `docs/components/app-lock.md` | — |
| C12 | `lock_unlock_biometric` refused outside Android | `lock_cmds.rs` | — |
| C13 | all lock commands `#[tauri::command(async)]` | `lock_cmds.rs` | Linux |
| C14 | agent init needs 12 characters | `selfkit-agent/src/main.rs` | — |
| C15 | settings drop legacy `_clock`; conflict screen hides it | `selfkit-core/src/settings.rs`, `selfkit-appsync/src/conflicts.rs` | — |
| C16 | marker file + watcher → `data-changed` after shared settings were adopted | `selfkit-appsync/src/{android,tauri_cmds,lib}.rs` | OPPO (two apps open) |
| C91 | lock screen applies only the newest lock reply (sequence numbers), since commands are async (C13) | `ui/src/lock/LockGate.svelte` | Linux |
| C17 | MutationObserver keeps new body children inert while locked | `ui/src/lock/LockGate.svelte` | — |
| C18 | recurring entries id `rec-<item>-<date>` | `apps/hisab/src-tauri/src/recur.rs` | two devices |
| C19 | seeded Cash/categories fixed ids | `apps/hisab/src-tauri/src/model.rs` | two fresh devices |
| C20 | merge result checked against cross-field rules, else conflict | `selfkit-core/src/store.rs` | sync |
| C21 | `repeat_day` anchor for monthly/yearly repeats (Rust + calendar preview) | `tasks.rs`, `time.ts`, `api.ts` | — |
| C22 / C25 | CSV dedupe only against existing entries (+kind, account); DR/CR as own word | `apps/hisab/src-tauri/src/csvimport.rs` | — |
| C24 | DST gap reminders fire an hour later | `apps/agenda/src-tauri/src/lib.rs`, `selfkit-agent/src/reminders.rs` | — |
| C26 | search filtered to task text | `tasks.rs` | — |
| C27 | `device_id` exclusive create | `selfkit-core/src/paths.rs` | — |
| C30 | completion id per occurrence `c-<task>-<start>` | `tasks.rs` | two devices |
| L2-3 / C33 | "#tags" in the editor's note become tags (`splitNoteTags`) | `apps/hisab/src/lib/fmt.ts`, `AddPanel.svelte`, `TxSheet.svelte` | Linux |
| L2-4 / C34 | selects right-aligned on WebKitGTK, date/time wrapper pushed right, Note/Tags left | `TxSheet.svelte`, `apps/hisab/src/app.css` | Linux |
| L2-5 / C40 | partly: a failing Undo now shows "Couldn't undo: …" (all apps). Whether the click arrives on WebKitGTK still needs a real-mouse check | `ui/src/toast.svelte.ts` | Linux (real mouse) |
| L2-6 / C41 | Ctrl+, opens Settings from Home too | `apps/hisab/src/App.svelte` | Linux |
| L2-8 / C49 | rates shown in the direction ≥ 1, typed values converted back | `apps/hisab/src/components/Settings.svelte` | Linux + OPPO |
| L4-1 / C35 | wider, smaller-font desktop time fields in 12h | `apps/dusk/src/components/Adjust.svelte` | Linux 12h |
| L4-2 / C36 | `tdisp` for Bed on time, day start list, Trends legend | `StatsGrid.svelte`, `SettingsPage.svelte`, `TrendsPage.svelte` | Linux 12h |
| L4-3 / C37 | singular counts (Dusk, Hisab, Chrono) | `StatsGrid.svelte`, `Timeline.svelte`, Hisab `Insights`/`Categories`, Chrono `Today` | — |
| L4-4 / C38 | "–" for sleep debt / bed on time without nights | `StatsGrid.svelte` | Linux |
| L4-5 / C39 | minute arrow keys carry the hour | `TimeDial.svelte` | Linux |
| L4-6 / C42 | overlapping naps refused | `apps/dusk/src-tauri/src/lib.rs` (`nap_add`) | Linux |
| L4-7 / C44 | Esc closes Adjust/Nap wherever focus is | `apps/dusk/src/App.svelte` | Linux |
| L4-8 / C43 | future bed/wake/nap times refused | `lib.rs` (`log_set`, `nap_add`) | Linux |
| L4-9 / C45 | "Needs 3 nights" until the score exists | `StatsGrid.svelte` | Linux |
| L12 | `\p{M}` in the #tag pattern (Bangla) | `apps/hisab/src/lib/fmt.ts` | OPPO |
| L13 | strict quartile buckets, biggest day darkest | `apps/hisab/src/charts/Heatmap.svelte` | Linux |
| L14 / P10 | net worth chart: 0 line labelled, negative min labelled | `apps/hisab/src/charts/Trend.svelte` | both |
| L16 | CSV export UTF-8 BOM; export sheet wording | `export.rs`, `ExportSheet.svelte` | Windows Excel |
| P9 | Insights amounts nowrap + smaller | `Insights.svelte` | OPPO |
| P12 | 2 decimals after 10 whole digits | `AddPanel.svelte` | OPPO |
| C94 | at start, unused seeded defaults (acct-cash, cat-*) with a same-name twin from an older device are removed; test. C95: only when never edited (one version), an edited default stays; test | `apps/hisab/src-tauri/src/{model,lib}.rs` | two devices |
| C92 | Insights stat values: extra font steps + overflow hidden/ellipsis | `Insights.svelte` | OPPO |
| C93 | notification-blocked hints re-checked when the app comes back (Hisab, Chrono, Dusk; Agenda shows a toast at the time) | Hisab/Chrono `Settings.svelte`, Dusk `state.svelte.ts` | OPPO |
| P38 | streak names, notes and review rows wrap instead of truncating; today's square outlined on every streak | `StreakCard.svelte`, `ReviewPage.svelte` | OPPO |
| P3 retest FAIL | root cause: release builds use `optimization { enable = true }` (R8 + resource shrinking), which drops drawables nothing references; the plugin looks the icon up by name at run time (getIdentifier), so ic_stat_agenda / ic_stat_dusk were stripped (the APK's .so does contain "ic_stat_agenda"). Fixed by `res/raw/selfkit_keep.xml` (`tools:keep`, b5f0443, in a9) | `apps/{agenda,hisab,dusk}/…/res/raw/selfkit_keep.xml` | OPPO (a9 APK) |
| P37 | amount font shrinks until it fits the row (measured), not only by length — regression from P12 | `AddPanel.svelte` | OPPO |
| L3-12 / C83 | goals get `created` (day); Today/report/alerts skip days before it; website targets normalised on save; excluded subdomains already dropped thanks to the L3-10 norm_domain fix | `apps/chrono/src-tauri/src/{settings,stats,alerts}.rs`, `Settings.svelte`, `api.ts` | Linux |
| L3-11 / C84 | analysed on hunter 3's chrono.db (copy): device keys match (not the cause); 9.0 of 24.9 website minutes lie outside any browser-app interval = the L3-1/L3-6 over-count (extension kept the session while another app was in front). Categories swap browser-app time for website time per device, the screen total is a union, so that over-count makes them disagree. Fixed at the source by C52 + browser_foreground (66d9a8a); no change to the totals logic. Retest after a8 | — | Linux |
| P35 / C81 | note blurs when the keyboard closes (visualViewport grows), pad comes back | `AddPanel.svelte` | OPPO |
| P36 / C82 | per-row fallback to unambiguous date formats; row errors wrap; test | `csvimport.rs`, `ImportSheet.svelte` | OPPO |
| OPPO pre-check: Dusk table mirror (medium) | `/table` is paged (`offset`/`limit`, 1000 rows, `count` column); the mirror joins the pages and replaces the copy once (INSERT OR REPLACE); failures logged and returned as `table_error`, provider errors no longer look like "older app"; older providers (no `count`) still work | `selfkit-appsync/src/android.rs`, `SelfkitDataProvider.kt`, `SelfkitMirror.kt` | OPPO: Reflect sleep tile after a Dusk pass |
| OPPO pre-check: Chrono battery-tip listener leak (low) | Settings' visibilitychange listener lives in an `$effect` with cleanup (Chrono; same C93 leak in Hisab Settings) | `apps/chrono/src/screens/Settings.svelte`, `apps/hisab/src/components/Settings.svelte` | — |
| OPPO pre-check: B5 fingerprint error text | a fingerprint error is shown until the next key press or the next fingerprint try; cancel leaves no text | `ui/src/lock/LockGate.svelte` | OPPO: cancel / fail fingerprint, then type |
| L2-26 | "Use XYZ" only for real ISO 4217 codes (else "No currency “XYZ”"); search focused on desktop | `CurrencySheet.svelte` | Linux |
| L2-27 (medium) | "Switch" sets `explicit_currency` like "Keep", so it is never offered again; test `switch_is_never_offered_again` | `currency.rs` | Linux: USD→BDT Switch, add BDT entries, back to USD → no offer |
| L2-28 | New loan preselects the Loans tab it came from | `Loans.svelte`, `LoanSheet.svelte`, `state.svelte.ts`, `App.svelte` | Linux |
| L2-29 | Hisab-format unknown `type` is an error row; test | `csvimport.rs` | Linux |
| L2-30 (medium) | after Save, focus leaves the note too, so the next digits go to the amount | `AddPanel.svelte` | Linux |
| L2-31 | amount fit also measures where the text really ends (WebKitGTK scrollWidth missed it) and refits on resize | `AddPanel.svelte` | Linux 1180×760, 9999999999.99 |
| L2-4 (retest) | WebKitGTK datetime-edit box made full width so Date/Time sit right | `apps/hisab/src/app.css` | Linux |
| L2-18 (retest) | "No devices seen" hint on a PC: "Your other devices need Selfkit open (or the agent running)…" | `ui/src/sync/SyncSettings.svelte` | Linux |
| Hisab capture hint wrap (a8 retest) | hint kept on one line (truncate); compact popup uses the shorter "Enter saves · Delete clears" | `AddPanel.svelte` | Linux capture popup |
| Agenda L2 (retest, real cause) | list-row buttons: no outline for mouse focus, keyboard ring drawn inside (`outline-offset: -2px`) so the clipped card can't cut it into a left/bottom line; same for Hisab/Dusk `.hl` rows and Chrono `button.row` | `apps/{agenda,hisab,dusk,chrono}/src/app.css` | Linux: click a task, close it, Tab through |
| Lock "Turn off app lock" PIN not focused (desktop) | input focused on mount and again a frame later (`focusSoon`) instead of `autofocus` | `ui/src/lock/LockSettings.svelte` | Linux |
| L29 (retest) | 45–55 % reads "about half" | `apps/reflect/src-tauri/src/model.rs`, README | Linux |
| L32 | Spent tile with unbudgeted spending says "$3 of today's $17 budget" / "… over today's budget (budgeted categories)" | `apps/reflect/src-tauri/src/model.rs`, `stats.md` | Linux |
| R-3 | not an app bug: Hisab has used fixed ids `rec-<item>-<date>` since C18 (8dba09f, test `generates_due_items_once`); the long-run sim's `hisab_open` writes its own recurring transactions with `None` (random) ids — sim to use the app's id | — | longrun (after sim fix) |
| R-4 | field merge combines maps key by key (`union_objects`), newer value per shared key; test `maps_merge_key_by_key` | `selfkit-core/src/store.rs` | longrun |
| R-5 | "filled beats empty" only with no shared history; else the newer clock wins, even when empty; test `emptied_field_with_shared_history_newer_wins` | `selfkit-core/src/store.rs` | longrun |
| a12 CI: LAN echo test (S-4 vs C85) | `Pull.restore` (puller holds none of its own records) replaces `since == 0` as the "give my own back" signal | `selfkit-core/src/lan/session.rs` | ci + sync-e2e |
| C96 | keychain absence from the keyring error kind (Linux `PlatformFailure` → `KEYCHAIN_UNAVAILABLE` tag) plus stable D-Bus names, no English prose; test. Agent still reads only the keychain — follow-up for the lead | `selfkit-core/src/{keychain,error}.rs`, `selfkit-appsync/src/secrets.rs` | Linux bare i3 |
| C97 | `LockView.seq` taken under the lock mutex; the lock screen keeps the reply with the highest seq (was: call order) | `selfkit-appsync/src/lock_cmds.rs`, `ui/src/lock/{api.svelte.ts,LockGate.svelte}` | OPPO: unlock + quick app switch |
| C103 / C104 | covered by L2-30 (note blurred after save) and L2-31 (text end measured, now 4 px slack for the overhang) | `AddPanel.svelte` | Linux |
| R-6 | passphrase change publishes keys.json at once when a server is set up (`publish_keyfile`); else a `keys-unpublished` marker → `SyncStatus.keys_unpublished`, Sync page line + toast say new devices need the old passphrase until the next server sync | `selfkit-appsync/src/{lib,model,tauri_cmds}.rs`, `ui/src/sync/*` | longrun + phone |
| R-2 | keys.json `changed_at`; upload only when newer than the server copy, adopt a newer server copy; LAN-only limit documented | `selfkit-core/src/keys.rs`, `selfkit-appsync/src/server.rs` | longrun sim |
| R-1 (critical) | server primary key (app, id) via migration 2; push/update/fetch filter by app; lost rows re-inserted; tests same_id_in_two_apps_stays_apart + ignored pg_same_id_two_apps (migrate twice); S3 `blobs/<uuid>` checked, no collision; DECISIONS entry | `selfkit-core/src/sync/{pg,mod,memory}.rs` | sync-e2e + longrun |
| S-6 | one-shot LAN pass beacons every 700 ms and connects to a peer as soon as its beacon arrives; agent device name prefers the name set on the Sync page | `selfkit-appsync/src/lan.rs`, `selfkit-agent/src/sync_loop.rs` | OPPO ↔ Linux without agent |
| S-5 / C80 / C86 | see S-5 above | — | — | Fallback only when the keychain service is absent (`keychain_absent`), never on a locked/dismissed keyring (C86, test). |
| L2-17 | covered by the no-number-pad change (d827cf7): the narrow-window panel is ~190 px shorter, the summary above stays visible; retest | — | Linux 800×600 |
| L2-19 | (a) doc corrected: WebKitGTK can't encode WebP, Linux photos are JPEG; (b) viewer padding symmetric so the photo is centred | `PhotoViewer.svelte`, README | Linux |
| L4-20 | pending tab opened after Discard | `apps/dusk/src/App.svelte` | Linux |
| L4-22 | RangeChart axis stretches to the data (ticks every 3 h, 12h labels) | `RangeChart.svelte` | Linux with phone data |
| L2-16 | History search matches amounts typed with separators/currency sign; test | `stats.rs` | Linux |
| L2-14 | export falls back to ~/Downloads when xdg-user-dirs is missing | `apps/hisab/src-tauri/src/lib.rs` | Linux i3 |
| L2-15 | CSV import reads exported splits back ("Food 60.00 + Bills 40.00"); test | `csvimport.rs` | — |
| S-6 | one-shot LAN pass beacons every 700 ms and connects to a peer as soon as its beacon arrives; agent device name prefers the name set on the Sync page | `selfkit-appsync/src/lan.rs`, `selfkit-agent/src/sync_loop.rs` | OPPO ↔ Linux without agent |
| S-5 / C80 / C86 | sync pass: unreadable secure storage = no server (LAN still runs); desktop secrets fall back to a 0600 file in the data folder while no keychain works (`KeychainOrFile`, test), decision in DECISIONS + security.md | `selfkit-appsync/src/{lib,secrets,tauri_cmds}.rs` | Linux i3 without keyring | Fallback only when the keychain service is absent (`keychain_absent`), never on a locked/dismissed keyring (C86, test). |
| P14 | Low (corrected by the OPPO session: no 5 s stall, that was Android's >25 ms overflow bucket). Heaviest frames (85–102 ms GPU) are full repaints of phone Home (Insights → Back, return from the CSV picker). No backdrop blur in Hisab; the candidate is the large soft shadow on the fixed input panel (`shadow-[0_-6px_24px_…]` in Home.svelte). Not changed: it alters the approved look — a smaller shadow or a 1 px top border needs the user's OK (screenshots) | — | OPPO |
| C87 | extension: notInFront cleared by focus/tab events and by a null reply; test |  `extension/background.js` | Linux |
| L3-7..L3-10 | extension: popup looks only, host pause expires locally, Today skips excluded/paused; Chrono norm_domain + addExclusion strip port/www. | `extension/background.js`, `apps/chrono/src-tauri/src/settings.rs`, `Settings.svelte` | Linux Chromium/Firefox |
| L3-6 / C52 | sticky `blurred` from onFocusChanged(WINDOW_ID_NONE) + 30 s alarm; plus (lead decision) native host `browser_foreground` from the agent's tracker: false closes/holds sessions; null → Firefox idle 60 s. Tests: agent `browser_foreground_matches_the_calling_browser`, extension 3 new tests, extension tests added to ci.yml | `extension/background.js`, `extension/test`, `selfkit-agent/src/native_host.rs`, `.github/workflows/ci.yml` | Firefox + Chromium Linux |
| C79 | extension `excluded()` normalises stored entries | `extension/background.js` | — |
| P13 | loan pill text shared (`loanPill`), reminder time in the locale clock (`clockText`); the native date picker look is the system's (not changed) | `lib/fmt.ts`, `Loans.svelte`, `LoanSheet.svelte` | OPPO |
| L15 | decision: PDF stays Latin-only (Bangla needs font + shaping); export sheet note, README, DECISIONS | `ExportSheet.svelte`, `export.rs`, docs | — |
| S-3 | "Sync this app" subtitle says "only when you tap Sync now" when Automatic is off | `ui/src/sync/SyncSettings.svelte` | all apps |
| S-4 + C85 | LAN serve skips versions written by the asking peer unless its `Pull` says `restore` (it holds none of its own records: wiped database, same device id); was `since > 0`, which failed when a peer's first pull of an app found nothing (a12 CI); tests for both | `selfkit-core/src/lan/{session,mod}.rs` | OPPO ↔ Linux |
| P15 / C67 | documented limit (README + App changes hint) + Chrono Settings → This phone battery tip (reuses the Sync bridge, only when not exempt); daily-total reconcile planned post-release | `docs`, `AppChanges.svelte`, `apps/chrono/src/screens/Settings.svelte` | OPPO |
| C66 (Agenda, Dusk) | Agenda toast when a reminder can't show; Dusk wind-down line says notifications are off | `apps/agenda/src/lib/state.svelte.ts`, `apps/dusk/src/lib/state.svelte.ts`, `SettingsPage.svelte` | OPPO |
| S-1 / C72 | "Here" pill only while sync + LAN on and last pass OK | `ui/src/sync/SyncSettings.svelte` | OPPO ↔ Linux |
| S-2 / C73 | partly: "no Selfkit PC found on this network" wording; pending for LAN-only not possible with the current dirty flag (documented) | `selfkit-appsync/src/lib.rs` | OPPO ↔ Linux |
| L29–L31 | Reflect: share words up to "most", "No X data yet" for installed apps + no badge without data, Dusk since = first night with data | `apps/reflect/src-tauri/src/{model,lib}.rs`, `ConnCard.svelte` | Linux |
| user 2026-11-21 | Hisab: no number pad on computers; outlined amount field with caret + hint; 8/6 recent entries; capture popup 420×390 | `AddPanel.svelte`, `Home.svelte`, `Capture.svelte`, `src-tauri/src/lib.rs`, DECISIONS | Linux + Windows |
| L3-4 / C55 | Windows installer test now does a real native-messaging round trip (status message → ok) besides the existing registry/manifest checks | `installer/windows/test-installers.ps1` | windows.yml |
| L3-3 / C54 | extension shipped with the agent (.deb /usr/share/selfkit-agent/extension, tarball extension/, Windows $INSTDIR\extension); How to add names the real paths; package test checks it | `installer/linux/{build-agent-packages,test-packages}.sh`, `installer/windows/agent.nsi`, `apps/chrono/src/screens/Sources.svelte` | linux.yml + windows.yml |
| L3-1 / C52 | extension closes the session on onFocusChanged(WINDOW_ID_NONE) | `extension/background.js` | Linux Chromium |
| L3-2 / C53 | native host reply carries `idle_minutes`; extension applies it with setIdleInterval | `selfkit-agent/src/{chrono_settings,native_host}.rs`, `extension/background.js` | Linux |
| P17–P20 | Chrono: average window named, short change text (+minutes for big jumps), last use 23:59 past midnight, "N sources this week" | `screens/Today.svelte`, `screens/Trends.svelte`, `App.svelte` | OPPO |
| P32 | Reflect tile label wraps instead of "Screen t…" | `apps/reflect/src/components/Tile.svelte` | OPPO |
| P33 | Tasks tile counts open tasks from earlier days ("3 overdue") | `apps/reflect/src-tauri/src/model.rs` | OPPO |
| P34 | in-progress review averages leave today out | `model.rs` (`review`) | OPPO |
| P27 | partly: nap row in Notes wraps instead of "3…". The missing nap part on the highlighted bar wasn't reproducible from code (NightBars draws `nap_min` on every bar); needs the night's data | `NightPage.svelte` | OPPO |
| P29 | not a bug in code: "of N nights" counts the last 7 nights that have a bedtime (5 of 7 had one); consistency mixes bed and wake spread by design (estimation.md). Wording left as is | — | — |
| P31 | Adjust: "Estimate …" and labels wrap instead of running under −15 | `Adjust.svelte` | OPPO 12h |
| L4-16..L4-19, P28, P30 | Dusk: select on click, averages = nights with main sleep, wider goal, shortcut validated + registration error shown, "< 1 min" nowrap, Settings scroll to top after render | `Adjust.svelte`, `NightPage.svelte`, `SettingsPage.svelte`, `App.svelte`, `lib/state.svelte.ts`, `src-tauri/src/lib.rs` | Linux + OPPO |
| C51 | documented as a known Linux limitation (lead decision) | `docs/platforms/linux.md` | — |
| L12 (all apps) | checked: Hisab's `splitNoteTags` is the only #tag parser in the apps; Agenda/Hisab tag cleaning in Rust keeps any characters | — | — |
| L25 | Chrono: recover.rs (copy of Dusk's) at startup for chrono.db + settings.db, `startup_notice` toast | `apps/chrono/src-tauri/src/{recover,lib}.rs`, `src/lib/{api,state.svelte}.ts` | Linux (damage the DB) |
| P16, P21, P22 | Chrono: See all → Trends Day of that day; Today tab → today; goals Add/Edit → Settings goals section (+ new form when none) | `apps/chrono/src/App.svelte`, `screens/Trends.svelte`, `screens/Settings.svelte`, `lib/state.svelte.ts` | OPPO |
| L3-5 / C56 | Chrono rail says "Not recording" + hint when no device reported in 7 days | `apps/chrono/src/App.svelte` | Linux fresh |
| P24 | Facebook Lite / Telegram variants default to Social. "Telegram = Entertainment" on the OPPO is a stored user choice: the synced chrono_settings.categories has {"Telegram": "entertainment"}, and the Settings → Categories UI keys overrides by app name (Settings.svelte `n.categories[name]`), no default ever mapped Telegram to entertainment. Kept (not a bug); change it in Settings → Categories | `categories.rs` | — |
| P11 / P23 | Hisab: loan save toast + Settings say Android blocks notifications; Chrono: Alerts/Weekly report lines say so | `LoanSheet.svelte`, Hisab + Chrono `Settings.svelte` | OPPO (Don't allow) |
| L4-14 / C62 | time sheet focuses the dial whenever there is a keyboard (not the Android app), not only at ≥ 900 px | `TimeSheet.svelte` | Linux narrow window |
| L4-15 / C63 | note counters "n / 500" from 400 chars | `Adjust.svelte` | Linux |
| P25 | Add nap: end before start shows "Woke up must be after you fell asleep" (no wrapped 23h 45m) | `apps/dusk/src/components/Adjust.svelte` | OPPO |
| P26 | covered by B4 (mirrors on the phone) + L4-10 (neutral text) | — | OPPO |
| C28 | `install-service` on Windows writes HKCU Run "Selfkit agent" (installer's value + launcher), drops the logon task | `selfkit-agent/src/install.rs` | Windows (untested here) |
| C29 | Agenda running = comm any case or exe name agenda/agenda.AppImage/agenda_* | `selfkit-agent/src/reminders.rs` | Linux .deb/AppImage |
| C23 | Chrono and Reflect: single-instance plugin on desktop (Cargo.lock edited by hand: two dependency lines) | `apps/{chrono,reflect}/src-tauri/{Cargo.toml,src/lib.rs}`, `Cargo.lock` | Windows/Linux double launch |
| L4-12 / C50 | Dusk dark `--seg-on` lighter than the track. C51 (native <select> list follows the GTK theme, white in dark mode) not fixed: needs an in-page listbox or GTK_THEME at start — lead decision | `apps/dusk/src/app.css` | Linux dark |
| L4-13 / C57 | LAN + Automatic switches off and disabled while sync is off | `ui/src/sync/SyncSettings.svelte` | all apps |
| L4-11 / C47 | Trends: axis ticks in 12h ("9 pm"), weekly rows "Week of 16 Nov", chart says "last 30 nights" when the span is longer | `RangeChart.svelte`, `TrendsPage.svelte`, `lib/fmt.ts` | Linux 12h |
| L4-10 / C46 | Connections: neutral "wasn't found on this device" text; desktop without Chrono marks the late-screen card unavailable | `apps/dusk/src-tauri/src/{model,lib}.rs`, `ConnectionsPage.svelte` | Linux |
| L2-7 / C48 | focus ring inset inside horizontal scrollers; clicked tile blurred after Save | `apps/hisab/src/app.css`, `AddPanel.svelte` | Linux |
| L2-10 / C59 | `OptionalDate` component: empty date shows "None"/"Never"/"Any" (native text hidden) + clear button; loan due, goal deadline, recurring end, History range | `apps/hisab/src/components/OptionalDate.svelte` + 4 users | Linux + OPPO |
| L2-9 / C58 | Save toast and rows use `catLabel` ("Food + Bills" for splits) | `apps/hisab/src/lib/state.svelte.ts`, `AddPanel.svelte`, `TxRow.svelte` | Linux |
| L2-12 / C61 | Hisab and Reflect (Today tile, budget streak, reviews): budget remaining and the home budget bar count only spending in budgeted categories (`budget_spent`) | `apps/hisab/src-tauri/src/stats.rs`, `Summary.svelte`, `api.ts`, `apps/reflect/src-tauri/src/{sources,model}.rs` | Linux |
| L2-11 / C60 | goal progress clamped to 0–100 %; goal "Take out" can't exceed what is saved (Rust normalize + sheet check) | `apps/hisab/src-tauri/src/model.rs`, `GoalSheet.svelte` | Linux |

## Final UI fixes (2026-11-30, branch claude/final-fix-ui-978464, not built or run locally — CI checks)
| Bug | Fix | Files | Verify on |
|---|---|---|---|
| L3-13 | "not in front" cleared by any reply without a boolean `browser_foreground` and by a failed delivery | `extension/background.js` | Firefox + agent stopped |
| L3-14 | popup port; WINDOW_ID_NONE acted on after 400 ms, ignored while the popup is open, undone if the popup connects just after; card shows the site ("Tracking starts in a moment") | `extension/background.js`, `popup.js` | Chromium, open popup |
| L3-15 | native host matches whole app ids (+ `-channel`, flatpak ids), not substrings ("chrono" ≠ Chrome) | `selfkit-agent/src/native_host.rs` | cargo test native_host |
| L3-12b | `settings_save` stamps `created` for new goal ids from the backend's logical today | `apps/chrono/src-tauri/src/lib.rs` | Chrono goal added after midnight |
| C108 | release.yml: unsigned → `*-unsigned.apk` + summary/notes warning, no failure; `--ks-pass env:`; optional `ANDROID_CERT_SHA256` | `.github/workflows/release.yml`, `docs/release.md` | release dry run |
| C109 | `selfkit-appsync/build.rs` rerun-if-env-changed; `tests/release_guard.rs` run before release builds | workflows android/linux/windows | release dry run |
| C110 | `*_DEMO` hooks return nothing in release builds | `apps/*/src-tauri/src/lib.rs` | — |
| L1-real-1 | Dusk: before 05:00, "Dusk open" alone doesn't end a night → ongoing; ongoing nights' cache rows removed | `apps/dusk/src-tauri/src/{model,data}.rs` | cargo test dusk |
| L1-real-2 | Focus % = Work+Study ÷ all screen time | `apps/chrono/src-tauri/src/categories.rs` | cargo test chrono |
| L2-32 / L2-33 | History: 200 rows at a time (+ on scroll / Show more); search says it's limited to the period, "Search all dates" | `apps/hisab/src/components/History.svelte` | 5k-entry import |
| C111 / C112 / L2-36 | ISO currency list in Rust (save + CSV row error); hand-mapped unknown type = error row; PDF hint without "(L15)" | `apps/hisab/src-tauri/src/{model,csvimport}.rs`, `ExportSheet.svelte` | cargo test hisab |
| L2-34 / L1-real-7 | "Importing N entries…", "Undoing…"; daily average from the first entry day | `ImportSheet.svelte`, `stats.rs`, `Insights.svelte` | Linux |
| C118 | conflict screen `format` prop; Agenda severity/reminder/repeat/dates in words | `ui/src/sync/Conflicts.svelte`, `apps/agenda/src/components/SyncPage.svelte` | Agenda conflict |
| L1-real-5 | bed/wake axis grows to the next 3-hour line after 11:00 | `apps/dusk/src/components/RangeChart.svelte` | Linux |
| rest | listed for users in `docs/KNOWN-ISSUES.md` (L1-real-3/4/6, L2-35, L2-37, L4-a11y-*) | — | — |

## Still open (not started yet, 2026-11-21 ~01:30)
C23, C28, C29, C46/L4-10, C47/L4-11, C48/L2-7, C50/C51/L4-12, L4-13, L3-1..5, L15 (Bangla in PDF needs an embedded font), P11, P13, P14 (perf), P15–P20 (Chrono), and anything logged after C51/P20/L16.

## Decisions taken (lead, 2026-11-20)
- B2 → provider-shared `dusk_nights` (not synced night records: each device has its own estimate, would conflict/duplicate).
- B4 → Dusk mirrors Agenda/Hisab like Reflect.
