#!/bin/bash
# Keep every connected adb device awake while agents test (user request 2026-11-21).
# Every INTERVAL seconds (default 120), for each device in `adb devices`:
#   KEYCODE_WAKEUP (224) — turns the screen on if it went off (no-op if on);
#   KEYCODE_SHIFT_LEFT (59) — resets the screen-off timer (ColorOS ignores WAKEUP for that).
# Shift types nothing and doesn't move focus. Never unlocks, never enters a PIN; if a
# phone is already on its lock screen it just stays lit there.
# Log: /shared/selfkitextra/locks/keep-awake.log (one line per device per hour + errors).
# usage: setsid nohup dev/keep-awake.sh >/dev/null 2>&1 &
INTERVAL=${INTERVAL:-120}
LOG=/shared/selfkitextra/locks/keep-awake.log
source /shared/linuxelf/config/env.sh >/dev/null 2>&1
command -v adb >/dev/null || { echo "adb not found" >> "$LOG"; exit 1; }
declare -A last
while :; do
  for d in $(adb devices 2>/dev/null | awk 'NR>1 && $2=="device" {print $1}'); do
    if adb -s "$d" shell input keyevent 224 59 >/dev/null 2>&1; then
      h=$(date +%Y%m%d%H)
      [ "${last[$d]}" != "$h" ] && echo "$(date '+%F %T') $d kept awake" >> "$LOG" && last[$d]=$h
    else
      echo "$(date '+%F %T') $d keyevent failed" >> "$LOG"
    fi
  done
  sleep "$INTERVAL"
done
