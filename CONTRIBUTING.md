# Contributing to ELF Editor

Thank you for your interest in contributing to ELF Editor! This document provides guidelines for contributing to the project.

## Core Philosophy

Before contributing, please understand the project's core principles:

1. **Hex is authoritative**: Every byte must always be visible and editable
2. **Semantic overlays only**: Higher-level info is annotations, never replacements
3. **No hidden behavior**: No automatic byte mutation or abstraction
4. **Bare-metal correctness**: Optimize for OS development, not application programming
5. **x86-64 only**: No multi-architecture support by design

## How to Contribute

### Reporting Bugs

When filing a bug report, please include:

- **Description**: Clear description of the issue
- **Steps to reproduce**: Detailed steps to recreate the bug
- **Expected behavior**: What should happen
- **Actual behavior**: What actually happens
- **Environment**: OS, Rust version, Node version
- **ELF binary**: If possible, include the binary that causes the issue

### Suggesting Features

For feature requests:

1. Check if it aligns with the core philosophy
2. Explain the use case (bare-metal OS development context)
3. Describe the proposed solution
4. Consider if it fits within the "no hidden behavior" principle

### Pull Requests

#### Before You Start

1. Check existing issues and PRs to avoid duplicates
2. For large changes, open an issue first to discuss
3. Ensure the change aligns with project goals

#### Development Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/your-feature-name`
3. Make your changes following the coding standards
4. Write or update tests
5. Update documentation
6. Test your changes thoroughly
7. Commit with clear, descriptive messages
8. Push to your fork
9. Open a pull request

#### Code Standards

**Rust**:
- Follow standard Rust conventions
- Run `cargo fmt` before committing
- Ensure `cargo clippy` passes with no warnings
- Add unit tests for new functionality
- Document public APIs with doc comments

**TypeScript**:
- Use TypeScript strict mode
- Follow consistent naming conventions
- Add JSDoc comments for complex functions
- Ensure `tsc --noEmit` passes

**General**:
- Keep commits atomic and focused
- Write clear commit messages
- Update relevant documentation
- Don't break existing functionality

#### Testing

Before submitting:

```bash
# Test Rust backend
cd src-tauri
cargo test
cargo clippy
cargo fmt -- --check

# Test frontend
npm run build
npx tsc --noEmit
```

## Areas for Contribution

### High Priority

- **GDB Integration UI**: Wire up GDB commands to UI controls
- **Undo/Redo System**: Implement undo/redo for byte edits
- **Memory Viewer**: Live memory inspection during debugging
- **QEMU Console**: Display QEMU output in UI panel
- **Search/Replace**: Hex and string search with patterns

### Medium Priority

- **Assembly Support**: Integrate keystone-engine for instruction assembly
- **Comment UI**: Visual inline comments in hex editor
- **Symbol Support**: Parse and display symbol tables
- **Export/Import**: Save edited regions as patches
- **Project Templates**: Templates for common bare-metal setups

### Low Priority

- **Theme Support**: Dark/light theme toggle
- **Keyboard Shortcuts**: Vi-style navigation
- **Diffing**: Compare original vs modified bytes
- **Annotations**: Rich text annotations for byte ranges

### Non-Goals (Don't Contribute These)

- ❌ Multi-architecture support
- ❌ Linux syscall/userspace assumptions
- ❌ Plugin systems
- ❌ Source file editing (C, Rust, etc.)
- ❌ IDE-like features (project navigation, file trees)

## Code of Conduct

### Our Standards

- Be respectful and professional
- Focus on constructive feedback
- Accept differing viewpoints
- Prioritize project goals over personal preferences

### Unacceptable Behavior

- Harassment or discriminatory language
- Personal attacks or trolling
- Publishing others' private information
- Other unprofessional conduct

### Enforcement

Maintainers may remove, edit, or reject contributions that don't align with these standards.

## Architecture Guidelines

### Backend (Rust)

**Single Source of Truth**: `BinaryBuffer` owns all binary data

**Module Responsibilities**:
- `binary.rs`: Byte buffer management only
- `elf_loader.rs`: ELF parsing, never modification
- `instruction.rs`: Encoding/decoding, never state
- `qemu.rs`: Process management, never binary manipulation
- `gdb_interface.rs`: Protocol implementation, never state
- `project.rs`: Metadata only, never binary data

**Invariants**:
- All byte modifications go through `BinaryBuffer`
- Parsing never modifies bytes
- All offsets are bounds-checked
- Errors are propagated, not hidden

### Frontend (React)

**Component Responsibilities**:
- `HexEditor`: Byte display and editing only
- `ElfStructurePanel`: Read-only ELF visualization
- `DisassemblyPanel`: Read-only instruction display
- `RegistersPanel`: Read-only register display

**State Management**:
- Binary data cached in App.tsx
- Minimize IPC calls (batch when possible)
- UI state lives in components
- Project state lives in backend

### Adding Features

**New Tauri Command**:
1. Add to `main.rs` with `#[tauri::command]`
2. Implement in appropriate module
3. Return `Result<T, String>`
4. Add to `invoke_handler!` macro
5. Document parameters and return type

**New UI Panel**:
1. Create component in `src/components/`
2. Add CSS file for styling
3. Integrate into `App.tsx` layout
4. Wire up Tauri commands for data

**New Binary Analysis**:
1. Implement in Rust module
2. Expose via Tauri command
3. Add frontend UI if needed
4. Write tests for correctness

## Questions?

- Open an issue for general questions
- Tag maintainers for urgent matters
- Check ARCHITECTURE.md for design details
- Read SETUP.md for development setup

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
