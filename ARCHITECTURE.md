# Architecture Documentation

## System Overview

ELF Editor is a desktop application built with Tauri that provides a hex-first interface for editing ELF64 binaries. The architecture strictly separates concerns between the Rust backend (business logic) and the TypeScript/React frontend (presentation).

## Architecture Principles

1. **Single Source of Truth**: The Rust `BinaryBuffer` owns all binary data
2. **Unidirectional Data Flow**: Frontend requests changes via Tauri commands; backend updates state
3. **Non-Destructive Overlays**: All semantic information is computed from bytes, never replacing them
4. **Explicit State Management**: All state changes are explicit and traceable

## Component Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Tauri WebView (Frontend)                 │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  HexEditor   │  │ ElfStructure │  │ Disassembly  │      │
│  │  Component   │  │    Panel     │  │    Panel     │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│         │                  │                  │              │
│         └──────────────────┴──────────────────┘              │
│                            │                                 │
│                     Tauri IPC Layer                          │
└─────────────────────────────┬───────────────────────────────┘
                              │
┌─────────────────────────────▼───────────────────────────────┐
│                   Rust Backend (src-tauri)                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │    binary    │  │  elf_loader  │  │ instruction  │      │
│  │   (buffer)   │  │   (parser)   │  │  (iced-x86)  │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │     qemu     │  │gdb_interface │  │   project    │      │
│  │  (executor)  │  │  (debugger)  │  │    (state)   │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

## Data Flow

### Loading a Binary

1. User clicks "Open Binary" in UI
2. Frontend calls `open()` dialog API
3. Frontend invokes `load_binary(path)` Tauri command
4. Backend `BinaryBuffer` reads file into memory
5. Backend returns bytes to frontend
6. Frontend invokes `parse_elf()` Tauri command
7. Backend parses ELF structure from bytes
8. Frontend receives ELF info and updates UI

### Editing a Byte

1. User clicks hex byte and types new value
2. Frontend invokes `update_byte(offset, value)` Tauri command
3. Backend `BinaryBuffer` validates and updates byte
4. Frontend updates local state
5. If offset affects ELF structure, frontend re-parses ELF

### Disassembling Code

1. Frontend detects cursor position change
2. Frontend invokes `disassemble_at(offset, count)` Tauri command
3. Backend uses iced-x86 to decode instructions from bytes
4. Backend returns instruction info as JSON
5. Frontend displays disassembly synchronized with hex view

## Module Responsibilities

### Backend Modules

#### `binary.rs`
**Responsibility**: Byte buffer management

**API**:
- `load_from_file(path)`: Load binary from disk
- `save_to_file(path)`: Save binary to disk
- `get_bytes()`: Read-only access to byte array
- `update_byte(offset, value)`: Modify single byte
- `update_bytes(offset, values)`: Modify byte range

**Invariants**:
- Bytes array is always valid
- All modifications are bounds-checked
- File path is tracked for reload

#### `elf_loader.rs`
**Responsibility**: ELF parsing and bare-metal loading

**API**:
- `parse_elf_info(bytes)`: Parse ELF structure to JSON
- `BareMetalLoader::load(bytes)`: Create loader for QEMU

**Key Types**:
- `ElfInfo`: Header + program headers + section headers
- `LoadSegment`: Virtual address + data + memory size

**Invariants**:
- Parsing never modifies bytes
- All offsets are validated against byte array
- Entry point is always extracted

#### `instruction.rs`
**Responsibility**: x86-64 instruction encoding/decoding

**API**:
- `disassemble_bytes(bytes, offset, count)`: Decode instructions
- `assemble_instruction(mnemonic)`: Encode instruction (placeholder)
- `get_instruction_suggestions(prefix)`: Tab-completion

**Dependencies**: iced-x86 for reliable x86-64 decoding

**Invariants**:
- Disassembly never modifies bytes
- Invalid instructions are marked but still returned
- Instruction lengths are accurate

#### `qemu.rs`
**Responsibility**: QEMU process management

**API**:
- `QemuInstance::launch(kernel_path)`: Start QEMU
- `QemuInstance::stop()`: Kill QEMU
- `QemuInstance::is_running()`: Check status

