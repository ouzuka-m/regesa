use crate::syscall::frame::SyscallFrame;

#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn dispatch(frame: &mut SyscallFrame) {
    core::arch::naked_asm!("ret")
}
