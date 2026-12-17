/*
 * 4rust linker script for PS4 executables (eboot ELF before fSELF wrapping).
 *
 * Written for 4rust from the public OELF specification. It encodes the
 * layout facts the PS4 loader and the fSELF converter rely on:
 *   - segments are 16 KiB (0x4000) aligned;
 *   - the text segment begins with the dynamic-linker path
 *     "/libexec/ld-elf.so.1", padded to 32 bytes;
 *   - the process parameter block lives in its own section,
 *     `.data.sce_process_param`, which becomes PT_SCE_PROC_PARAM.
 */
SECTIONS
{
    .text : ALIGN(0x4000) {
        __4rust_text_start = .;
        BYTE(0x2F) BYTE(0x6C) BYTE(0x69) BYTE(0x62) BYTE(0x65) BYTE(0x78) BYTE(0x65) BYTE(0x63)
        BYTE(0x2F) BYTE(0x6C) BYTE(0x64) BYTE(0x2D) BYTE(0x65) BYTE(0x6C) BYTE(0x66) BYTE(0x2E)
        BYTE(0x73) BYTE(0x6F) BYTE(0x2E) BYTE(0x31) BYTE(0x00) BYTE(0x00) BYTE(0x00) BYTE(0x00)
        QUAD(0)
        *(.text .text.*)
    }

    .rodata : ALIGN(0x10) {
        *(.rodata .rodata.*)
    }

    .eh_frame_hdr : { KEEP(*(.eh_frame_hdr)) }
    .eh_frame : { KEEP(*(.eh_frame)) }

    .data.rel.ro : ALIGN(0x4000) {
        *(.data.rel.ro .data.rel.ro.*)
    }

    .init_array : { KEEP(*(SORT_BY_INIT_PRIORITY(.init_array.*) .init_array)) }
    .dynamic : { *(.dynamic) }

    .got : ALIGN(SIZEOF(.data.rel.ro) > 0 ? 8 : 0x4000) { *(.got) }
    .got.plt : ALIGN((SIZEOF(.got) > 0 || SIZEOF(.data.rel.ro) > 0) ? 8 : 0x4000) { *(.got.plt) }

    .data.sce_process_param : ALIGN(0x4000) {
        KEEP(*(.data.sce_process_param))
    }

    .data : { *(.data .data.*) }
    .bss : { *(.bss .bss.*) *(COMMON) }

    /* The loader requires a .got.plt to exist. */
    /DISCARD/ : { QUAD(_GLOBAL_OFFSET_TABLE_) }
}
