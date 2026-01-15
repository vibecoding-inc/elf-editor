use iced_x86::{Decoder, DecoderOptions, Formatter, Instruction, IntelFormatter};
use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};

#[derive(Debug, Serialize, Deserialize)]
pub struct InstructionInfo {
    pub offset: usize,
    pub bytes: Vec<u8>,
    pub mnemonic: String,
    pub length: usize,
    pub is_valid: bool,
}

pub fn disassemble_bytes(bytes: &[u8], offset: usize, count: usize) -> Result<Vec<serde_json::Value>> {
    if offset >= bytes.len() {
        anyhow::bail!("Offset out of bounds");
    }

    let remaining = &bytes[offset..];
    let mut decoder = Decoder::with_ip(64, remaining, offset as u64, DecoderOptions::NONE);
    let mut formatter = IntelFormatter::new();
    let mut instructions = Vec::new();

    for _ in 0..count {
        if !decoder.can_decode() {
            break;
        }

        let instruction = decoder.decode();
        let start_offset = instruction.ip() as usize;
        let len = instruction.len();

        let mut output = String::new();
        formatter.format(&instruction, &mut output);

        let instr_bytes = if start_offset < bytes.len() {
            let end = (start_offset + len).min(bytes.len());
            bytes[start_offset..end].to_vec()
        } else {
            Vec::new()
        };

        let info = InstructionInfo {
            offset: start_offset,
            bytes: instr_bytes,
            mnemonic: output,
            length: len,
            is_valid: !instruction.is_invalid(),
        };

        instructions.push(serde_json::to_value(info)?);
    }

    Ok(instructions)
}

pub fn assemble_instruction(mnemonic: &str) -> Result<Vec<u8>> {
    // This is a simplified implementation
    // For a production system, you'd want a full assembler like keystone-engine
    // For now, we'll return an error indicating this needs a proper assembler
    anyhow::bail!("Assembly not yet fully implemented. Use manual hex editing or integrate keystone-engine.")
}

pub fn get_instruction_suggestions(prefix: &str) -> Vec<String> {
    // Common x86-64 instructions for tab completion
    let instructions = vec![
        "mov", "movq", "movl", "movw", "movb",
        "add", "sub", "mul", "div", "imul", "idiv",
        "and", "or", "xor", "not", "neg",
        "push", "pop",
        "call", "ret", "jmp",
        "je", "jne", "jz", "jnz", "jg", "jge", "jl", "jle",
        "ja", "jae", "jb", "jbe",
        "cmp", "test",
        "lea", "nop",
        "int", "syscall", "sysret",
        "inc", "dec",
        "shl", "shr", "sal", "sar", "rol", "ror",
        "hlt", "cli", "sti",
        "lgdt", "lidt", "lldt",
        "ltr", "str",
        "in", "out",
        "rep", "repe", "repne",
        "cmpsb", "cmpsw", "cmpsl", "cmpsq",
        "movsb", "movsw", "movsl", "movsq",
        "stosb", "stosw", "stosl", "stosq",
        "lodsb", "lodsw", "lodsl", "lodsq",
    ];

    let prefix_lower = prefix.to_lowercase();
    instructions
        .iter()
        .filter(|&instr| instr.starts_with(&prefix_lower))
        .map(|&s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disassemble_nop() {
        // 0x90 is NOP
        let bytes = vec![0x90, 0x90, 0x90];
        let result = disassemble_bytes(&bytes, 0, 3).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_instruction_suggestions() {
        let suggestions = get_instruction_suggestions("mo");
        assert!(suggestions.contains(&"mov".to_string()));
        assert!(suggestions.contains(&"movq".to_string()));
    }
}
