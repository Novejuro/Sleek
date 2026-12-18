bits 16
org 0x0000

start:
    cli

    ; Initialize the stack
    xor ax, ax
    mov ss, ax
    mov sp, 0x7C00

    call serial_init

    mov al, 'S'
    call serial_write_char

.halt:
    hlt
    jmp .halt

%include "firmware/serial.asm"

times 0xFFF0 - ($ - $$) db 0xFF

reset_vector:
    jmp near start

times 0x10000 - ($ - $$) db 0xFF