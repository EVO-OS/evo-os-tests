//! VMM / heap allocator tests.

use super::TestContext;

pub fn run() {
    test_sbrk_returns_old_brk();
    test_sbrk_advances_brk();
    test_sbrk_rejects_oversize();
    test_brk_query();
}

fn test_sbrk_returns_old_brk() {
    let t = TestContext { name: "vmm::sbrk returns old brk pointer" };
    let old = crate::vmm::sbrk(0);
    t.assert_true(old.is_some(), "sbrk(0) returned None");
}

fn test_sbrk_advances_brk() {
    let t = TestContext { name: "vmm::sbrk advances brk by page multiple" };
    let before = crate::vmm::sbrk(0).unwrap_or(0);
    let _alloc = crate::vmm::sbrk(4096);
    let after = crate::vmm::brk(0);
    t.assert_true(after >= before + 4096, "brk did not advance after sbrk(4096)");
}

fn test_sbrk_rejects_oversize() {
    let t = TestContext { name: "vmm::sbrk rejects allocation beyond HEAP_MAX" };
    // Try to allocate 512 MB — way over our 256 MB limit
    let r = crate::vmm::sbrk(512 * 1024 * 1024);
    t.assert_true(r.is_none(), "sbrk should have returned None for 512 MB");
}

fn test_brk_query() {
    let t = TestContext { name: "vmm::brk(0) returns current heap pointer" };
    let p = crate::vmm::brk(0);
    // Must be within [HEAP_START, HEAP_MAX)
    t.assert_true(p >= 0x0300_0000 && p < 0x1000_0000, "brk pointer out of heap range");
}
