# Development Setup

## System Requirements

### Linux (Ubuntu/Debian)
```bash
sudo apt update
sudo apt install -y \
    libwebkit2gtk-4.0-dev \
    build-essential \
    curl \
    wget \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
```

### macOS
```bash
# Install Xcode Command Line Tools
xcode-select --install

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows
```powershell
# Install WebView2 (usually pre-installed on Windows 11)
# Install Visual Studio Build Tools
# Install Rust from https://rustup.rs/
```

## Build Prerequisites

- Rust 1.70 or later
- Node.js 18 or later
- npm or yarn

## Building from Source

1. Clone the repository:
```bash
git clone https://github.com/vibecoding-inc/elf-editor.git
cd elf-editor
```

2. Install Node dependencies:
```bash
npm install
```

3. Run in development mode:
```bash
npm run tauri:dev
```

4. Build for production:
```bash
npm run tauri:build
```

The compiled application will be in `src-tauri/target/release/`.

## Development Workflow

### Frontend Development

The frontend uses Vite with React and TypeScript:

```bash
# Start Vite dev server (hot reload)
npm run dev

# Build frontend only
npm run build
```

### Backend Development

The backend is Rust code in `src-tauri/`:

```bash
cd src-tauri

# Check for compilation errors
cargo check

# Run tests
cargo test

# Build release binary
cargo build --release
```

### Full Application

```bash
# Development mode with hot reload
npm run tauri:dev

# Production build
npm run tauri:build
```

## Project Structure

```
elf-editor/
├── src/                    # Frontend React/TypeScript code
│   ├── components/         # UI components
│   │   ├── HexEditor.tsx
│   │   ├── ElfStructurePanel.tsx
│   │   ├── DisassemblyPanel.tsx
│   │   └── RegistersPanel.tsx
│   ├── App.tsx            # Main application component
│   ├── main.tsx           # Entry point
│   └── styles.css         # Global styles
├── src-tauri/             # Backend Rust code
│   ├── src/
│   │   ├── main.rs        # Tauri main + command definitions
│   │   ├── binary.rs      # Binary buffer management
│   │   ├── elf_loader.rs  # ELF parsing and loading
│   │   ├── instruction.rs # x86-64 disassembly/assembly
│   │   ├── qemu.rs        # QEMU integration
│   │   ├── gdb_interface.rs # GDB protocol implementation
│   │   └── project.rs     # Project state management
│   ├── Cargo.toml         # Rust dependencies
│   ├── build.rs           # Build script
│   └── tauri.conf.json    # Tauri configuration
├── index.html             # HTML entry point
├── package.json           # Node dependencies and scripts
├── vite.config.ts         # Vite configuration
├── tsconfig.json          # TypeScript configuration
├── README.md              # Main documentation
├── ARCHITECTURE.md        # Architecture documentation
└── SETUP.md              # This file
```

## Running Tests

### Rust Tests

```bash
cd src-tauri
cargo test
```

### TypeScript Tests (when added)

```bash
npm test
```

## Troubleshooting

### Build Fails on Linux

Install system dependencies:
```bash
sudo apt install libwebkit2gtk-4.0-dev libgtk-3-dev
```

### "Tauri command not found"

Install Tauri CLI:
```bash
npm install -g @tauri-apps/cli
```

### Rust Compilation Errors

Update Rust toolchain:
```bash
rustup update
```

### Frontend Not Loading

Clear Vite cache:
```bash
rm -rf node_modules/.vite
npm run dev
```

## IDE Setup

### VS Code (Recommended)

Install extensions:
- rust-analyzer
- Tauri
- ESLint
- Prettier

### CLion / IntelliJ IDEA

Install plugins:
- Rust
- Tauri Support
- JavaScript and TypeScript

## Code Style

### Rust

Follow standard Rust conventions:
```bash
cargo fmt
cargo clippy
```

### TypeScript

Use Prettier for formatting:
```bash
npx prettier --write src/
```

## Performance Tips

- Use `cargo build --release` for optimized builds
- Enable LTO in `Cargo.toml` (already configured)
- Use production Vite build for final distribution

## Security Considerations

- Never commit API keys or secrets
- Validate all user input in Rust backend
- Use Tauri's security features (CSP, allowlist)
- Test with untrusted ELF binaries

## Contributing

See CONTRIBUTING.md for contribution guidelines (to be added).
