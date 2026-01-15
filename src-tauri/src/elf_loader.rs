use goblin::elf::{Elf, ProgramHeader, SectionHeader};
use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};

#[derive(Debug, Serialize, Deserialize)]
pub struct ElfInfo {
    pub entry_point: u64,
    pub program_headers: Vec<ProgramHeaderInfo>,
    pub section_headers: Vec<SectionHeaderInfo>,
    pub is_64bit: bool,
    pub is_little_endian: bool,
    pub machine: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProgramHeaderInfo {
    pub offset: u64,
    pub virtual_addr: u64,
    pub physical_addr: u64,
    pub file_size: u64,
    pub mem_size: u64,
    pub flags: u32,
    pub align: u64,
    pub type_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SectionHeaderInfo {
    pub name: String,
    pub offset: u64,
    pub addr: u64,
    pub size: u64,
    pub type_name: String,
    pub flags: u64,
}

pub fn parse_elf_info(bytes: &[u8]) -> Result<serde_json::Value> {
    let elf = Elf::parse(bytes).context("Failed to parse ELF binary")?;

    let program_headers: Vec<ProgramHeaderInfo> = elf
        .program_headers
        .iter()
        .map(|ph| ProgramHeaderInfo {
            offset: ph.p_offset,
            virtual_addr: ph.p_vaddr,
            physical_addr: ph.p_paddr,
            file_size: ph.p_filesz,
            mem_size: ph.p_memsz,
            flags: ph.p_flags,
            align: ph.p_align,
            type_name: program_header_type_name(ph.p_type),
        })
        .collect();

    let section_headers: Vec<SectionHeaderInfo> = elf
        .section_headers
        .iter()
        .map(|sh| {
            let name = elf.shdr_strtab.get_at(sh.sh_name).unwrap_or("");
            SectionHeaderInfo {
                name: name.to_string(),
                offset: sh.sh_offset,
                addr: sh.sh_addr,
                size: sh.sh_size,
                type_name: section_header_type_name(sh.sh_type),
                flags: sh.sh_flags,
            }
        })
        .collect();

    let info = ElfInfo {
        entry_point: elf.entry,
        program_headers,
        section_headers,
        is_64bit: elf.is_64,
        is_little_endian: elf.little_endian,
        machine: machine_name(elf.header.e_machine),
    };

    Ok(serde_json::to_value(info)?)
}

fn program_header_type_name(p_type: u32) -> String {
    match p_type {
        0 => "PT_NULL".to_string(),
        1 => "PT_LOAD".to_string(),
        2 => "PT_DYNAMIC".to_string(),
        3 => "PT_INTERP".to_string(),
        4 => "PT_NOTE".to_string(),
        5 => "PT_SHLIB".to_string(),
        6 => "PT_PHDR".to_string(),
        7 => "PT_TLS".to_string(),
        _ => format!("UNKNOWN(0x{:x})", p_type),
    }
}

fn section_header_type_name(sh_type: u32) -> String {
    match sh_type {
        0 => "SHT_NULL".to_string(),
        1 => "SHT_PROGBITS".to_string(),
        2 => "SHT_SYMTAB".to_string(),
        3 => "SHT_STRTAB".to_string(),
        4 => "SHT_RELA".to_string(),
        5 => "SHT_HASH".to_string(),
        6 => "SHT_DYNAMIC".to_string(),
        7 => "SHT_NOTE".to_string(),
        8 => "SHT_NOBITS".to_string(),
        9 => "SHT_REL".to_string(),
        10 => "SHT_SHLIB".to_string(),
        11 => "SHT_DYNSYM".to_string(),
        _ => format!("UNKNOWN(0x{:x})", sh_type),
    }
}

fn machine_name(e_machine: u16) -> String {
    match e_machine {
        0x3e => "x86-64".to_string(),
        0x03 => "x86".to_string(),
        0xb7 => "AArch64".to_string(),
        _ => format!("UNKNOWN(0x{:x})", e_machine),
    }
}

/// Custom ELF loader for bare-metal execution
/// This loads an ELF binary into a memory layout suitable for QEMU execution
pub struct BareMetalLoader {
    entry_point: u64,
    load_segments: Vec<LoadSegment>,
}

#[derive(Debug, Clone)]
pub struct LoadSegment {
    pub virtual_addr: u64,
    pub data: Vec<u8>,
    pub size_in_memory: u64,
}

impl BareMetalLoader {
    pub fn load(bytes: &[u8]) -> Result<Self> {
        let elf = Elf::parse(bytes).context("Failed to parse ELF")?;

        let mut load_segments = Vec::new();

        for ph in &elf.program_headers {
            if ph.p_type == 1 {
                // PT_LOAD
                let data = bytes
                    .get(ph.p_offset as usize..(ph.p_offset + ph.p_filesz) as usize)
                    .context("Invalid program header offset")?
                    .to_vec();

                load_segments.push(LoadSegment {
                    virtual_addr: ph.p_vaddr,
                    data,
                    size_in_memory: ph.p_memsz,
                });
            }
        }

        Ok(Self {
            entry_point: elf.entry,
            load_segments,
        })
    }

    pub fn entry_point(&self) -> u64 {
        self.entry_point
    }

    pub fn segments(&self) -> &[LoadSegment] {
        &self.load_segments
    }
}
