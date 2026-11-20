# Selfkit — release notes, November 2026

Draft for the November release. Versions: Agenda 0.4.5 · Hisab 0.1.5 · Chrono 0.1.5 · Dusk 0.1.5 · Reflect 0.1.3 · Selfkit agent 0.1.0 · browser extension 0.1.0.
Sources: `git log 151f5e9..claude/batch-fixes-1655a1`, `docs/bugs-fixed.md`, `docs/DECISIONS.md`.

## In every app

**New**
- **Sync between your devices.** Each app has a Sync page in Settings. Your phone and computers sync directly over your home network, or through your own Postgres server (with S3 storage for photos) when they aren't on the same network. Everything is encrypted on your device before it leaves it. Sync is off until you turn it on.
- **Encryption you control.** You set a passphrase of at least 12 characters (a meter shows how strong it is) and get a recovery key to keep somewhere safe.
- **Changes on two devices merge by themselves.** When you edit different fields of the same item on two devices, both edits are kept. When you edit the same field, the newer edit wins. You only see the "Changed on two devices" screen when Selfkit can't decide — for example, a long note changed on both, or an item deleted on one device and edited on the other. That screen shows readable values and lets you keep either version or merge line by line.
- **App lock.** Lock any app with a PIN or a passphrase, and with your fingerprint on Android. It can lock straight away or after 1, 5 or 15 minutes away, and can hide the app's content in the app switcher. Wrong guesses make you wait a little longer each time.
- On phones, Reflect and Dusk read Agenda, Hisab and Dusk data straight from the other apps on the same phone, so their cards fill in without a computer.

**Fixed**
- The Sync page only shows a device as "Here" while sync really works. It says when no computer was found on the network, and when sync is off.
- A device that was wiped gets its data back from the other devices over the home network.
- Apps on the same server no longer overwrite each other's records when two records happen to share an id.
- A device with an old copy of the encryption key can no longer bring back an old passphrase.
- The lock screen goes back to "Enter your PIN" after a wait, keeps its layout while you set a PIN, and stays locked when Android recreates the app.
- Reminders and alerts on Android use each app's own small icon instead of a generic "i".
- When Android blocks notifications for an app, its Settings say so, instead of looking switched on.
- An Undo that fails now says so instead of disappearing.
- Counts read "1 entry", "1 time", "1 night" instead of "1 entries".
- Rows show their keyboard focus ring inside the row, and not after a mouse click.

## Agenda 0.4.5

**Fixed**
- Ticking a repeating task on two devices counts it once.
- Monthly and yearly repeats go back to their day after a short month (for example the 31st after February).
- A reminder set inside the hour skipped when clocks go forward fires an hour later instead of never.
- Reminders follow sync: a task changed on another device updates its reminder on this one.
- Done tasks always show in History and Stats.
- An unsaved new task comes back if Android closed the app.
- Long words wrap in a task's title and steps.
- Search matches only your task text, and keeps Bangla words whole.
- Re-importing an unchanged .ics export reports "unchanged".
- Settings shows the real version.
- The Starts/Ends picker opens on the right day late in the evening.
- Esc closes the "…" menu and the task form (asking before it discards changes).

## Hisab 0.1.5

**New**
- **Typing amounts on a computer.** On Linux and Windows the amount is typed; there is no on-screen number pad. Phones keep the pad.
- **CSV import.** Hisab reads its own exports and bank CSV files. It understands other date formats when there is only one way to read them, keeps repeated rows inside one file, and keeps split entries. A file with an unknown entry type is reported as an error instead of being guessed.
- CSV export opens correctly in Excel, and works on Linux desktops without a Downloads folder setting.
- The SMS import was removed.

**Fixed**
- Typing no longer stalls, and the draft is kept even if the app closes.
- Default accounts, categories and recurring entries are no longer duplicated when two devices sync. Same-name accounts from an older device are merged in.
- Only spending in categories that have a budget counts against the budget.
- Goals: progress stays between 0 and 100%, and Take out can't go below zero.
- Exchange rates are asked and shown in the natural direction ("1 USD = __ BDT").
- Big amounts shrink to fit instead of wrapping or overflowing, also in Insights and next to the chips.
- Search finds amounts typed the way they are shown.
- `#tags` in a note become tags and keep Bangla vowel signs.
- Charts: the biggest spending day is the darkest, and the net worth chart labels zero and its lowest value.
- Loans show the same status in the list and in the detail, and the reminder time in your clock format.
- Photos are centred in the viewer.
- Empty optional dates say None, Never or Any instead of today's date.

## Chrono 0.1.5

**New**
- On phones that stop background work, Settings → This phone suggests allowing Chrono to run in the background, so no time goes missing at night.

