# Build, test and release

Full details: `docs/release.md`, `docs/platforms/{android,linux,windows}.md`, `CLAUDE.md` "Build and test".

## CI (GitHub Actions — preferred; the laptop is low-end)
| Workflow | Runs on | What |
|---|---|---|
| `ci.yml` | push to master, `test/**` | frontend builds, `cargo test --workspace --no-fail-fast`, extension tests |
| `sync-e2e.yml` | `test/sync-*`, manual | Postgres + S3 services, sync scenarios, QA tests, real agents (kill -9, faketime), long-run simulation on `test/sync-longrun-*` |
| `android.yml` | `ci/<app>/*`, called by release | one app's APK (aarch64) |
| `linux.yml` | `test/**`, `ci/installers/**`, release | .deb + AppImage for all apps + agent, package tests |
| `windows.yml` | `test/**`, `ci/installers/**`, release | NSIS installers (per app, agent, combined Setup), installer tests, native-host round trip |
| `release.yml` | tag `v*`, `ci/installers-release/**`, manual | everything above in release mode (`SELFKIT_RELEASE=1`) → DRAFT GitHub release |

- Test a branch: push its tip to `test/sync-<name>` (gets all four test workflows). Cancel linux/windows jobs if
  only tests matter, and cancel superseded runs (20-job concurrency limit).
- One app's APK from any commit, signed locally with the laptop's debug key into `out/`:
  `CI_APK_COMMIT=<rev> dev/ci-apk.sh <app> <label>`  (needs `gh` logged in).
- `gh` CLI must be logged in (`gh auth login -h github.com`, done by the user). The public REST API works without
  login for run status: `curl -s "https://api.github.com/repos/graymatter10/selfkit-repo/actions/runs?branch=<b>"`.

## Local (only if needed)
```
source /shared/linuxelf/config/env.sh        # Android SDK/NDK/JDK
docker compose -f dev/docker-compose.yml up -d   # fake Postgres :55432 + SeaweedFS S3 :59000
cargo build -j 6 ; cargo test -j 6 ; source dev/test.env && cargo test -j 6 -- --include-ignored
cd apps/<app> && bun install && bun tauri dev
```
Build output goes to `/shared/selfkitextra/target` (`.cargo/config.toml`).

## Release procedure
1. Merge the release branch into `master`, push.
2. Tag `vX.Y.Z` on master and push the tag → `release.yml` builds everything in release mode and creates a
   DRAFT release. Release builds disable the public test key and the app-lock auto-unlock; `selfkit-appsync`'s
   `build.rs` + the `release_guard` test fail the build if that isn't true.
3. Android signing: the repo has no signing secrets on purpose — APKs come out `*-unsigned.apk`. Sign them with
   the laptop's debug key (same key as the phones' installed apps, so they upgrade in place):
   zipalign + `apksigner sign --ks $ANDROID_USER_HOME/debug.keystore --ks-pass pass:android --ks-key-alias androiddebugkey`
   (see the end of `dev/ci-apk.sh`), then upload the signed APKs to the draft and remove the unsigned ones.
4. Check the draft (assets, notes = `docs/release-notes-*.md`), then publish.
5. Phone: `adb install -r` each signed APK (never uninstall). Desktop: .deb/AppImage on Linux, Setup.exe on Windows.
