use core::sync::atomic::{AtomicU64, Ordering};
use x86_64::VirtAddr;

pub static KERNEL_RSP: AtomicU64 = AtomicU64::new(0);
pub static mut USER_RSP: u64 = 0;

pub fn set_kernel_stack(top: VirtAddr) {
    KERNEL_RSP.store(top.as_u64(), Ordering::Release);
}
