use crate::syscall::{frame::SyscallFrame, handlers::sys_exit};

pub extern "C" fn dispatch(frame: &mut SyscallFrame) {
    let result = match frame.rax {
        0 => sys_exit(frame),
        _ => 1,
    };

    frame.rax = result;
}
