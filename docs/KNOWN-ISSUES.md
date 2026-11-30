# Known issues (first release)

Things that are not fixed in this release, in plain words. Each line says what you may notice and what to do. Developer references in brackets.

## Sync between devices

- **A PC without the Selfkit agent rarely syncs with a phone over Wi-Fi.** The app on the PC and the app on the phone only look for each other while a sync is running, so both have to sync at nearly the same moment. Keep the Selfkit agent running on the PC (it is installed with the apps and listens all the time). [C116 / S-6]
- **"Changes waiting" isn't shown when you sync only over Wi-Fi.** Without a server, the Sync page doesn't count edits that haven't reached your PC yet. Press "Sync now" when you're near the PC to be sure. [S-2]
- **A removed item or tag can come back after editing the same list on two devices.** If you remove a step, tag, repayment or category mapping on one device while the other device also changes that same list before they sync, the removed entry returns. Remove it again after syncing. [union_lists / union_objects limit, C113]
- **A cleared field can come back on records edited very often while apart.** When the same record was edited more than 16 times on each of two devices before they synced (for example a daily task ticked and unticked for weeks while one phone was offline), a value you cleared on one of them (an undone completion, an emptied note) may return. Clear it again. [C113]
- **The open window may not refresh after a merge done in the background.** When the agent merges your PC edit with a phone edit automatically, the open app shows the new values after you switch screens or reopen it, not right away. Your next save still keeps both edits. [S-7 watch only reacts to other devices' versions]
- **Editing a Chrono day note on the PC while the phone changes the same note:** the version saved last wins for the note text. [Chrono notes are one text field]

## Conflict screen

- **Some values show as plain numbers.** For example an Agenda task's severity shows "4" / "3" instead of "High" / "Medium" when it was changed on two devices. Pick the side as usual. [S-9 / C118, if not fixed by the UI batch]
