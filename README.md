# ELF Editor

A hex-first ELF64 binary editor for x86-64 bare-metal operating system development, with deep semantic overlays, execution in QEMU, and hardware-level debugging via GDB.

## Core Philosophy

- **Hex is authoritative**: Every byte of the binary is always visible and editable
- **Semantic overlays only**: All higher-level information (ELF structure, instructions, control flow) is rendered as annotations mapped to byte ranges
- **No hidden behavior**: No automatic byte mutation or abstraction layers that obscure changes
- **Bare-metal correctness**: Optimized for OS development, not application programming

## Architecture

### Technology Stack

- **Backend**: Rust (single source of truth for binary data)
- **Frontend**: TypeScript + React (via Tauri WebView)
- **Desktop Framework**: Tauri
- **Execution**: QEMU (no Linux runtime dependency)
- **Debugging**: GDB via QEMU (MI protocol)

### Backend Modules (Rust)

#### `binary.rs`
- Manages the byte array representing the ELF binary
- Single source of truth for all binary data
- Provides byte-level read/write operations with bounds checking

#### `elf_loader.rs`
- Custom ELF parser using goblin
- Parses ELF64 headers, program headers, and section headers
- Implements bare-metal loader suitable for QEMU execution
- Extracts entry point, loadable segments, and memory layout

#### `instruction.rs`
- x86-64 instruction disassembly using iced-x86
- Live instruction decoding from hex bytes
- Tab-completion for instruction mnemonics
- Future: Assembly support via keystone-engine

#### `qemu.rs`
- QEMU subprocess management
- Configuration for machine type, memory, CPU
- Launch kernel ELF in QEMU with GDB server enabled

#### `gdb_interface.rs`
- GDB remote protocol (MI) implementation
- Hardware breakpoint support
- Single-step execution, continue/pause
- Register and memory inspection

#### `project.rs`
- Project state persistence (JSON format)
- Stores annotations, comments, breakpoints
- UI layout state management

### Frontend Components (React/TypeScript)

#### `HexEditor`
- Fully custom hex editor with byte-accurate cursor
- Inline editing with validation
- Selection and undo/redo support
- ASCII panel synchronized with hex view

#### `ElfStructurePanel`
- Displays ELF header information
- Lists program headers and section headers
- Click to navigate to offsets in hex editor

#### `DisassemblyPanel`
- Live disassembly at current offset
- Shows 20 instructions with byte representations
- Highlights invalid instructions
- Click to navigate in hex editor

#### `RegistersPanel`
- Displays x86-64 general-purpose registers
- Shows RIP and RFLAGS
- Updates live when connected to GDB

## Features

### Hex Editor
- ✅ Byte-accurate cursor and selection
- ✅ Inline hex editing with Enter/Escape
- ✅ ASCII view synchronized with hex
- ✅ Address column for navigation
- 🔄 Undo/redo at byte granularity (planned)
- 🔄 Inline comments bound to byte ranges (backend ready)

### ELF Handling
- ✅ Parse and visualize ELF64 structure
- ✅ Entry point navigation
- ✅ Program header inspection
- ✅ Section header inspection
- ✅ Custom bare-metal loader

### Instruction Assistance
- ✅ Live disassembly using iced-x86
- ✅ Instruction suggestions for tab-completion
- 🔄 Assembly preview before insertion (planned)

### Execution & Debugging
- ✅ QEMU integration framework
- ✅ GDB remote protocol implementation
- 🔄 Hardware breakpoints (backend ready)
- 🔄 Single-step execution (backend ready)
- 🔄 Register view updates (backend ready)
- 🔄 Memory viewer (planned)

### Persistence
- ✅ Project file format (JSON)
- ✅ Save/load annotations and breakpoints
- ✅ UI state persistence

## Building and Running

### Prerequisites

- Rust 1.70+ and Cargo
- Node.js 18+ and npm
- Tauri CLI dependencies (per platform)

### Development

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri:dev
```

### Production Build

```bash
# Build optimized binary
npm run tauri:build
```

The application will be available in `src-tauri/target/release/`.

## Usage

1. **Open a Binary**: Click "Open Binary" and select an ELF64 file
2. **Navigate**: Click on addresses in the ELF structure panel or disassembly
3. **Edit Bytes**: Click on a byte in hex editor, type new hex value, press Enter
4. **View Structure**: Explore program headers and sections in left panel
5. **Disassemble**: View live disassembly in right panel synchronized with cursor
6. **Save**: Click "Save Binary" to write modifications to disk

## Target Use Cases

- **Bare-metal kernel development**: Edit and debug bootloaders and OS kernels
- **Binary analysis**: Inspect and modify ELF binaries at byte level
- **Instruction-level debugging**: Step through code with full register visibility
- **ELF structure exploration**: Understand binary layout and segment loading

## Explicit Non-Goals

- ❌ No Linux syscalls or userspace assumptions
- ❌ No plugin system
- ❌ No multi-architecture support (x86-64 only)
- ❌ No source-language abstraction (C, Rust, ASM files)

## Future Enhancements

- Full GDB integration with UI controls
- QEMU output console panel
- Memory viewer with live updates
- Instruction assembly with keystone-engine
- Advanced search and pattern matching
- Breakpoint condition expressions
- Symbol table support
- Control flow graph visualization

## License

MIT

## Contributing

This is a specialized tool for bare-metal OS development. Contributions should maintain the core philosophy of transparency and hex-first editing.