**Configuration**:
- Machine type (default: "pc")
- Memory size (default: 128MB)
- CPU model (default: "qemu64")
- GDB server (default: enabled on port 1234)

#### `gdb_interface.rs`
**Responsibility**: GDB remote protocol communication

**API**:
- `connect()`: TCP connection to GDB server
- `continue_execution()`: Resume execution
- `step()`: Single-step instruction
- `set_breakpoint(addr)`: Hardware breakpoint
- `read_registers()`: Get GPR values
- `read_memory(addr, len)`: Read memory

**Protocol**: GDB remote serial protocol over TCP

#### `project.rs`
**Responsibility**: Project state persistence

**Data Model**:
- Binary path
- Comments (offset, length, text)
- Breakpoints (set of offsets)
- UI state (window size, scroll position)

**Format**: JSON for transparency and editability

### Frontend Components

#### `App.tsx`
**Responsibility**: Application orchestration

- Manages binary data state
- Coordinates panel communication
- Handles file operations
- Dispatches Tauri commands

#### `HexEditor.tsx`
**Responsibility**: Byte-level editing interface

**Features**:
- 16 bytes per row display
- Address, hex, and ASCII columns
- Inline editing with validation
- Selection highlighting
- Synchronized scrolling

**State**:
- Current editing offset
- Edit value buffer
- Scroll position

#### `ElfStructurePanel.tsx`
**Responsibility**: ELF structure visualization

**Displays**:
- Entry point (clickable)
- Program headers with offsets
- Section headers with offsets
- Architecture and bit width

**Interactions**: Click navigates to offset in hex editor

#### `DisassemblyPanel.tsx`
**Responsibility**: Instruction visualization

**Displays**:
- Address column
- Byte representation
- Instruction mnemonic
- Validity indicator

**Updates**: Live on cursor position change

#### `RegistersPanel.tsx`
**Responsibility**: CPU register display

**Displays**: All x86-64 GPRs, RIP, RFLAGS

**Updates**: On GDB connection and step events

## Communication Patterns

### Tauri Commands (Frontend → Backend)

All Tauri commands follow this pattern:

```typescript
const result = await invoke<ReturnType>("command_name", { param: value });
```

Commands are defined in `main.rs` with the `#[tauri::command]` attribute.

### State Management

**Backend State**:
- `Mutex<BinaryBuffer>`: Shared binary data
- `Mutex<ProjectState>`: Shared project metadata

**Frontend State**:
- React `useState` for local component state
- Binary data cached in `App.tsx` to reduce IPC

### Error Handling

**Backend**: Returns `Result<T, String>` from all Tauri commands

**Frontend**: Try-catch around all `invoke()` calls with user-facing alerts

## Performance Considerations

1. **Lazy Disassembly**: Only disassemble visible instructions (20 at a time)
2. **Cached ELF Info**: Parse once on load, re-parse only on header modifications
3. **Minimal Data Transfer**: Send only necessary bytes over IPC
4. **Efficient Rendering**: Virtual scrolling for large binaries (future)

## Security Considerations

1. **Bounds Checking**: All byte accesses are bounds-checked in Rust
2. **No Arbitrary Code Execution**: No eval() or dynamic code generation
3. **File System Access**: Limited to user-selected files via Tauri dialog API
4. **Process Isolation**: QEMU runs as separate process with limited privileges

## Extension Points

Future extensions should follow these patterns:

1. **New Tauri Command**: Add to `main.rs`, implement in appropriate module
2. **New Frontend Panel**: Create component, add to `App.tsx` layout
3. **New Binary Analysis**: Implement in Rust module, expose via Tauri command
4. **New File Format**: Add parser to backend, expose via existing APIs

## Testing Strategy

**Unit Tests**: Rust modules have inline `#[cfg(test)]` tests

**Integration Tests**: End-to-end tests via Tauri WebDriver (future)

**Manual Testing**: Load real bare-metal ELF kernels and verify parsing

## Build System

**Development**: Vite dev server + Tauri hot-reload

**Production**: Vite builds frontend → Tauri bundles with Rust binary

**Optimization**: LTO and size optimization enabled in release profile
