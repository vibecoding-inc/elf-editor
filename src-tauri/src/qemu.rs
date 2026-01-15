use std::process::{Command, Child, Stdio};
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QemuConfig {
    pub machine_type: String,
    pub memory_mb: u32,
    pub cpu: String,
    pub enable_gdb: bool,
    pub gdb_port: u16,
}

impl Default for QemuConfig {
    fn default() -> Self {
        Self {
            machine_type: "pc".to_string(),
            memory_mb: 128,
            cpu: "qemu64".to_string(),
            enable_gdb: true,
            gdb_port: 1234,
        }
    }
}

pub struct QemuInstance {
    process: Option<Child>,
    config: QemuConfig,
}

impl QemuInstance {
    pub fn new(config: QemuConfig) -> Self {
        Self {
            process: None,
            config,
        }
    }

    pub fn launch(&mut self, kernel_path: &str) -> Result<()> {
        if self.process.is_some() {
            anyhow::bail!("QEMU is already running");
        }

        let mut cmd = Command::new("qemu-system-x86_64");
        
        cmd.arg("-machine").arg(&self.config.machine_type)
            .arg("-cpu").arg(&self.config.cpu)
            .arg("-m").arg(format!("{}M", self.config.memory_mb))
            .arg("-kernel").arg(kernel_path)
            .arg("-nographic")
            .arg("-no-reboot");

        if self.config.enable_gdb {
            cmd.arg("-s"); // GDB server on port 1234
            cmd.arg("-S"); // Start paused
        }

        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let child = cmd.spawn().context("Failed to launch QEMU")?;
        self.process = Some(child);

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.process.is_some()
    }

    pub fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.process.take() {
            child.kill().context("Failed to kill QEMU process")?;
            child.wait().context("Failed to wait for QEMU process")?;
        }
        Ok(())
    }
}

impl Drop for QemuInstance {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qemu_config_default() {
        let config = QemuConfig::default();
        assert_eq!(config.memory_mb, 128);
        assert_eq!(config.gdb_port, 1234);
    }
}
