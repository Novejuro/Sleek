bits 16
org 0x0000

start:
    hlt
    jmp start

times 0xFFF0 - ($ - $$) db 0xFF

reset_vector:
    jmp near start

times 0x10000 - ($ - $$) db 0xFF