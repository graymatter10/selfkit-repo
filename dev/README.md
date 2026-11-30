# Local fake server

`docker compose -f dev/docker-compose.yml up -d` starts:
- **Postgres 17** on `127.0.0.1:55432` (stand-in for Neon), data in Docker volume `selfkit-dev_pgdata` (tiny; /shared is NTFS and Postgres needs chmod).
- **SeaweedFS** S3 gateway on `127.0.0.1:59000` (stand-in for Backblaze B2; MinIO images are no longer public), data in `/shared/selfkitextra/s3`, creds in `s3.json`.

Both are memory-capped (256 MB / 384 MB). Credentials in `test.env` (dev only). The S3 tests create the bucket themselves.
Stop: `docker compose -f dev/docker-compose.yml down`. To switch to real Neon/B2, set the same env vars to real values (TLS is used automatically for `sslmode=require` URLs and `https://` endpoints).

# Laptop safety scripts

Run in the background while agents work (logs and the notify queue in `/shared/selfkitextra/locks/`; recreate that folder after a cleanup):

- `thermal-guard.sh` (user rule 2026-11-21): CPU >= 70 °C for 2 min without a break pauses (SIGSTOP) all build/test work, incl. the Selfkit test apps; once it stays below 60 °C for 1 min everything resumes automatically. Nothing is killed, no power-off; short spikes are fine. Build/test processes always run at the lowest priority. Never touches the desktop, browsers, Claude or adb.
- `power-guard.sh`: on battery below 30 % saves a `wip/power-*` snapshot (pushed if online), stops builds and powers off.
- `keep-awake.sh`: every 2 min sends wake + Shift (resets the ColorOS screen timer) to every connected adb device so test phones don't sleep; never unlocks. Log `locks/keep-awake.log`.
- `disk-guard.sh` (pauses work below 3 GB free, never deletes), `temp-log.sh` (temperature log).
- Every guard event is written to `locks/notify/` so the lead reports it in the main chat.

Start: `for s in thermal-guard power-guard disk-guard temp-log keep-awake; do setsid nohup dev/$s.sh >/dev/null 2>&1 </dev/null & done`

# Idle watcher

`dev/idle-watch.sh` reports unused resources and bottlenecks every 2 min (run it under the lead's Monitor so lines reach the chat): GitHub with no workflow running for 10 min, a connected phone with no test activity for 5 min (test helpers touch `locks/phone-<serial>.last`), the laptop idle (load < 1, no build, < 65 °C) for 10 min, another session's branch (`claude/*`, `ci/installers/*`) with nothing running and no push for 20 min, runs stuck in the queue, RAM < 1.5 GB, disk < 5 GB, no phone connected. The lead answers each IDLE line by giving that resource work (tests on installed builds, cloud builds, bug hunting).
