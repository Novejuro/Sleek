COM1 equ 0x3F8

UART_THR equ COM1 + 0
UART_IER equ COM1 + 1
UART_FCR equ COM1 + 2
UART_LCR equ COM1 + 3
UART_MCR equ COM1 + 4
UART_LSR equ COM1 + 5

UART_DLL equ COM1 + 0
UART_DLM equ COM1 + 1

serial_init:
    mov dx, UART_IER
    mov al, 0x00
    out dx, al

    ; Enable DLAB
    mov dx, UART_LCR
    mov al, 0x80
    out dx, al
    
    ; Set baud rate to 115200
    mov dx, UART_DLL
    mov al, 0x01
    out dx, al

    mov dx, UART_DLM
    mov al, 0x00
    out dx, al

    ; Disable DLAB and configure 8N1
    mov dx, UART_LCR
    mov al, 0x03
    out dx, al

    ; Enable and clear FIFO buffers
    mov dx, UART_FCR
    mov al, 0x07
    out dx, al

    ; Assert DTR and RTS
    mov dx, UART_MCR
    mov al, 0x03
    out dx, al

    ret

; Write a character from AL to COM1
serial_write_char:
    mov ah, al

.wait:
    mov dx, UART_LSR
    in al, dx
    test al, 0x20
    jz .wait

    mov dx, UART_THR
    mov al, ah
    out dx, al
    ret

; Write a null-terminated string from CS:SI
serial_write_string:
    cld

.next:
    cs lodsb
    test al, al
    jz .done

    call serial_write_char
    jmp .next

.done:
    ret