import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { open, save } from "@tauri-apps/api/dialog";
import HexEditor from "./components/HexEditor";
import ElfStructurePanel from "./components/ElfStructurePanel";
import DisassemblyPanel from "./components/DisassemblyPanel";
import RegistersPanel from "./components/RegistersPanel";
import "./App.css";

interface ElfInfo {
  entry_point: number;
  program_headers: any[];
  section_headers: any[];
  is_64bit: boolean;
  machine: string;
}

function App() {
  const [binaryData, setBinaryData] = useState<Uint8Array>(new Uint8Array());
  const [elfInfo, setElfInfo] = useState<ElfInfo | null>(null);
  const [selectedOffset, setSelectedOffset] = useState<number>(0);
  const [fileName, setFileName] = useState<string>("");

  const loadBinary = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [{
          name: "ELF Binary",
          extensions: ["elf", "*"]
        }]
      });

      if (selected && typeof selected === "string") {
        const bytes = await invoke<number[]>("load_binary", { path: selected });
        setBinaryData(new Uint8Array(bytes));
        setFileName(selected.split("/").pop() || selected);

        // Parse ELF info
        const info = await invoke<ElfInfo>("parse_elf");
        setElfInfo(info);
      }
    } catch (error) {
      console.error("Failed to load binary:", error);
      alert(`Failed to load binary: ${error}`);
    }
  };

  const saveBinary = async () => {
    try {
      const path = await save({
        filters: [{
          name: "ELF Binary",
          extensions: ["elf", "*"]
        }]
      });

      if (path) {
        await invoke("save_binary", { path });
        alert("Binary saved successfully!");
      }
    } catch (error) {
      console.error("Failed to save binary:", error);
      alert(`Failed to save binary: ${error}`);
    }
  };

  const handleByteUpdate = async (offset: number, value: number) => {
    try {
      await invoke("update_byte", { offset, value });
      // Update local state
      const newData = new Uint8Array(binaryData);
      newData[offset] = value;
      setBinaryData(newData);

      // Re-parse ELF if structure might have changed
      if (offset < 0x100) {
        const info = await invoke<ElfInfo>("parse_elf");
        setElfInfo(info);
      }
    } catch (error) {
      console.error("Failed to update byte:", error);
    }
  };

  return (
    <div className="app">
      <header className="app-header">
        <h1>ELF Editor</h1>
        <div className="toolbar">
          <button onClick={loadBinary}>Open Binary</button>
          <button onClick={saveBinary} disabled={binaryData.length === 0}>
            Save Binary
          </button>
          <span className="filename">{fileName}</span>
        </div>
      </header>

      <div className="app-container">
        <div className="left-panel">
          <ElfStructurePanel elfInfo={elfInfo} onOffsetClick={setSelectedOffset} />
        </div>

        <div className="main-panel">
          <HexEditor
            data={binaryData}
            selectedOffset={selectedOffset}
            onByteUpdate={handleByteUpdate}
            onOffsetChange={setSelectedOffset}
          />
        </div>

        <div className="right-panel">
          <div className="panel-section">
            <h3>Disassembly</h3>
            <DisassemblyPanel
              data={binaryData}
              offset={selectedOffset}
              onOffsetClick={setSelectedOffset}
            />
          </div>
          <div className="panel-section">
            <h3>Registers</h3>
            <RegistersPanel />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;
