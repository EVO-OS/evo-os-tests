//! Process scheduler tests.

use super::TestContext;
use crate::process;

pub fn run() {
    test_current_pid_nonzero();
    test_spawn_creates_process();
    test_pid_to_slot_works();
    test_list_procs_sees_spawned();
    test_signal_send_to_invalid_pid();
}

fn test_current_pid_nonzero() {
    let t = TestContext { name: "process: current_pid() returns non-zero during tests" };
    // Tests run in the shell process (pid 1+), not idle (pid 0)
    let pid = process::current_pid();
    t.assert_true(pid > 0, "expected pid > 0 in shell/test context");
}

fn test_spawn_creates_process() {
    let t = TestContext { name: "process: spawn() allocates a new PID" };
    let before = process::current_pid();
    fn dummy_entry() -> ! { loop { unsafe { core::arch::asm!("hlt") } } }
    match process::spawn("test-dummy", dummy_entry) {
        Some(new_pid) => {
            t.assert_true(new_pid > before || new_pid >= 1,
                          "spawned process has unexpected pid");
            // Mark it zombie immediately so it's cleaned up
            if let Some(slot) = process::pid_to_slot(new_pid) {
                process::exit_slot(slot, 0);
            }
        }
        None => t.assert_true(false, "spawn returned None"),
    }
}

fn test_pid_to_slot_works() {
    let t = TestContext { name: "process: pid_to_slot finds current process" };
    let pid = process::current_pid();
    t.assert_true(process::pid_to_slot(pid).is_some(),
                  "pid_to_slot returned None for current pid");
}

fn test_list_procs_sees_spawned() {
    let t = TestContext { name: "process: list_procs enumerates at least 2 processes" };
    let mut count = 0usize;
    process::list_procs(|_| count += 1);
    t.assert_true(count >= 2, "expected at least idle + shell/test process");
}

fn test_signal_send_to_invalid_pid() {
    let t = TestContext { name: "signal: send to non-existent pid is a no-op" };
    // PID 9999 doesn't exist — should not panic
    crate::signal::send(9999, crate::signal::SIGTERM);
    t.assert_true(true, "send to bad pid panicked");
}
