import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import "./DisassemblyPanel.css";

interface Instruction {
  offset: number;
  bytes: number[];
  mnemonic: string;
  length: number;
  is_valid: boolean;
}

interface DisassemblyPanelProps {
  data: Uint8Array;
  offset: number;
  onOffsetClick: (offset: number) => void;
}

function DisassemblyPanel({ data, offset, onOffsetClick }: DisassemblyPanelProps) {
  const [instructions, setInstructions] = useState<Instruction[]>([]);

  useEffect(() => {
    if (data.length > 0 && offset < data.length) {
      disassemble();
    }
  }, [data, offset]);

  const disassemble = async () => {
    try {
      const result = await invoke<Instruction[]>("disassemble_at", {
        offset,
        count: 20,
      });
      setInstructions(result);
    } catch (error) {
      console.error("Disassembly failed:", error);
      setInstructions([]);
    }
  };

  return (
    <div className="disassembly-panel">
      {instructions.length > 0 ? (
        <div className="disassembly-list">
          {instructions.map((instr, idx) => (
            <div
              key={idx}
              className={`disassembly-line ${instr.offset === offset ? "current" : ""}`}
              onClick={() => onOffsetClick(instr.offset)}
            >
              <span className="disasm-address">
                {instr.offset.toString(16).padStart(8, "0").toUpperCase()}
              </span>
              <span className="disasm-bytes">
                {instr.bytes.map(b => b.toString(16).padStart(2, "0").toUpperCase()).join(" ")}
              </span>
              <span className={`disasm-mnemonic ${!instr.is_valid ? "invalid" : ""}`}>
                {instr.mnemonic}
              </span>
            </div>
          ))}
        </div>
      ) : (
        <div className="disassembly-empty">
          {data.length === 0 ? "No binary loaded" : "Invalid instruction data"}
        </div>
      )}
    </div>
  );
}

export default DisassemblyPanel;
