//! VFS filesystem tests.

use super::TestContext;
use crate::vfs;

pub fn run() {
    test_root_exists();
    test_etc_hostname_readable();
    test_create_and_read_file();
    test_mkdir_and_ls();
    test_unlink_file();
    test_chdir_and_cwd();
    test_open_nonexistent_returns_enoent();
    test_rmdir_nonempty_fails();
}

fn test_root_exists() {
    let t = TestContext { name: "vfs: root directory '/' exists" };
    t.assert_ok(vfs::open("/", 0), "cannot open /");
}

fn test_etc_hostname_readable() {
    let t = TestContext { name: "vfs: /etc/hostname contains 'evo-os'" };
    match vfs::open("/etc/hostname", 0) {
        Ok(fd) => {
            let mut buf = [0u8; 32];
            let n = vfs::read_fd(fd, &mut buf).unwrap_or(0);
            let _ = vfs::close(fd);
            let s = core::str::from_utf8(&buf[..n]).unwrap_or("");
            t.assert_true(s.starts_with("evo-os"), "content did not start with 'evo-os'");
        }
        Err(_) => t.assert_true(false, "/etc/hostname not found"),
    }
}

fn test_create_and_read_file() {
    let t = TestContext { name: "vfs: create, write, read back file in /tmp" };
    // Create
    if vfs::create_file_at("/tmp/test_rw.txt").is_err() {
        t.assert_true(false, "create_file_at failed"); return;
    }
    // Write
    match vfs::open("/tmp/test_rw.txt", 0) {
        Ok(fd) => {
            let data = b"hello kernel\n";
            let n = vfs::write_fd(fd, data).unwrap_or(0);
            let _ = vfs::close(fd);
            if n != data.len() {
                t.assert_true(false, "write returned wrong count"); return;
            }
            // Read back
            match vfs::open("/tmp/test_rw.txt", 0) {
                Ok(fd2) => {
                    let mut buf = [0u8; 32];
                    let r = vfs::read_fd(fd2, &mut buf).unwrap_or(0);
                    let _ = vfs::close(fd2);
                    t.assert_true(
                        &buf[..r] == b"hello kernel\n",
                        "read-back content mismatch",
                    );
                }
                Err(_) => t.assert_true(false, "re-open for read failed"),
            }
        }
        Err(_) => t.assert_true(false, "open for write failed"),
    }
}

fn test_mkdir_and_ls() {
    let t = TestContext { name: "vfs: mkdir /tmp/testdir then readdir sees it" };
    if vfs::mkdir("/tmp/testdir", 0o755).is_err() {
        t.assert_true(false, "mkdir failed"); return;
    }
    let mut found = false;
    vfs::readdir("/tmp", |name, _| {
        if name == "testdir" { found = true; }
    });
    t.assert_true(found, "newly created dir not visible in readdir");
}

fn test_unlink_file() {
    let t = TestContext { name: "vfs: unlink removes file" };
    let _ = vfs::create_file_at("/tmp/to_delete.txt");
    let _ = vfs::unlink("/tmp/to_delete.txt");
    t.assert_err(vfs::open("/tmp/to_delete.txt", 0), "file still accessible after unlink");
}

fn test_chdir_and_cwd() {
    let t = TestContext { name: "vfs: chdir updates cwd" };
    let _ = vfs::chdir("/tmp");
    t.assert_true(vfs::cwd().starts_with("/tmp"), "cwd not updated by chdir");
    let _ = vfs::chdir("/");
}

fn test_open_nonexistent_returns_enoent() {
    let t = TestContext { name: "vfs: opening missing file returns ENOENT" };
    t.assert_err(vfs::open("/tmp/no_such_file_xyz.txt", 0), "should have returned error");
}

fn test_rmdir_nonempty_fails() {
    let t = TestContext { name: "vfs: rmdir non-empty directory returns ENOTEMPTY" };
    let _ = vfs::mkdir("/tmp/nonempty", 0o755);
    let _ = vfs::create_file_at("/tmp/nonempty/child.txt");
    t.assert_err(vfs::rmdir("/tmp/nonempty"), "rmdir of non-empty dir should fail");
}
