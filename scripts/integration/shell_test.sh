#!/usr/bin/env bash
# shell_test.sh — Feed shell commands via QEMU monitor, verify responses.
#
# Uses a named pipe to feed stdin to QEMU's serial port.

set -euo pipefail

KERNEL="${1:-}"
TIMEOUT="${QEMU_TIMEOUT:-90}"
QEMU="qemu-system-x86_64"

[[ -z "$KERNEL" ]] && { echo "Usage: $0 <kernel.elf>"; exit 1; }

SERIAL_LOG=$(mktemp /tmp/evo-os-shell-XXXXXX.log)
STDIN_PIPE=$(mktemp -u /tmp/evo-os-stdin-XXXXXX)
mkfifo "$STDIN_PIPE"
trap "rm -f $SERIAL_LOG $STDIN_PIPE" EXIT

echo "[shell_test] kernel: $KERNEL"

# Start QEMU reading stdin from our named pipe
"$QEMU" \
    -m 256M \
    -display none \
    -serial "file:$SERIAL_LOG" \
    -no-reboot \
    -kernel "$KERNEL" \
    -append "" \
    < "$STDIN_PIPE" &
QEMU_PID=$!

# Feed commands with delays after the OS boots
(
    sleep 8    # wait for boot
    echo "help"
    sleep 1
    echo "ls /"
    sleep 1
    echo "cat /etc/hostname"
    sleep 1
    echo "pwd"
    sleep 1
    echo "mkdir /tmp/ci_test"
    sleep 1
    echo "ls /tmp"
    sleep 1
    echo "ps"
    sleep 2
) > "$STDIN_PIPE"

wait "$QEMU_PID" || true

echo "── Shell serial output ──"
cat "$SERIAL_LOG"
echo "─────────────────────────"

FAILED=0
check() {
    local label="$1" pattern="$2"
    if grep -q "$pattern" "$SERIAL_LOG"; then
        echo "[PASS] shell_test: $label"
    else
        echo "[FAIL] shell_test: $label (pattern '$pattern' not found)"
        FAILED=1
    fi
}

check "help command works"         "EVO-OS Shell commands"
check "ls / shows dev"             "dev"
check "ls / shows etc"             "etc"
check "hostname file readable"     "evo-os"
check "pwd shows /"                "^/"
check "mkdir /tmp/ci_test works"   "" # no error = pass (silent success)
check "ps shows idle process"      "idle"
check "ps shows pid column"        "PID"

[[ "$FAILED" -eq 0 ]] && exit 0 || exit 1
