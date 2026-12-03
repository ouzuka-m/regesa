use crate::syscall::{
    dispatch,
    stack::{KERNEL_RSP, USER_RSP},
};

#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn entry() {
    core::arch::naked_asm!(
        "
        mov [rip + {user_rsp}], rsp
        mov rsp, [rip + {kernel_rsp}]

        push qword ptr [rip + {user_rsp}]
        push r11
        push rcx
        push rax
        push rdi
        push rsi
        push rdx
        push r10
        push r8
        push r9
        push rbx
        push rbp
        push r12
        push r13
        push r14
        push r15

        mov rdi, rsp
        call {dispatch}

        pop r15
        pop r14
        pop r13
        pop r12
        pop rbp
        pop rbx
        pop r9
        pop r8
        pop r10
        pop rdx
        pop rsi
        pop rdi
        pop rax
        pop rcx
        pop r11

        cli
        pop rsp
        sysretq
        ",
        user_rsp = sym USER_RSP,
        kernel_rsp = sym KERNEL_RSP,
        dispatch = sym dispatch::dispatch
    )
}
