BITS 64
DEFAULT REL

section .rodata
    ro_magic: dq 0xCAFEBABEDEADC0DE

section .data
    rw_value: dq 0x1122334455667788

section .bss
    bss_buffer: resb 8192

section .text
    global _start

_start:
    and rsp, -16

    mov rax, [rel ro_magic]
    mov rbx, 0xCAFEBABEDEADC0DE
    cmp rax, rbx
    jne .fail_test_1

    mov rax, [rel rw_value]
    mov rbx, 0x1122334455667788
    cmp rax, rbx
    jne .fail_test_2

    mov qword [rel rw_value], 0xAABBCCDDEEFF0011
    mov rax, [rel rw_value]
    mov rbx, 0xAABBCCDDEEFF0011
    cmp rax, rbx
    jne .fail_test_2

    lea rdi, [rel bss_buffer]
    mov rcx, 1024
    xor rax, rax
.check_bss_loop:
    cmp [rdi], rax
    jne .fail_test_3
    add rdi, 8
    dec rcx
    jnz .check_bss_loop

    lea rdi, [rel bss_buffer]
    mov qword [rdi], 0x123456789ABCDEF0
    mov qword [rdi + 4096], 0x0FEDCBA987654321

    cmp qword [rdi], 0x123456789ABCDEF0
    jne .fail_test_3
    cmp qword [rdi + 4096], 0x0FEDCBA987654321
    jne .fail_test_3

    mov rdi, 0x1000
    mov rsi, 0x2345
    call .stack_helper
    cmp rax, 0x3345
    jne .fail_test_4

    xor rdi, rdi
    hlt
    jmp .do_exit

.fail_test_1:
    mov rdi, 1
    jmp .do_exit

.fail_test_2:
    mov rdi, 2
    jmp .do_exit

.fail_test_3:
    mov rdi, 3
    jmp .do_exit

.fail_test_4:
    mov rdi, 4

.do_exit:
    xor rax, rax
    syscall

.hang:
    hlt
    jmp .hang

.stack_helper:
    push rbp
    mov rbp, rsp
    push rbx
    mov rbx, rdi
    add rbx, rsi
    mov rax, rbx
    pop rbx
    pop rbp
    ret
