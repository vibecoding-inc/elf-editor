use std::net::TcpStream;
use std::io::{Read, Write};
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GdbRegisters {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rflags: u64,
}

pub struct GdbConnection {
    stream: Option<TcpStream>,
    host: String,
    port: u16,
}

impl GdbConnection {
    pub fn new(host: &str, port: u16) -> Self {
        Self {
            stream: None,
            host: host.to_string(),
            port,
        }
    }

    pub fn connect(&mut self) -> Result<()> {
        let addr = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(&addr)
            .context(format!("Failed to connect to GDB at {}", addr))?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.stream = None;
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    fn send_command(&mut self, cmd: &str) -> Result<String> {
        let stream = self.stream.as_mut()
            .context("Not connected to GDB")?;

        // GDB remote protocol: $<cmd>#<checksum>
        let packet = format_gdb_packet(cmd);
        stream.write_all(packet.as_bytes())
            .context("Failed to send GDB command")?;

        let mut response = String::new();
        let mut buf = [0u8; 1024];
        let n = stream.read(&mut buf)
            .context("Failed to read GDB response")?;
        response.push_str(&String::from_utf8_lossy(&buf[..n]));

        Ok(parse_gdb_response(&response))
    }

    pub fn continue_execution(&mut self) -> Result<()> {
        self.send_command("c")?;
        Ok(())
    }

    pub fn step(&mut self) -> Result<()> {
        self.send_command("s")?;
        Ok(())
    }

    pub fn set_breakpoint(&mut self, addr: u64) -> Result<()> {
        let cmd = format!("Z0,{:x},1", addr);
        self.send_command(&cmd)?;
        Ok(())
    }

    pub fn remove_breakpoint(&mut self, addr: u64) -> Result<()> {
        let cmd = format!("z0,{:x},1", addr);
        self.send_command(&cmd)?;
        Ok(())
    }

    pub fn read_registers(&mut self) -> Result<GdbRegisters> {
        let response = self.send_command("g")?;
        parse_registers(&response)
    }

    pub fn read_memory(&mut self, addr: u64, length: usize) -> Result<Vec<u8>> {
        let cmd = format!("m{:x},{:x}", addr, length);
        let response = self.send_command(&cmd)?;
        parse_memory(&response)
    }
}

fn format_gdb_packet(cmd: &str) -> String {
    let checksum: u8 = cmd.bytes().fold(0u8, |acc, b| acc.wrapping_add(b));
    format!("${}#{:02x}", cmd, checksum)
}

fn parse_gdb_response(response: &str) -> String {
    // Simple parser - removes $ and #checksum
    if response.starts_with('$') {
        if let Some(pos) = response.rfind('#') {
            return response[1..pos].to_string();
        }
    }
    response.to_string()
}

fn parse_registers(hex_data: &str) -> Result<GdbRegisters> {
    // This is a simplified parser
    // Real implementation would parse the actual GDB register format
    // For x86-64, registers are returned as hex strings in order
    
    // Placeholder implementation
    Ok(GdbRegisters {
        rax: 0, rbx: 0, rcx: 0, rdx: 0,
        rsi: 0, rdi: 0, rbp: 0, rsp: 0,
        r8: 0, r9: 0, r10: 0, r11: 0,
        r12: 0, r13: 0, r14: 0, r15: 0,
        rip: 0, rflags: 0,
    })
}

fn parse_memory(hex_data: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for i in (0..hex_data.len()).step_by(2) {
        if i + 1 < hex_data.len() {
            let byte_str = &hex_data[i..i + 2];
            let byte = u8::from_str_radix(byte_str, 16)
                .context("Failed to parse hex byte")?;
            bytes.push(byte);
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_gdb_packet() {
        let packet = format_gdb_packet("g");
        assert!(packet.starts_with("$g#"));
    }

    #[test]
    fn test_parse_memory() {
        let result = parse_memory("4142434445").unwrap();
        assert_eq!(result, vec![0x41, 0x42, 0x43, 0x44, 0x45]);
    }
}
