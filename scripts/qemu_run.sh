#!/usr/bin/env bash
# qemu_run.sh — Boot EVO-OS in headless QEMU and capture serial output.
#
# Usage:
#   ./qemu_run.sh <kernel_elf|iso_path> [timeout_secs] [extra_qemu_flags...]
#
# Exit codes:
#   0  — sentinel TESTS_DONE found in output AND no [FAIL] lines
#   1  — test failures detected
#   2  — timeout / QEMU did not produce expected output
#   3  — QEMU binary not found

set -euo pipefail

KERNEL="${1:-}"
TIMEOUT="${2:-60}"
shift 2 || true
EXTRA_FLAGS=("$@")

QEMU="qemu-system-x86_64"
command -v "$QEMU" >/dev/null 2>&1 || { echo "ERROR: $QEMU not found"; exit 3; }

if [[ -z "$KERNEL" ]]; then
    echo "Usage: $0 <kernel.elf|evo-os.iso> [timeout] [extra_qemu_flags...]"
    exit 1
fi

SERIAL_LOG=$(mktemp /tmp/evo-os-serial-XXXXXX.log)
trap "rm -f $SERIAL_LOG" EXIT

echo "[qemu_run] kernel/iso: $KERNEL"
echo "[qemu_run] timeout:    ${TIMEOUT}s"
echo "[qemu_run] serial log: $SERIAL_LOG"

# Detect iso vs elf
if [[ "$KERNEL" == *.iso ]]; then
    BOOT_FLAGS=(-cdrom "$KERNEL" -boot d)
else
    BOOT_FLAGS=(-kernel "$KERNEL" -append "test")
fi

# Run QEMU in background
timeout "${TIMEOUT}" "$QEMU" \
    -m 256M \
    -display none \
    -serial "file:$SERIAL_LOG" \
    -no-reboot \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    "${BOOT_FLAGS[@]}" \
    "${EXTRA_FLAGS[@]}" || QEMU_EXIT=$?

# isa-debug-exit: success writes 0x10 → exit code (0x10<<1)|1 = 33
#                 failure writes 0x11 → exit code (0x11<<1)|1 = 35
QEMU_EXIT="${QEMU_EXIT:-0}"
echo "[qemu_run] QEMU exit code: $QEMU_EXIT"

# Print captured serial output
echo "──────────── Serial output ────────────"
cat "$SERIAL_LOG"
echo "────────────────────────────────────────"

# Check for the done sentinel
if ! grep -q "TESTS_DONE" "$SERIAL_LOG"; then
    echo "[qemu_run] FAIL: TESTS_DONE sentinel not found (timeout or crash)"
    exit 2
fi

# Check for failures
FAIL_COUNT=$(grep -c "\[FAIL\]" "$SERIAL_LOG" || true)
PASS_COUNT=$(grep -c "\[PASS\]" "$SERIAL_LOG" || true)

echo "[qemu_run] passed=$PASS_COUNT  failed=$FAIL_COUNT"

if [[ "$FAIL_COUNT" -gt 0 ]]; then
    echo "[qemu_run] RESULT: FAILED"
    exit 1
fi

echo "[qemu_run] RESULT: ALL PASSED"
exit 0
