#!/bin/sh
# After a failed step of the emulator job (.github/workflows/e2e.yml).
#
# A failure can come from the daemon or from the emulator: adb drops the
# device when adbd restarts or the guest reboots, which closes the daemon's
# connection too. Waiting for adb to see the device again and printing how
# long the guest, adbd and the framework have been up tells these apart; the
# daemon's log and the crash buffer then say what happened on the phone.
# Never fails, so the step's own error stays the one reported.

if ! timeout 90 adb wait-for-device; then
  echo "post-mortem: adb did not see the emulator again within 90 s"
  exit 0
fi
adb shell 'echo "uptime (s): $(cut -d" " -f1 /proc/uptime)"; echo "boot completed: $(getprop sys.boot_completed)"; ps -A -o ETIME,NAME | grep -E " (adbd|system_server|com.android.providers.media.module)$"'
echo "--- daemon log (/data/local/tmp/socketsweep.log)"
adb shell cat /data/local/tmp/socketsweep.log
echo "--- crash buffer"
adb logcat -d -b crash | tail -n 200
exit 0
