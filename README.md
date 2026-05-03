# EVO-OS Test Suite

Automated testing for the EVO-OS bare-metal Rust kernel.

## Structure

```
tests/
├── kernel/          # Kernel self-test module (compiled into the kernel)
│   ├── mod.rs       # Test runner framework
│   ├── test_vfs.rs  # VFS / filesystem tests
│   ├── test_process.rs  # Scheduler / process tests
│   ├── test_pipe.rs     # IPC pipe tests
│   ├── test_vmm.rs      # Virtual memory / heap tests
│   └── test_syscall.rs  # Syscall dispatcher tests
├── integration/     # QEMU black-box tests (check serial output)
│   ├── boot_test.sh
│   ├── vfs_test.sh
│   ├── shell_test.sh
│   └── stress_test.sh
├── scripts/
│   ├── run_tests.sh     # Run all tests; exit 0 on pass
│   ├── build_iso.sh     # Build GRUB2 bootable ISO
│   └── qemu_run.sh      # Headless QEMU helper
└── iso/
    └── grub/
        └── grub.cfg
```

## Quick start

```bash
# Build kernel + run all tests in headless QEMU
make -C .. run-tests

# Build bootable ISO
make -C .. iso
```

## CI

GitHub Actions runs on every push to `main` or `feat/*`:
- Builds the kernel (Rust nightly, NASM)
- Creates a GRUB2 bootable ISO
- Boots in headless QEMU, checks serial output for PASS/FAIL markers
- Uploads `evo-os.iso` as a workflow artifact on success
