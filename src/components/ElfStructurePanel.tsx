import "./ElfStructurePanel.css";

interface ElfInfo {
  entry_point: number;
  program_headers: ProgramHeader[];
  section_headers: SectionHeader[];
  is_64bit: boolean;
  machine: string;
}

interface ProgramHeader {
  offset: number;
  virtual_addr: number;
  physical_addr: number;
  file_size: number;
  mem_size: number;
  type_name: string;
  flags: number;
}

interface SectionHeader {
  name: string;
  offset: number;
  addr: number;
  size: number;
  type_name: string;
}

interface ElfStructurePanelProps {
  elfInfo: ElfInfo | null;
  onOffsetClick: (offset: number) => void;
}

function ElfStructurePanel({ elfInfo, onOffsetClick }: ElfStructurePanelProps) {
  if (!elfInfo) {
    return (
      <div className="elf-structure-panel">
        <h3>ELF Structure</h3>
        <div className="elf-empty">No ELF loaded</div>
      </div>
    );
  }

  return (
    <div className="elf-structure-panel">
      <h3>ELF Structure</h3>

      <div className="elf-section">
        <h4>Header</h4>
        <div className="elf-info">
          <div>
            <strong>Entry Point:</strong>{" "}
            <span 
              className="clickable"
              onClick={() => onOffsetClick(elfInfo.entry_point)}
            >
              0x{elfInfo.entry_point.toString(16).toUpperCase()}
            </span>
          </div>
          <div>
            <strong>Architecture:</strong> {elfInfo.machine}
          </div>
          <div>
            <strong>Bits:</strong> {elfInfo.is_64bit ? "64" : "32"}
          </div>
        </div>
      </div>

      <div className="elf-section">
        <h4>Program Headers ({elfInfo.program_headers.length})</h4>
        <div className="elf-list">
          {elfInfo.program_headers.map((ph, idx) => (
            <div 
              key={idx} 
              className="elf-list-item"
              onClick={() => onOffsetClick(ph.offset)}
            >
              <div className="elf-item-header">
                <strong>{ph.type_name}</strong>
              </div>
              <div className="elf-item-details">
                <div>Offset: 0x{ph.offset.toString(16)}</div>
                <div>VAddr: 0x{ph.virtual_addr.toString(16)}</div>
                <div>Size: 0x{ph.file_size.toString(16)}</div>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="elf-section">
        <h4>Section Headers ({elfInfo.section_headers.length})</h4>
        <div className="elf-list">
          {elfInfo.section_headers
            .filter(sh => sh.name !== "")
            .map((sh, idx) => (
              <div 
                key={idx} 
                className="elf-list-item"
                onClick={() => onOffsetClick(sh.offset)}
              >
                <div className="elf-item-header">
                  <strong>{sh.name}</strong>
                </div>
                <div className="elf-item-details">
                  <div>{sh.type_name}</div>
                  <div>Offset: 0x{sh.offset.toString(16)}</div>
                  <div>Size: 0x{sh.size.toString(16)}</div>
                </div>
              </div>
            ))}
        </div>
      </div>
    </div>
  );
}

export default ElfStructurePanel;
