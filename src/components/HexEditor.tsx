import { useState, useEffect, useRef } from "react";
import "./HexEditor.css";

interface HexEditorProps {
  data: Uint8Array;
  selectedOffset: number;
  onByteUpdate: (offset: number, value: number) => void;
  onOffsetChange: (offset: number) => void;
}

const BYTES_PER_ROW = 16;

function HexEditor({ data, selectedOffset, onByteUpdate, onOffsetChange }: HexEditorProps) {
  const [editingOffset, setEditingOffset] = useState<number | null>(null);
  const [editValue, setEditValue] = useState("");
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Scroll selected byte into view
    if (containerRef.current) {
      const row = Math.floor(selectedOffset / BYTES_PER_ROW);
      const rowHeight = 24; // approximate
      const scrollTop = row * rowHeight - 200;
      containerRef.current.scrollTop = Math.max(0, scrollTop);
    }
  }, [selectedOffset]);

  const handleByteClick = (offset: number) => {
    onOffsetChange(offset);
    setEditingOffset(offset);
    setEditValue(data[offset].toString(16).padStart(2, "0").toUpperCase());
  };

  const handleByteEdit = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && editingOffset !== null) {
      const value = parseInt(editValue, 16);
      if (!isNaN(value) && value >= 0 && value <= 255) {
        onByteUpdate(editingOffset, value);
      }
      setEditingOffset(null);
    } else if (e.key === "Escape") {
      setEditingOffset(null);
    }
  };

  const renderRows = () => {
    const rows = [];
    const numRows = Math.ceil(data.length / BYTES_PER_ROW);

    for (let row = 0; row < numRows; row++) {
      const offset = row * BYTES_PER_ROW;
      const rowBytes = data.slice(offset, offset + BYTES_PER_ROW);

      rows.push(
        <div key={offset} className="hex-row">
          <span className="hex-address">
            {offset.toString(16).padStart(8, "0").toUpperCase()}
          </span>

          <div className="hex-bytes">
            {Array.from(rowBytes).map((byte, idx) => {
              const byteOffset = offset + idx;
              const isSelected = byteOffset === selectedOffset;
              const isEditing = byteOffset === editingOffset;

              return (
                <span
                  key={idx}
                  className={`hex-byte ${isSelected ? "selected" : ""}`}
                  onClick={() => handleByteClick(byteOffset)}
                >
                  {isEditing ? (
                    <input
                      type="text"
                      className="hex-byte-input"
                      value={editValue}
                      onChange={(e) => setEditValue(e.target.value)}
                      onKeyDown={handleByteEdit}
                      onBlur={() => setEditingOffset(null)}
                      autoFocus
                      maxLength={2}
                    />
                  ) : (
                    byte.toString(16).padStart(2, "0").toUpperCase()
                  )}
                </span>
              );
            })}
          </div>

          <div className="hex-ascii">
            {Array.from(rowBytes).map((byte, idx) => {
              const byteOffset = offset + idx;
              const isSelected = byteOffset === selectedOffset;
              const char = byte >= 32 && byte <= 126 ? String.fromCharCode(byte) : ".";

              return (
                <span
                  key={idx}
                  className={`ascii-char ${isSelected ? "selected" : ""}`}
                  onClick={() => handleByteClick(byteOffset)}
                >
                  {char}
                </span>
              );
            })}
          </div>
        </div>
      );
    }

    return rows;
  };

  return (
    <div className="hex-editor" ref={containerRef}>
      <div className="hex-header">
        <span className="hex-address">Address</span>
        <span className="hex-bytes-header">
          {Array.from({ length: BYTES_PER_ROW }).map((_, i) =>
            i.toString(16).toUpperCase().padStart(2, "0")
          ).join(" ")}
        </span>
        <span className="hex-ascii-header">ASCII</span>
      </div>
      <div className="hex-content">
        {data.length > 0 ? renderRows() : <div className="hex-empty">No binary loaded</div>}
      </div>
    </div>
  );
}

export default HexEditor;
