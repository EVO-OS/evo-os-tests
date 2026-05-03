#!/usr/bin/env bash
# run_tests.sh — Top-level test runner.
#
# Expects the kernel ELF at build/kernel/kernel.elf (relative to repo root).
# Run from repo root:  bash tests/scripts/run_tests.sh
#
# Exit 0 → all tests passed; non-zero → failure.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
KERNEL_ELF="$REPO_ROOT/build/kernel/kernel.elf"
ISO_PATH="$REPO_ROOT/build/evo-os.iso"
SCRIPTS="$REPO_ROOT/tests/scripts"
TIMEOUT="${QEMU_TIMEOUT:-90}"

echo "============================================"
echo "  EVO-OS Test Runner"
echo "  Repo: $REPO_ROOT"
echo "============================================"

# ── 1. Build ──────────────────────────────────────────────────────────────────
echo ""
echo "[1/4] Building kernel..."
make -C "$REPO_ROOT" kernel
echo "      Done: $KERNEL_ELF"

# ── 2. Build ISO ─────────────────────────────────────────────────────────────
echo ""
echo "[2/4] Building bootable ISO..."
bash "$SCRIPTS/build_iso.sh" "$KERNEL_ELF" "$ISO_PATH"
echo "      Done: $ISO_PATH"

# ── 3. Kernel self-tests (boot with 'test' cmdline) ──────────────────────────
echo ""
echo "[3/4] Running kernel self-tests in QEMU..."
bash "$SCRIPTS/qemu_run.sh" "$KERNEL_ELF" "$TIMEOUT"
KERNEL_RESULT=$?

# ── 4. Integration tests (boot from ISO) ─────────────────────────────────────
echo ""
echo "[4/4] Running integration tests (ISO boot)..."
bash "$SCRIPTS/integration/boot_test.sh" "$ISO_PATH"
INT_RESULT=$?

# ── Summary ───────────────────────────────────────────────────────────────────
echo ""
echo "============================================"
echo "  Test Summary"
echo "============================================"

OVERALL=0
report() {
    local name="$1" result="$2"
    if [[ "$result" -eq 0 ]]; then
        echo "  [PASS] $name"
    else
        echo "  [FAIL] $name (exit $result)"
        OVERALL=1
    fi
}

report "Kernel self-tests"     "$KERNEL_RESULT"
report "Integration (ISO boot)" "$INT_RESULT"

echo "============================================"
if [[ "$OVERALL" -eq 0 ]]; then
    echo "  RESULT: ALL TESTS PASSED"
else
    echo "  RESULT: SOME TESTS FAILED"
fi
echo "============================================"
exit $OVERALL
