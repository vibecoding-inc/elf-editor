use std::fs;
use std::path::Path;
use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub offset: usize,
    pub length: usize,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectState {
    pub binary_path: Option<String>,
    pub comments: Vec<Comment>,
    pub breakpoints: HashSet<usize>,
    pub ui_state: UiState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiState {
    pub window_width: u32,
    pub window_height: u32,
    pub hex_scroll_position: u32,
    pub selected_panel: String,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            window_width: 1400,
            window_height: 900,
            hex_scroll_position: 0,
            selected_panel: "hex".to_string(),
        }
    }
}

impl ProjectState {
    pub fn new() -> Self {
        Self {
            binary_path: None,
            comments: Vec::new(),
            breakpoints: HashSet::new(),
            ui_state: UiState::default(),
        }
    }

    pub fn add_comment(&mut self, offset: usize, length: usize, text: String) {
        // Remove any existing comment at this offset
        self.comments.retain(|c| c.offset != offset);
        
        self.comments.push(Comment {
            offset,
            length,
            text,
        });
        
        // Sort by offset for easier lookup
        self.comments.sort_by_key(|c| c.offset);
    }

    pub fn get_comment_at(&self, offset: usize) -> Option<&Comment> {
        self.comments.iter().find(|c| {
            offset >= c.offset && offset < c.offset + c.length
        })
    }

    pub fn add_breakpoint(&mut self, offset: usize) {
        self.breakpoints.insert(offset);
    }

    pub fn remove_breakpoint(&mut self, offset: usize) {
        self.breakpoints.remove(&offset);
    }

    pub fn has_breakpoint(&self, offset: usize) -> bool {
        self.breakpoints.contains(&offset)
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize project state")?;
        fs::write(path, json)
            .context("Failed to write project file")?;
        Ok(())
    }

    pub fn load_from_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let contents = fs::read_to_string(path)
            .context("Failed to read project file")?;
        let state: ProjectState = serde_json::from_str(&contents)
            .context("Failed to parse project file")?;
        
        *self = state;
        Ok(())
    }

    pub fn to_json(&self) -> Result<serde_json::Value> {
        Ok(serde_json::to_value(self)?)
    }
}

impl Default for ProjectState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_comment() {
        let mut state = ProjectState::new();
        state.add_comment(0x100, 4, "Test comment".to_string());
        assert_eq!(state.comments.len(), 1);
        
        let comment = state.get_comment_at(0x101);
        assert!(comment.is_some());
        assert_eq!(comment.unwrap().text, "Test comment");
    }

    #[test]
    fn test_breakpoints() {
        let mut state = ProjectState::new();
        state.add_breakpoint(0x1000);
        assert!(state.has_breakpoint(0x1000));
        
        state.remove_breakpoint(0x1000);
        assert!(!state.has_breakpoint(0x1000));
    }
}
