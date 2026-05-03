#!/usr/bin/env bash
# build_iso.sh — Build a GRUB2 multiboot2 bootable ISO from the kernel ELF.
#
# Usage:  bash build_iso.sh <kernel.elf> <output.iso>
#
# Requires: grub-mkrescue (grub-pc-bin + xorriso on Ubuntu)
#           objcopy (binutils)

set -euo pipefail

KERNEL_ELF="${1:-build/kernel/kernel.elf}"
OUTPUT_ISO="${2:-build/evo-os.iso}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GRUB_CFG="$REPO_ROOT/tests/iso/grub/grub.cfg"

# ── Dependency checks ─────────────────────────────────────────────────────────
for cmd in grub-mkrescue xorriso objcopy; do
    if ! command -v "$cmd" &>/dev/null; then
        echo "ERROR: '$cmd' not found."
        echo "  Ubuntu:  sudo apt-get install grub-pc-bin xorriso binutils"
        echo "  macOS:   brew install xorriso grub"
        exit 1
    fi
done

# ── Assemble ISO staging directory ───────────────────────────────────────────
STAGE=$(mktemp -d /tmp/evo-os-iso-XXXXXX)
trap "rm -rf $STAGE" EXIT

mkdir -p "$STAGE/boot/grub"

# Copy kernel ELF
cp "$KERNEL_ELF" "$STAGE/boot/kernel.elf"

# Copy GRUB config
cp "$GRUB_CFG" "$STAGE/boot/grub/grub.cfg"

# Also embed a flat binary for legacy boot fallback
objcopy -O binary "$KERNEL_ELF" "$STAGE/boot/kernel.bin" 2>/dev/null || true

# ── Create ISO ────────────────────────────────────────────────────────────────
mkdir -p "$(dirname "$OUTPUT_ISO")"

echo "[build_iso] Staging dir: $STAGE"
echo "[build_iso] Output:      $OUTPUT_ISO"

grub-mkrescue \
    --output="$OUTPUT_ISO" \
    "$STAGE" \
    -- -volid "EVO-OS" 2>&1

SIZE=$(du -h "$OUTPUT_ISO" | cut -f1)
echo "[build_iso] ISO created: $OUTPUT_ISO  ($SIZE)"

# Verify the ISO is bootable
if command -v file &>/dev/null; then
    file "$OUTPUT_ISO"
fi
