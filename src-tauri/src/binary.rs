use std::fs;
use std::path::Path;
use anyhow::{Result, Context};

/// BinaryBuffer manages the byte array representing the ELF binary.
/// This is the single source of truth for all binary data.
pub struct BinaryBuffer {
    bytes: Vec<u8>,
    file_path: Option<String>,
}

impl BinaryBuffer {
    pub fn new() -> Self {
        Self {
            bytes: Vec::new(),
            file_path: None,
        }
    }

    pub fn load_from_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let path_str = path.as_ref().to_string_lossy().to_string();
        self.bytes = fs::read(&path).context("Failed to read binary file")?;
        self.file_path = Some(path_str);
        Ok(())
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        fs::write(&path, &self.bytes).context("Failed to write binary file")?;
        Ok(())
    }

    pub fn get_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn update_byte(&mut self, offset: usize, value: u8) -> Result<()> {
        if offset >= self.bytes.len() {
            anyhow::bail!("Offset {} out of bounds (size: {})", offset, self.bytes.len());
        }
        self.bytes[offset] = value;
        Ok(())
    }

    pub fn update_bytes(&mut self, offset: usize, values: &[u8]) -> Result<()> {
        if offset + values.len() > self.bytes.len() {
            anyhow::bail!(
                "Range [{}, {}) out of bounds (size: {})",
                offset,
                offset + values.len(),
                self.bytes.len()
            );
        }
        self.bytes[offset..offset + values.len()].copy_from_slice(values);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn file_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }
}
