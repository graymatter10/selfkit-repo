# Known issues (first release)

Small problems we know about and haven't fixed yet, in plain words: what you may notice and what to do. Apart from the sync items below (where a value can come back, never be lost), none of them loses or changes your data. Bug ids in brackets are for us.

## Sync between devices

- **A PC without the Selfkit agent rarely syncs with a phone over Wi-Fi.** The app on the PC and the app on the phone only look for each other while a sync is running, so both have to sync at nearly the same moment. Keep the Selfkit agent running on the PC (it is installed with the apps and listens all the time). [C116 / S-6]
- **"Changes waiting" isn't shown when you sync only over Wi-Fi.** Without a server, the Sync page doesn't count edits that haven't reached your PC yet. Press "Sync now" when you're near the PC to be sure. [S-2]
- **A removed item or tag can come back after editing the same list on two devices.** If you remove a step, tag, repayment or category mapping on one device while the other device also changes that same list before they sync, the removed entry returns. Remove it again after syncing. [union_lists / union_objects limit, C113]
- **A cleared field can come back on records edited very often while apart.** When the same record was edited more than 16 times on each of two devices before they synced (for example a daily task ticked and unticked for weeks while one phone was offline), a value you cleared on one of them (an undone completion, an emptied note) may return. Clear it again. [C113]
- **The open window may not refresh after a merge done in the background.** When the agent merges your PC edit with a phone edit automatically, the open app shows the new values after you switch screens or reopen it, not right away. Your next save still keeps both edits. [S-7 watch only reacts to other devices' versions]
- **Editing a Chrono day note on the PC while the phone changes the same note:** the version saved last wins for the note text. [Chrono notes are one text field]

## Chrono
- The weekly report compares with the week before even when that week has only a day or two of data, so your first full week can read as "6 h 47 more a day than the week before". [L1-real-3]
- Settings → Devices and sources lists old test installs with the same name ("Linux desktop", "Phone"); nothing but their usage tells them apart. [L1-real-4]
- Browser extension: with the Selfkit agent not running (or on Wayland), Firefox on Linux can keep counting a website for up to a minute after you switch to another program. [L3-6]

## Hisab
- Insights for a past month shows "Over budget" in the header but not the Budgets card, and the daily spending chart draws the budget line against all spending, not only the categories that have a budget. On Year, long amounts can cut category names in the donut legend. [L2-35]
- The PDF report's totals can differ from Insights by a few paisa when entries are in more than one currency (amounts are rounded at a different step). [L2-37]

## Reflect
- Health: when the agent has stopped, the Agent row can still say "Running", and a tracking problem shows the agent's raw error text instead of a hint. [L1-real-6]

## All apps: keyboard and contrast
- Some dialogs and sheets don't keep keyboard focus inside them, and Esc doesn't close all of them (Dusk "Discard your changes?", the app-lock PIN dialogs, Agenda Settings and the "…" menu). [L4-a11y-1, -2, -8, -9, -12]
- A few controls show no focus ring or a clipped one (Dusk Settings switch and "New day starts at", note rows; Agenda grouped rows, "Add Photo…", "Start Focus"). [L4-a11y-3, -4, -10]
- Dusk's sleep bars can't be opened from the keyboard on Trends, and exact bed/wake times of a bar are only in a hover tooltip. [L4-a11y-5]
- Small grey text in the light themes of Dusk and Agenda is a little under the recommended contrast; some desktop targets are smaller than 44 px. [L4-a11y-6, -7, -11]

## Installers
- Windows installers aren't code-signed, so SmartScreen warns on the first run ("More info → Run anyway").
