//! Kernel self-test framework.
//!
//! Activated when the multiboot2 command line contains "test".
//! Prints   "[PASS] <name>"  or  "[FAIL] <name>: <msg>"  to VGA + serial.
//! After all tests, prints "TEST RESULT: x passed, y failed" then halts.

pub mod test_vfs;
pub mod test_process;
pub mod test_pipe;
pub mod test_vmm;
pub mod test_syscall;

// ── Mini test framework ───────────────────────────────────────────────────────

static mut PASSED: usize = 0;
static mut FAILED: usize = 0;

pub struct TestContext {
    pub name: &'static str,
}

impl TestContext {
    pub fn assert_eq<T: PartialEq + core::fmt::Debug>(
        &self, got: T, expected: T, msg: &str
    ) {
        if got == expected {
            pass(self.name);
        } else {
            fail(self.name, msg);
        }
    }

    pub fn assert_true(&self, cond: bool, msg: &str) {
        if cond { pass(self.name); } else { fail(self.name, msg); }
    }

    pub fn assert_ok<T, E>(&self, r: Result<T, E>, msg: &str) {
        if r.is_ok() { pass(self.name); } else { fail(self.name, msg); }
    }

    pub fn assert_err<T, E>(&self, r: Result<T, E>, msg: &str) {
        if r.is_err() { pass(self.name); } else { fail(self.name, msg); }
    }
}

fn pass(name: &str) {
    unsafe { PASSED += 1; }
    crate::vga::print_color("[PASS] ", crate::vga::Color::LightGreen, crate::vga::Color::Black);
    crate::vga::println(name);
    serial_println(&["[PASS] ", name]);
}

fn fail(name: &str, msg: &str) {
    unsafe { FAILED += 1; }
    crate::vga::print_color("[FAIL] ", crate::vga::Color::LightRed, crate::vga::Color::Black);
    crate::vga::print(name);
    crate::vga::print(": ");
    crate::vga::println(msg);
    serial_println(&["[FAIL] ", name, ": ", msg]);
}

/// Run all kernel self-tests, then halt.
pub fn run_all() -> ! {
    crate::vga::println_color(
        "=== EVO-OS KERNEL SELF-TESTS ===",
        crate::vga::Color::Yellow, crate::vga::Color::Black,
    );
    serial_println(&["=== EVO-OS KERNEL SELF-TESTS ==="]);

    test_vmm::run();
    test_vfs::run();
    test_pipe::run();
    test_process::run();
    test_syscall::run();

    // ── Results ──────────────────────────────────────────────────────────────
    let (p, f) = unsafe { (PASSED, FAILED) };

    crate::vga::println("");
    if f == 0 {
        crate::vga::println_color(
            "TEST RESULT: ALL PASSED",
            crate::vga::Color::LightGreen, crate::vga::Color::Black,
        );
        serial_println(&["TEST RESULT: ALL PASSED"]);
    } else {
        crate::vga::println_color(
            "TEST RESULT: FAILURES",
            crate::vga::Color::LightRed, crate::vga::Color::Black,
        );
        serial_println(&["TEST RESULT: FAILURES"]);
    }

    crate::vga::print("  passed=");  crate::vga::print_u64(p as u64);
    crate::vga::print("  failed=");  crate::vga::print_u64(f as u64);
    crate::vga::println("");
    serial_println(&["TESTS_DONE"]);   // CI script looks for this sentinel

    // CI: QEMU exits via ISA debug device when it sees "QEMU_EXIT_SUCCESS/FAIL"
    if f == 0 {
        qemu_exit(0x10);   // success
    } else {
        qemu_exit(0x11);   // failure
    }
}

// ── Serial port output (COM1) ─────────────────────────────────────────────────

fn serial_write_byte(b: u8) {
    unsafe {
        // Wait for transmit-holding-register empty
        loop {
            let lsr: u8;
            core::arch::asm!("in al, dx", out("al") lsr, in("dx") 0x3F8u16 + 5, options(nomem, nostack));
            if lsr & 0x20 != 0 { break; }
        }
        core::arch::asm!("out dx, al", in("dx") 0x3F8u16, in("al") b, options(nomem, nostack));
    }
}

fn serial_println(parts: &[&str]) {
    for s in parts {
        for &b in s.as_bytes() { serial_write_byte(b); }
    }
    serial_write_byte(b'\n');
}

// ── QEMU ISA debug exit device ────────────────────────────────────────────────
// Requires: -device isa-debug-exit,iobase=0xf4,iosize=0x04 in QEMU flags.
// Exit code = (value << 1) | 1 — so 0x10 → code 33 (success), 0x11 → code 35.

fn qemu_exit(code: u32) -> ! {
    unsafe {
        core::arch::asm!(
            "out dx, eax",
            in("dx") 0xF4u16,
            in("eax") code,
            options(nomem, nostack)
        );
    }
    loop { unsafe { core::arch::asm!("hlt", options(nomem, nostack)) } }
}
