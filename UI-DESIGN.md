# UI Design and Layout

## Application Layout

```
┌─────────────────────────────────────────────────────────────────────┐
│ ELF Editor                [Open Binary] [Save Binary]  filename.elf │
├──────────────┬────────────────────────────────────┬─────────────────┤
│              │                                    │                 │
│ ELF Structure│         Hex Editor                 │  Disassembly    │
│              │                                    │                 │
│ Header       │ Address  Hex                ASCII  │  100000: 48 b8  │
│ Entry: 10000 │ 00000000 7f 45 4c 46 02 01 ...    │  movabs rax     │
│ Machine: x64 │ 00000010 00 00 00 00 00 00 ...    │                 │
│ Bits: 64     │ 00000020 01 00 3e 00 01 00 ...    │  100008: 48 a3  │
│              │ 00000030 00 00 01 00 00 00 ...    │  movabs [addr]  │
│ Program Hdrs │          [Selected Byte: 7f]       │                 │
│ ┌──────────┐│                                    │  100010: f4     │
│ │ PT_LOAD  ││                                    │  hlt            │
│ │ 0x1000   ││                                    │                 │
│ │ 4096 B   ││                                    │  100011: eb fd  │
│ └──────────┘│                                    │  jmp 100010     │
│              │                                    │                 │
│ Section Hdrs │                                    │─────────────────│
│ ┌──────────┐│                                    │  Registers      │
│ │ .text    ││                                    │                 │
│ │ 0x1000   ││                                    │ RAX: 0000000000 │
│ │ 512 B    ││                                    │ RBX: 0000000000 │
│ └──────────┘│                                    │ RCX: 0000000000 │
│              │                                    │ RDX: 0000000000 │
│              │                                    │ RSI: 0000000000 │
│              │                                    │ RDI: 0000000000 │
│              │                                    │ RIP: 0000100000 │
│              │                                    │ RFLAGS: 00000206│
│              │                                    │                 │
└──────────────┴────────────────────────────────────┴─────────────────┘
```

## Color Scheme

### Dark Theme (Default)
- **Background**: #1e1e1e (primary), #252526 (secondary), #2d2d30 (tertiary)
- **Text**: #cccccc (primary), #858585 (secondary)
- **Accent**: #007acc (blue)
- **Selected**: #264f78 (dark blue)
- **Error**: #f48771 (red)
- **Border**: #3e3e42 (gray)

### Visual Elements

**Hex Editor**:
- Monospace font (Consolas, Monaco, Courier New)
- 16 bytes per row
- Selected byte highlighted in blue
- Hover effect on bytes
- ASCII representation synchronized

**ELF Structure Panel**:
- Collapsible sections
- Clickable offsets (underlined blue)
- Hierarchical display
- Compact info cards

**Disassembly Panel**:
- Address in gray
- Bytes in smaller font
- Mnemonics in white
- Invalid instructions in red italic
- Current instruction highlighted

**Registers Panel**:
- Grid layout (2 columns)
- Register names in gray
- Values in monospace white
- Changed values highlighted (future)

## Interaction Patterns

### Hex Editor
- **Click byte**: Select and focus
- **Double-click byte**: Enter edit mode
- **Type hex digits**: Edit byte value
- **Enter**: Confirm edit
- **Escape**: Cancel edit
- **Arrow keys**: Navigate bytes (future)
- **Click address**: Select row (future)

### ELF Structure Panel
- **Click header item**: Navigate to offset in hex editor
- **Click program header**: Jump to segment in hex
- **Click section header**: Jump to section in hex
- **Hover**: Show tooltip with details (future)

### Disassembly Panel
- **Click instruction**: Navigate to offset in hex editor
- **Hover**: Show instruction details (future)
- **Right-click**: Context menu (set breakpoint) (future)

### Registers Panel
- **Click register**: Show in memory viewer (future)
- **Right-click**: Copy value (future)
- **Changed values**: Highlighted after step (future)

## Responsive Layout

### Desktop (1400x900 default)
- Left panel: 280px (ELF structure)
- Right panel: 400px (disassembly + registers)
- Center: Flexible (hex editor)

### Minimum (1024x768)
- Panels collapse to tabs
- Full-width hex editor
- Tabbed side panels

### Large Display (1920x1080+)
- Wider hex editor (32 bytes per row option)
- Additional info panels
- Side-by-side disassembly and registers

## Accessibility

- **Keyboard navigation**: Full keyboard support
- **High contrast**: Meets WCAG AA standards
- **Screen readers**: Semantic HTML structure
- **Font scaling**: Respects system font size

## Future UI Enhancements

### Control Bar (Top)
- Play/Pause buttons (QEMU control)
- Step/Step Over buttons (GDB)
- Breakpoint toggle
- Memory viewer toggle

### Status Bar (Bottom)
- Current offset
- Selection range
- Binary size
- Modified indicator
- Connection status (QEMU/GDB)

### Context Menus
- Hex editor: Copy, Paste, Fill, Search
- Disassembly: Set breakpoint, Jump to, Copy
- ELF structure: Export section, View in hex

### Toolbars
- Search bar above hex editor
- Filter bar for disassembly
- Quick access buttons for common operations

## Design Philosophy

- **Dense but not cluttered**: Information-rich without visual noise
- **Monospace everywhere**: Consistent spacing for hex/disassembly
- **Minimal colors**: Use color for meaning, not decoration
- **Flat design**: No gradients, shadows, or 3D effects
- **Fast feedback**: Instant visual response to interactions
- **Spatial efficiency**: Maximize content, minimize chrome
