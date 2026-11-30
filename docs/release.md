# Cutting a release

Everything is built in the cloud by `.github/workflows/release.yml`; nothing heavy runs on the dev machine. The result is a **draft** GitHub Release with every installer attached. Nothing is public until you press Publish.

## What it builds
- `android` ×5 (`android.yml`, one per app): release APK, arm64.
- `windows` (`windows.yml`): per-app NSIS installers, agent installer, `SelfkitSetup_<v>_x64.exe`; tested end to end ([platforms/windows.md](platforms/windows.md)). First green run 2026-11-21. The job takes ~40 min: ~15 min for the 5 app builds, ~3 min for the installer tests. makensis is the NSIS the Tauri CLI downloads, because the runner image has none.
- `linux` (`linux.yml`): per-app `.deb` + `.AppImage`, agent `.deb` + tarball; tested ([platforms/linux.md](platforms/linux.md)).
- `publish`: collects all files, signs the APKs (if the signing secrets exist), writes `SHA256SUMS.txt` and release notes (app versions table), and creates the draft.

## Steps
1. Bump versions: each app's `apps/<app>/src-tauri/tauri.conf.json` `version` (installer names use it), and `[workspace.package] version` in `Cargo.toml` for the agent. The suite version (Selfkit Setup's name, release title) comes from the tag.
2. Optional dry run first (builds and tests everything, creates no release): `installer/ci-installers.sh release`. It pushes a snapshot of the working tree to `ci/installers-release/<stamp>`, waits, downloads the files to `/shared/selfkitextra/installers/<stamp>/` and deletes the branch.
3. Commit, then tag and push: `git tag v0.2.0 && git push origin v0.2.0`. Or run it by hand: Actions → release → Run workflow (inputs: `version`, `test`, `draft`).
4. Wait for the run (~40–60 min; the jobs run in parallel). Check the draft under Releases: file list, notes, checksums.
5. Publish the draft (GitHub creates the tag on publish for hand-started runs).

## Test key off in release builds
`release.yml` passes `release: true` to the android/linux/windows workflows, which compile with `SELFKIT_RELEASE=1`: the public sync test key and test server are disabled in those builds (apps still list `sync-test-key` in their default features for test builds). The same flag turns off the app-lock test auto-open (`lock-test` feature, [components/app-lock.md](components/app-lock.md#test-builds-lock-test)). The same flag turns off the screenshot/automation env hooks (`AGENDA_DEMO`, `HISAB_DEMO`, … via `dev_hooks` — C110). Local and `dev/ci-apk.sh` builds keep the test key and the auto-open. See [security.md](security.md#test-key-test-builds-only).

Second guard (C109): `selfkit-appsync/build.rs` makes Cargo rebuild the crate whenever `SELFKIT_RELEASE` changes (so a cached test build is never reused), and each release run of android/linux/windows first runs `cargo test -p selfkit-appsync --features test-key,lock-test --test release_guard`, which fails unless the crate compiled under `SELFKIT_RELEASE=1` reports `release_build()` (the one gate for the test key, test server and lock auto-open). Not done: building releases with `--no-default-features` (untested Tauri CLI pass-through on Android; the env gate covers it).

## APK signing
The phones have the apps signed with the local debug key (`$ANDROID_USER_HOME/debug.keystore`, alias `androiddebugkey`), and Android only accepts updates signed with the same key (DECISIONS 2026-11-30: this release keeps that key). All five apps must carry the same key: the Selfkit providers use a `signature` permission, so mixed keys break the phone mirrors. To have `release.yml` sign, add three repository secrets (Settings → Secrets and variables → Actions):
- `ANDROID_KEYSTORE_B64`: `base64 -w0 <keystore>`
- `ANDROID_KEYSTORE_PASSWORD` (passed to apksigner as `env:KS_PASS`, never on the command line)
- `ANDROID_KEY_ALIAS`
- optional `ANDROID_CERT_SHA256`: the expected signer certificate (`apksigner verify --print-certs` on an installed APK, or `keytool -list -v`); the job fails if the APKs were signed with any other key.

Without them (or with only some of them) the run does **not** fail (C108): the draft carries `<app>-<v>-arm64-unsigned.apk`, the job summary and the draft notes say "Android APKs are unsigned". Sign them locally with the zipalign + apksigner steps in `dev/ci-apk.sh`, upload them as `<app>-<v>-arm64.apk`, delete the unsigned files, update `SHA256SUMS.txt` and remove the note before publishing. An unsigned APK is never given the signed name.

## Notes
- Windows installers are not code-signed, so SmartScreen warns on first run ("More info → Run anyway").
- `installer/ci-installers.sh` deletes its `ci/installers/<stamp>` branch when it ends. To keep a run's branch, push `HEAD:refs/heads/ci/installers/<name>` yourself (the trigger is the same).
- Test-only snapshots: `installer/ci-installers.sh` (Windows only; Linux builds locally with `installer/linux/build-local.sh`) and `dev/ci-apk.sh <app>` (one APK). Branches `ci/installers/**` trigger windows only, `ci/installers-release/**` the release dry run, other `ci/<app>/**` one APK.
