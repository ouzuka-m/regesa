use x86_64::instructions::interrupts;

use crate::{scheduler, syscall::frame::SyscallFrame};

pub extern "C" fn sys_exit(_: &mut SyscallFrame) -> u64 {
    interrupts::disable();

    scheduler::retire_current();
    scheduler::schedule();

    unreachable!("sys_exit should never return");
}
