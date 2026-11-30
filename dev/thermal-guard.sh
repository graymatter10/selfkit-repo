#!/bin/bash
# Thermal guard (user rule, 2026-11-21): if the CPU package stays at or above
# LIMIT (70 °C) for LIMIT_SECS (2 min) without a break, all build/test work is
# PAUSED (SIGSTOP — nothing is killed). When the CPU has stayed below COOL (60 °C)
# for RESUME_SECS (1 min), everything is resumed automatically (SIGCONT).
# Short spikes above 70 °C are fine. Build/test processes always run at the lowest
# priority. Only the user's build tools and Selfkit test apps are touched (rustc,
# cargo, cc, ld, bun/node/vite, java/gradle, the five apps and their WebKit/Chromium
# test processes); never the desktop, Claude, adb or system processes.
# Every pause/resume goes to the notify queue so the lead reports it in the main chat.
# usage: dev/thermal-guard.sh     (runs until killed; log: /shared/selfkitextra/locks/thermal.log)
LIMIT=${LIMIT:-70}; LIMIT_SECS=${LIMIT_SECS:-120}; COOL=${COOL:-60}; RESUME_SECS=${RESUME_SECS:-60}
LOG=/shared/selfkitextra/locks/thermal.log
Q=/shared/selfkitextra/locks/notify
zone=$(grep -l x86_pkg_temp /sys/class/thermal/thermal_zone*/type 2>/dev/null | head -1)
zone=${zone%/type}/temp
[ -r "$zone" ] || { echo "no x86_pkg_temp sensor"; exit 1; }
PAT='^(rustc|cargo|cc|cc1|cc1plus|c\+\+|ld|ld\.lld|lld|mold|clang|bun|node|vite|java|gradle|kotlin|agenda|hisab|chrono|dusk|reflect|WebKitWebProces|WebKitNetworkPr)$'
temp() { echo $(( $(cat "$zone") / 1000 )); }
pids() { ps -u "$(id -u)" -o pid=,comm= | awk -v p="$PAT" '$2 ~ p {print $1}'; }
log() { echo "$(date +%H:%M:%S) $*" >> "$LOG"; }
notify() { mkdir -p "$Q"; echo "THERMAL: $*" > "$Q/req-$(date +%s%N)-thermal"; log "$*"; }
hot_since=0; cool_since=0; paused=0
trap 'for p in $(pids); do kill -CONT "$p" 2>/dev/null; done; exit 0' INT TERM EXIT
log "thermal guard started (pause at ${LIMIT}°C for ${LIMIT_SECS}s, resume below ${COOL}°C for ${RESUME_SECS}s)"
while :; do
  t=$(temp); now=$(date +%s)
  for p in $(pids); do renice -n 19 -p "$p" >/dev/null 2>&1; done
  if [ "$paused" = 0 ]; then
    if [ "$t" -ge "$LIMIT" ]; then
      [ "$hot_since" = 0 ] && hot_since=$now
      if [ $((now - hot_since)) -ge "$LIMIT_SECS" ]; then
        paused=1; cool_since=0
        notify "${t}°C for $((now - hot_since))s: pausing all build/test work until it stays below ${COOL}°C for ${RESUME_SECS}s"
      fi
    else
      hot_since=0
    fi
  fi
  if [ "$paused" = 1 ]; then
    for p in $(pids); do kill -STOP "$p" 2>/dev/null; done   # also catches processes started meanwhile
    if [ "$t" -lt "$COOL" ]; then
      [ "$cool_since" = 0 ] && cool_since=$now
      if [ $((now - cool_since)) -ge "$RESUME_SECS" ]; then
        for p in $(pids); do kill -CONT "$p" 2>/dev/null; done
        paused=0; hot_since=0
        notify "cooled to ${t}°C: resumed all build/test work"
      fi
    else
      cool_since=0
    fi
  fi
  sleep 2
done
