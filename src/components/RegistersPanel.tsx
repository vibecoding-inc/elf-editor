import { useState } from "react";
import "./RegistersPanel.css";

interface Registers {
  rax: string;
  rbx: string;
  rcx: string;
  rdx: string;
  rsi: string;
  rdi: string;
  rbp: string;
  rsp: string;
  r8: string;
  r9: string;
  r10: string;
  r11: string;
  r12: string;
  r13: string;
  r14: string;
  r15: string;
  rip: string;
  rflags: string;
}

function RegistersPanel() {
  const [registers] = useState<Registers>({
    rax: "0000000000000000",
    rbx: "0000000000000000",
    rcx: "0000000000000000",
    rdx: "0000000000000000",
    rsi: "0000000000000000",
    rdi: "0000000000000000",
    rbp: "0000000000000000",
    rsp: "0000000000000000",
    r8: "0000000000000000",
    r9: "0000000000000000",
    r10: "0000000000000000",
    r11: "0000000000000000",
    r12: "0000000000000000",
    r13: "0000000000000000",
    r14: "0000000000000000",
    r15: "0000000000000000",
    rip: "0000000000000000",
    rflags: "0000000000000000",
  });

  return (
    <div className="registers-panel">
      <div className="registers-grid">
        {Object.entries(registers).map(([name, value]) => (
          <div key={name} className="register-row">
            <span className="register-name">{name.toUpperCase()}</span>
            <span className="register-value">{value}</span>
          </div>
        ))}
      </div>
      <div className="registers-note">
        Connect to GDB to see live register values
      </div>
    </div>
  );
}

export default RegistersPanel;