**Fixed**
- A damaged data file no longer stops Chrono from starting. It is set aside, Chrono starts fresh, and a message tells you.
- Goals and limits are not judged on days before you added them.
- The sidebar says "Not recording" when no device has sent anything recently.
- "See all" under Most used opens that day in Trends. The Today tab always goes back to today. Edit or Add on the goals card opens the goals section.
- Clearer wording: "your average over the 7 days before", short change texts ("+40% vs the day before"), and "Last use 23:59" for a session that runs past midnight.
- Facebook Lite and the Telegram variants count as Social by default.
- Website exclusions are stored the same way the browser extension reads them.
- Only one Chrono window opens on a computer.

## Dusk 0.1.5

**Fixed**
- A nap can't overlap another one, can't be in the future, and can't end before it starts. Naps are only checked against nights you logged, not against estimates.
- 12-hour clock support across Bed on time, day start, time fields and the Trends chart.
- The bed/wake chart fits late wake-ups. Averages match the stats cards.
- Connections on phones read Agenda and Hisab from the same phone.
- Esc closes the panel, Settings opens at the top, labels wrap instead of being cut, and dark mode shows the selected option.

## Reflect 0.1.3

**Fixed**
- On phones, Dusk's sleep shows up (read from Dusk on the same phone).
- Wording follows what the numbers say: 45–55% reads "about half", and the Spent tile says what the budget is compared with.
- "No Chrono data yet" instead of empty cards, and no badge before there is data.
- The Tasks tile shows overdue tasks, streak texts wrap, and today's square is outlined.
- The in-progress review's averages leave out the unfinished day.
- Only one Reflect window opens on a computer.

## Selfkit agent (computer)

**New**
- The browser extension is installed together with the agent. Chrono's "How to add" points to the real folder.
- The agent tells the browser extension which program is in front, so website time stops when you switch to another program.

**Fixed**
- On Windows the agent starts with your user account without needing administrator rights.
- Setting a passphrase in the agent requires 12 characters, like the apps.
- The agent uses the device name you chose on the Sync page.

## Browser extension (Firefox and Chrome)

**Fixed**
- Website time stops as soon as you leave the browser, and stays stopped until you come back.
- It follows Chrono's "Time away" setting.
- Opening the popup no longer splits the current visit.
- A pause set in Chrono ends at its time, even while the agent can't be reached.
- "Today in this browser" leaves out sites you chose never to track.

## Chrono — Websites and time rules (only if approved)

This part ships only if the screenshots are approved before the release; otherwise it moves to the next release.
- **Websites.** A new Websites screen ("Sites" tab on phones, "Websites" in the sidebar on computers, key S) lists every website you used today, this week or this month. Each one shows its time, category, browsers and devices. Tap a site to see its time by day and by hour, change its category, set a daily limit, or stop tracking it. Chrono still saves the site's name only (like youtube.com) — never the pages you open.
- **Time rules.** A website or app can count as a different category on certain days and hours. For example, YouTube can count as Work on weekdays from 09:00 to 17:00 and as Entertainment the rest of the time. Rules can run past midnight (22:00–02:00). They count in your totals, Focus, goals, limits and alerts, and the Timeline changes colour where a rule starts or ends. Add them from a website's page, or in Settings → Categories, where each rule is listed under its app or site.

## Known limits

- **Test builds:** builds marked as test builds sync with a built-in key that is public. Don't keep real data in them. The release installers don't have this key.
- **Reminders on OPPO/OnePlus (ColorOS):** Agenda reminders can arrive up to about 2 minutes late, because the phone groups alarms together.
- **Uninstalled apps on Android:** time in an app you uninstall before Chrono's next import (every 15 minutes, or when you open Chrono) can be missing, because Android deletes that app's usage details.
- **Lists changed on two devices:** if the same list (goals and limits, never-track lists, Chrono's time rules) is changed on two devices before they sync, an item removed on one can come back, and an older edit of an item can be replaced by the other device's copy. A fix is planned.
- **Hisab PDF in Bangla:** the PDF export prints Latin letters only. Use the CSV export for Bangla text.
- **Linux without a keyring:** on desktops without a keyring service (for example plain i3), the server password and encryption key are kept in a file in the app's data folder that only your user can read. The Sync page says when this is the case. The agent itself still needs a keyring.
- **Website time on Wayland:** the agent can't see which window is in front on Wayland. There, Firefox stops counting a site after 1 minute without keyboard or mouse input instead of when you switch programs. Without the agent running, Firefox on Linux can also count up to that long after you switch away.
- **Chrono alerts on computers** only show while Chrono is open.
- **Drop-down lists on Linux** follow your desktop's theme, not the app's.
