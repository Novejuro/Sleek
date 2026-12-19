ENTRY(kernel_entry)

KERNEL_BASE = 0xFFFFFFFF80000000;

SECTIONS
{
    . = KERNEL_BASE;

    .text ALIGN(4K) :
    {
        *(.text)
        *(.text.*)
    }

    .rodata ALIGN(4K):
    {
        *(.rodata .rodata.*)
    }

    .data ALIGN(4K):
    {
        *(.data .data.*)
        *(.got .got.*)
    }

    .bss ALIGN(4K) (NOLOAD):
    {
        *(.bss .bss.*)
        *(COMMON)
    }
}
