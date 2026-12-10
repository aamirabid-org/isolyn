.section .bss
.lcomm bytes,4096
.section .text
.global _start
_start:
    xor %eax,%eax
    xor %edi,%edi
    lea bytes(%rip),%rsi
    mov $4096,%edx
    syscall
    test %rax,%rax
    jle done
    cmpb $0,bytes(%rip)
    je spin_ready
    cmpb $1,bytes(%rip)
    je check_filesystem
    cmpb $2,bytes(%rip)
    je check_worker_endpoint
    cmpb $3,bytes(%rip)
    je exhaust_memory
    cmpb $4,bytes(%rip)
    je short_exit
    cmpb $5,bytes(%rip)
    je illegal_instruction
    cmpb $6,bytes(%rip)
    je tagged_spin
    mov %rax,%rdx
    mov $1,%edi
write:
    mov $1,%eax
    syscall
    test %rax,%rax
    jle failure
    add %rax,%rsi
    sub %rax,%rdx
    jnz write
    jmp _start
spin_ready:
    mov $1,%eax
    mov $1,%edi
    lea ready(%rip),%rsi
    mov $5,%edx
    syscall
spin:
    jmp spin
check_filesystem:
    # openat(AT_FDCWD, "/etc/passwd", O_RDONLY)
    mov $257,%eax
    mov $-100,%edi
    lea host_file(%rip),%rsi
    xor %edx,%edx
    syscall
    jmp denied
check_worker_endpoint:
    cmp $7,%rax
    jne failure
    movw bytes+1(%rip),%ax
    movw %ax,endpoint+2(%rip)
    movl bytes+3(%rip),%eax
    movl %eax,endpoint+4(%rip)
    # socket(AF_INET, SOCK_STREAM, 0)
    mov $41,%eax
    mov $2,%edi
    mov $1,%esi
    xor %edx,%edx
    syscall
    test %rax,%rax
    js failure
    mov %eax,%edi
    # connect to a listener in the runtime worker's own network namespace.
    mov $42,%eax
    lea endpoint(%rip),%rsi
    mov $16,%edx
    syscall
denied:
    test %rax,%rax
    jns failure
    xor %edi,%edi
    jmp exit
exhaust_memory:
    # mmap a fixed-size anonymous region and dirty a byte in every page.
    mov $9,%eax
    xor %edi,%edi
    mov $268435456,%esi
    mov $3,%edx
    mov $34,%r10d
    mov $-1,%r8d
    xor %r9d,%r9d
    syscall
    test %rax,%rax
    js failure
    lea (%rax,%rsi),%rdx
touch_page:
    movb $1,(%rax)
    add $4096,%rax
    cmp %rdx,%rax
    jb touch_page
    # Reaching here means the workload was not stopped at its cgroup limit.
    jmp failure
short_exit:
    cmp $2,%rax
    jne failure
    mov $1,%eax
    mov $1,%edi
    lea short_out(%rip),%rsi
    mov $3,%edx
    syscall
    cmp $3,%rax
    jne failure
    mov $1,%eax
    mov $2,%edi
    lea short_err(%rip),%rsi
    mov $3,%edx
    syscall
    cmp $3,%rax
    jne failure
    movzbl bytes+1(%rip),%edi
    jmp exit
tagged_spin:
    cmp $2,%rax
    jne failure
    mov $1,%eax
    mov $1,%edi
    lea bytes+1(%rip),%rsi
    mov $1,%edx
    syscall
    cmp $1,%rax
    jne failure
    mov $1,%eax
    mov $2,%edi
    syscall
    cmp $1,%rax
    jne failure
    jmp spin
illegal_instruction:
    ud2
done:
    js failure
    xor %edi,%edi
    jmp exit
failure:
    mov $1,%edi
exit:
    mov $60,%eax
    syscall
.section .rodata
ready:
    .ascii "ready"
short_out:
    .ascii "out"
short_err:
    .ascii "err"
host_file:
    .asciz "/etc/passwd"
.section .data
endpoint:
    .byte 2,0,0,0,0,0,0,0
    .zero 8
.section .note.GNU-stack,"",@progbits
