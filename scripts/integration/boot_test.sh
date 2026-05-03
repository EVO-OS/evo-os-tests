#!/usr/bin/env bash
# boot_test.sh — Integration test: verify the OS boots and reaches the shell.
#
# Pass: serial output contains the shell prompt "$"
# Fail: timeout, crash, or no prompt

set -euo pipefail

ISO="${1:-}"
TIMEOUT="${QEMU_TIMEOUT:-60}"
QEMU="qemu-system-x86_64"

[[ -z "$ISO" ]] && { echo "Usage: $0 <evo-os.iso>"; exit 1; }

SERIAL_LOG=$(mktemp /tmp/evo-os-boot-XXXXXX.log)
trap "rm -f $SERIAL_LOG" EXIT

echo "[boot_test] Booting from ISO: $ISO"

# Boot and wait; QEMU exits after BOOT_TIMEOUT because we add a watchdog
timeout "$TIMEOUT" "$QEMU" \
    -m 256M \
    -display none \
    -serial "file:$SERIAL_LOG" \
    -no-reboot \
    -cdrom "$ISO" \
    -boot d \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    || true

echo "── Boot serial output ──"
cat "$SERIAL_LOG"
echo "────────────────────────"

check() {
    local label="$1" pattern="$2"
    if grep -q "$pattern" "$SERIAL_LOG"; then
        echo "[PASS] boot_test: $label"
    else
        echo "[FAIL] boot_test: $label (pattern '$pattern' not found)"
        FAILED=1
    fi
}

FAILED=0
check "EVO-OS banner visible"        "EVO-OS"
check "Boot steps completed"         "\[BOOT\]"
check "VFS initialised"              "VFS"
check "Process subsystem started"    "Process"
check "Boot complete message shown"  "Boot complete"
check "Shell prompt displayed"       '\$'

[[ "$FAILED" -eq 0 ]] && exit 0 || exit 1
