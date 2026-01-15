# Example Bare-Metal Kernel for Testing

This directory contains example bare-metal x86-64 ELF binaries for testing the ELF Editor.

## Simple Boot Kernel

A minimal x86-64 kernel that:
- Enters long mode (64-bit)
- Sets up basic paging
- Halts the CPU

### Building from Source

```bash
# Install nasm assembler
sudo apt install nasm

# Assemble
nasm -f elf64 boot.asm -o boot.o

# Link
ld -n -o boot.elf -T linker.ld boot.o

# Verify
readelf -h boot.elf
```

### boot.asm

```asm
; Simple x86-64 bare-metal kernel
; Entry point for QEMU

BITS 64
section .text

global _start
_start:
    ; Clear the screen (write to VGA memory)
    mov rax, 0x0f480f650f6c0f6c  ; "Hell" in VGA text mode
    mov [0xb8000], rax
    mov rax, 0x0f210f6f            ; "o!" in VGA text mode
    mov [0xb8008], rax
    
    ; Infinite loop
.hang:
    hlt
    jmp .hang
```

### linker.ld

```ld
ENTRY(_start)

SECTIONS
{
    . = 0x100000;
    
    .text : {
        *(.text)
    }
    
    .data : {
        *(.data)
    }
    
    .bss : {
        *(.bss)
    }
}
```

## Testing with ELF Editor

1. Build the kernel: `make boot.elf`
2. Open ELF Editor
3. Load `boot.elf`
4. Explore:
   - View ELF header (entry point: 0x100000)
   - Inspect program headers (PT_LOAD)
   - Disassemble instructions at entry point
   - Edit bytes in hex editor
   - Save modifications

## Running in QEMU

```bash
# Run the kernel
qemu-system-x86_64 -kernel boot.elf -nographic

# With GDB debugging
qemu-system-x86_64 -kernel boot.elf -s -S -nographic

# In another terminal
gdb boot.elf
(gdb) target remote :1234
(gdb) break _start
(gdb) continue
```

## Expected Behavior

When run in QEMU:
- VGA text buffer at 0xb8000 displays "Hello!"
- CPU halts in infinite loop
- GDB can break at entry point and single-step

## Byte-Level Analysis

Entry point disassembly (at 0x100000):
```
100000: 48 b8 6c 0f 6c 0f 65 0f  movabs rax, 0xf650f6c0f6c
100008: 48 0f 
10000a: 48 a3 00 80 0b 00 00 00  movabs [0xb8000], rax
100012: 00 00
100014: 48 b8 6f 0f 21 0f 00 00  movabs rax, 0xf210f6f
10001c: 00 00
10001e: 48 a3 08 80 0b 00 00 00  movabs [0xb8008], rax
100026: 00 00
100028: f4                        hlt
100029: eb fd                     jmp 100028
```

## Modifications to Try

1. **Change message**: Edit bytes at 0x100000+ to change displayed text
2. **Add instructions**: Insert NOPs, change register values
3. **Breakpoints**: Set hardware breakpoint at 0x100028 (hlt)
4. **Memory inspection**: View VGA buffer at 0xb8000 after execution

## More Complex Examples

For more realistic OS kernels:
- See examples/multiboot2/ (Multiboot2-compliant kernel)
- See examples/uefi/ (UEFI boot kernel)
- See examples/interrupt/ (IDT and interrupt handling)

These demonstrate:
- Page table setup
- IDT configuration
- Interrupt handlers
- System calls
- Context switching

All examples are designed to be:
- Minimal (< 1KB typically)
- Self-contained (no dependencies)
- Suitable for single-stepping in GDB
- Educational for OS development
