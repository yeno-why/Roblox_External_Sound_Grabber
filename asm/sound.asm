BITS 64

struc shared_memory
    .enabled: resb 1
    .pad0:    resb 7
    .play:    resq 1
    .state:   resd 1
    .pad1:    resd 1
    .sound:   resq 1
endstruc

data:
    push rbx

    movabs rbx, 0x1151721933

    test byte [rbx + shared_memory.enabled], 1
    jz .return

    cmp byte [rbx + shared_memory.state], 1
    jne .return

    mov dword [rbx + shared_memory.state], 2
    mov [rbx + shared_memory.sound], rcx
    mov dword [rbx + shared_memory.state], 3

.loop:
    cmp dword [rbx + shared_memory.state], 1
    jne .loop

.return:
    mov r11, [rbx + shared_memory.play]
    pop rbx
    jmp r11