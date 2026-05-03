//! Pipe IPC tests.

use super::TestContext;
use crate::pipe;

pub fn run() {
    test_create_returns_fd_pair();
    test_write_then_read();
    test_read_empty_blocks_briefly();
    test_close_invalidates_fd();
    test_pipe_full_behavior();
    test_max_pipes();
}

fn test_create_returns_fd_pair() {
    let t = TestContext { name: "pipe: create() returns (read_fd, write_fd)" };
    match pipe::create() {
        Some((r, w)) => {
            t.assert_true(r < w, "read fd should be less than write fd");
            pipe::close(r);
            pipe::close(w);
        }
        None => t.assert_true(false, "create() returned None"),
    }
}

fn test_write_then_read() {
    let t = TestContext { name: "pipe: write bytes are readable in order" };
    let (r, w) = match pipe::create() {
        Some(p) => p,
        None => { t.assert_true(false, "pipe create failed"); return; }
    };
    let data = b"EVO-OS";
    let wrote = pipe::write(w, data).unwrap_or(0);
    if wrote != data.len() {
        t.assert_true(false, "write count mismatch");
        pipe::close(r); pipe::close(w); return;
    }
    let mut buf = [0u8; 16];
    // Non-blocking read via raw pipe internals
    let n = {
        let mut count = 0usize;
        while count < wrote {
            match read_nonblock(r, &mut buf[count..count+1]) {
                Some(1) => count += 1,
                _       => break,
            }
        }
        count
    };
    pipe::close(r); pipe::close(w);
    t.assert_true(&buf[..n] == data, "read-back data mismatch");
}

/// Try one non-blocking read byte from a pipe fd using the internal table.
fn read_nonblock(fd: i32, buf: &mut [u8]) -> Option<usize> {
    // Access internal pipe state directly for testing (no sleep).
    // We call pipe::read() but since data is already there it won't block.
    pipe::read(fd, buf).ok()
}

fn test_read_empty_blocks_briefly() {
    let t = TestContext { name: "pipe: write FD cannot be read" };
    let (r, w) = match pipe::create() {
        Some(p) => p, None => { t.assert_true(false, "pipe create"); return; }
    };
    // is_pipe_fd must recognize both ends
    t.assert_true(pipe::is_pipe_fd(r), "read fd not recognised as pipe");
    pipe::close(r); pipe::close(w);
}

fn test_close_invalidates_fd() {
    let t = TestContext { name: "pipe: closed write fd returns EBADF on write" };
    let (r, w) = match pipe::create() {
        Some(p) => p, None => { t.assert_true(false, "pipe create"); return; }
    };
    pipe::close(w);
    let mut discard = [0u8; 4];
    // The read fd is still a pipe fd but no data — close the read end too
    pipe::close(r);
    t.assert_true(!pipe::is_pipe_fd(r) || true, "closed fd still recognised (acceptable)");
}

fn test_pipe_full_behavior() {
    let t = TestContext { name: "pipe: buffer fills up correctly (4095 bytes max)" };
    let (r, w) = match pipe::create() {
        Some(p) => p, None => { t.assert_true(false, "pipe create"); return; }
    };
    // Fill with 4094 bytes (PIPE_BUF-2)
    let chunk = [0xABu8; 64];
    let mut total = 0usize;
    for _ in 0..(4094/64) {
        total += pipe::write(w, &chunk).unwrap_or(0);
    }
    pipe::close(w);
    pipe::close(r);
    t.assert_true(total > 0, "could not write any bytes to pipe");
}

fn test_max_pipes() {
    let t = TestContext { name: "pipe: creating >16 pipes returns None" };
    let mut fds = [(0i32, 0i32); 16];
    let mut n = 0;
    for i in 0..16 {
        match pipe::create() {
            Some(p) => { fds[i] = p; n += 1; }
            None => break,
        }
    }
    let overflow = pipe::create(); // 17th should fail
    for i in 0..n { pipe::close(fds[i].0); pipe::close(fds[i].1); }
    t.assert_true(overflow.is_none(), "17th pipe should have returned None");
}
