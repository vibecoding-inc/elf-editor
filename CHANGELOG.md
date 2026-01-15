# Changelog

All notable changes to ELF Editor will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial Tauri application framework with Rust backend and TypeScript/React frontend
- Binary buffer management system (`binary.rs`)
- ELF64 parser with custom bare-metal loader (`elf_loader.rs`)
- x86-64 instruction disassembly using iced-x86 (`instruction.rs`)
- QEMU subprocess management (`qemu.rs`)
- GDB remote protocol implementation (`gdb_interface.rs`)
- Project state persistence with JSON format (`project.rs`)
- Custom hex editor component with:
  - Byte-accurate cursor and selection
  - Inline hex editing with validation
  - ASCII view synchronized with hex
  - Address column for navigation
- ELF structure visualization panel showing:
  - Entry point
  - Program headers
  - Section headers
  - Architecture and bit width
- Live disassembly panel with:
  - Address display
  - Byte representation
  - Instruction mnemonics
  - Invalid instruction detection
- Register display panel for x86-64 GPRs, RIP, and RFLAGS
- Comprehensive documentation:
  - README.md with feature overview
  - ARCHITECTURE.md with design details
  - SETUP.md with development guide
  - CONTRIBUTING.md with contribution guidelines
  - Example bare-metal kernel documentation
- GitHub Actions CI/CD workflow
- MIT License

### Architecture
- Strict separation between Rust backend (business logic) and React frontend (presentation)
- Tauri IPC for frontend-backend communication
- Single source of truth for binary data in `BinaryBuffer`
- Non-destructive semantic overlays
- Modular Rust backend with clear responsibilities

### Technical Stack
- Backend: Rust 2021 with Tauri 1.5
- Frontend: TypeScript + React 18
- Build: Vite 5.0
- ELF parsing: goblin 0.8 + object 0.36
- Disassembly: iced-x86 1.21
- Process management: tokio 1.0 + nix 0.29

## [0.1.0] - TBD

### Planned for Initial Release
- Full GDB integration with UI controls
- Undo/redo system for byte edits
- Inline comment editing in hex editor
- Memory viewer with live updates during debugging
- QEMU console output panel
- Instruction assembly preview
- Search and pattern matching
- Project file management
- Breakpoint visualization in hex editor

## Future Roadmap

### 0.2.0
- Control flow graph visualization
- Symbol table support
- Export/import patch files
- Enhanced keyboard navigation
- Theme customization

### 0.3.0
- Advanced search (regex, hex patterns)
- Diff view (original vs modified)
- Macro recording and playback
- Custom annotation types
- Performance optimizations for large binaries

### 1.0.0
- Stable API
- Comprehensive test coverage
- Production-ready debugging workflow
- Full documentation
- Example kernels and tutorials

## Development Notes

### Design Decisions

**Why Tauri over Electron?**
- Smaller binary size (Rust vs Chromium)
- Better performance for binary manipulation
- Native feel with system WebView
- Stronger security model

**Why iced-x86 over capstone?**
- Pure Rust implementation
- More accurate x86-64 decoding
- Deterministic encoder planned
- Better type safety

**Why custom hex editor?**
- Full control over byte-level interaction
- No abstraction layers hiding behavior
- Optimized for ELF editing workflow
- Tight integration with disassembly

**Why QEMU over native execution?**
- Bare-metal kernel support
- No Linux syscall assumptions
- Hardware emulation control
- Safer for testing untrusted binaries

### Known Limitations

- x86-64 only (by design)
- No source-level debugging
- Limited to ELF64 format
- Requires QEMU for execution
- GDB integration incomplete (UI pending)

### Security Considerations

- All byte operations bounds-checked in Rust
- File access limited by Tauri dialog API
- QEMU runs as isolated subprocess
- No arbitrary code execution from binaries
- Project files are plain JSON (auditable)
