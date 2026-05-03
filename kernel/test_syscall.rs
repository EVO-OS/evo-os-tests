//! Syscall dispatcher tests — call dispatch() directly (no INT 0x80 needed).

use super::TestContext;
use crate::syscall::{syscall_dispatch, SYS_GETPID, SYS_OPEN, SYS_CLOSE,
                     SYS_READ, SYS_WRITE, SYS_MKDIR, SYS_GETCWD,
                     EBADF, EINVAL, ENOENT, ENOSYS};

pub fn run() {
    test_getpid_returns_valid_pid();
    test_open_close_roundtrip();
    test_read_null_buf_returns_einval();
    test_write_stdout_succeeds();
    test_mkdir_creates_dir();
    test_getcwd_returns_path();
    test_unknown_syscall_returns_enosys();
    test_close_bad_fd_returns_ebadf();
}

fn test_getpid_returns_valid_pid() {
    let t = TestContext { name: "syscall: SYS_GETPID returns pid > 0" };
    let pid = syscall_dispatch(SYS_GETPID, 0, 0, 0, 0, 0);
    t.assert_true(pid > 0, "SYS_GETPID returned 0 or negative");
}

fn test_open_close_roundtrip() {
    let t = TestContext { name: "syscall: SYS_OPEN /etc/hostname then SYS_CLOSE" };
    let path = b"/etc/hostname\0";
    let fd = syscall_dispatch(SYS_OPEN, path.as_ptr() as u64, 0, 0, 0, 0);
    if fd < 0 {
        t.assert_true(false, "SYS_OPEN returned error"); return;
    }
    let r = syscall_dispatch(SYS_CLOSE, fd as u64, 0, 0, 0, 0);
    t.assert_eq(r, 0, "SYS_CLOSE returned non-zero");
}

fn test_read_null_buf_returns_einval() {
    let t = TestContext { name: "syscall: SYS_READ with null buf returns EINVAL" };
    let r = syscall_dispatch(SYS_READ, 0, 0, 16, 0, 0);
    t.assert_eq(r, EINVAL, "expected EINVAL for null buffer");
}

fn test_write_stdout_succeeds() {
    let t = TestContext { name: "syscall: SYS_WRITE to stdout (fd=1) succeeds" };
    let msg = b"[test-write]\n";
    let r = syscall_dispatch(SYS_WRITE, 1, msg.as_ptr() as u64, msg.len() as u64, 0, 0);
    t.assert_true(r > 0, "SYS_WRITE to stdout returned <= 0");
}

fn test_mkdir_creates_dir() {
    let t = TestContext { name: "syscall: SYS_MKDIR /tmp/syscall_test_dir" };
    let path = b"/tmp/syscall_test_dir\0";
    let r = syscall_dispatch(SYS_MKDIR, path.as_ptr() as u64, 0o755, 0, 0, 0);
    t.assert_true(r == 0 || r == crate::syscall::EEXIST,
                  "SYS_MKDIR returned unexpected error");
}

fn test_getcwd_returns_path() {
    let t = TestContext { name: "syscall: SYS_GETCWD returns non-empty path" };
    let mut buf = [0u8; 256];
    let r = syscall_dispatch(SYS_GETCWD, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    t.assert_true(r > 0 && buf[0] == b'/', "SYS_GETCWD did not return a valid path");
}

fn test_unknown_syscall_returns_enosys() {
    let t = TestContext { name: "syscall: unknown number returns ENOSYS" };
    let r = syscall_dispatch(0xDEAD_BEEF, 0, 0, 0, 0, 0);
    t.assert_eq(r, ENOSYS, "expected ENOSYS for unknown syscall");
}

fn test_close_bad_fd_returns_ebadf() {
    let t = TestContext { name: "syscall: SYS_CLOSE on bad fd returns EBADF" };
    let r = syscall_dispatch(SYS_CLOSE, 999, 0, 0, 0, 0);
    t.assert_eq(r, EBADF, "expected EBADF for fd=999");
}
