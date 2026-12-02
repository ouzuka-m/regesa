default rel
global _start

section .text
    _start:
        mov rax, 0
        mov rdi, 0

        syscall
