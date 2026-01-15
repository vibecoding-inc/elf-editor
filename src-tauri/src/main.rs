// Prevents additional console window on Windows in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod binary;
mod elf_loader;
mod instruction;
mod qemu;
mod gdb_interface;
mod project;

use tauri::State;
use std::sync::Mutex;
use binary::BinaryBuffer;
use project::ProjectState;

// Tauri commands

#[tauri::command]
fn load_binary(path: String, state: State<Mutex<BinaryBuffer>>) -> Result<Vec<u8>, String> {
    let mut buffer = state.lock().map_err(|e| e.to_string())?;
    buffer.load_from_file(&path).map_err(|e| e.to_string())?;
    Ok(buffer.get_bytes().to_vec())
}

#[tauri::command]
fn get_binary_bytes(state: State<Mutex<BinaryBuffer>>) -> Result<Vec<u8>, String> {
    let buffer = state.lock().map_err(|e| e.to_string())?;
    Ok(buffer.get_bytes().to_vec())
}

#[tauri::command]
fn update_byte(offset: usize, value: u8, state: State<Mutex<BinaryBuffer>>) -> Result<(), String> {
    let mut buffer = state.lock().map_err(|e| e.to_string())?;
    buffer.update_byte(offset, value).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_bytes(offset: usize, values: Vec<u8>, state: State<Mutex<BinaryBuffer>>) -> Result<(), String> {
    let mut buffer = state.lock().map_err(|e| e.to_string())?;
    buffer.update_bytes(offset, &values).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_binary(path: String, state: State<Mutex<BinaryBuffer>>) -> Result<(), String> {
    let buffer = state.lock().map_err(|e| e.to_string())?;
    buffer.save_to_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn parse_elf(state: State<Mutex<BinaryBuffer>>) -> Result<serde_json::Value, String> {
    let buffer = state.lock().map_err(|e| e.to_string())?;
    elf_loader::parse_elf_info(buffer.get_bytes()).map_err(|e| e.to_string())
}

#[tauri::command]
fn disassemble_at(offset: usize, count: usize, state: State<Mutex<BinaryBuffer>>) -> Result<Vec<serde_json::Value>, String> {
    let buffer = state.lock().map_err(|e| e.to_string())?;
    instruction::disassemble_bytes(buffer.get_bytes(), offset, count).map_err(|e| e.to_string())
}

#[tauri::command]
fn assemble_instruction(mnemonic: String) -> Result<Vec<u8>, String> {
    instruction::assemble_instruction(&mnemonic).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_instruction_suggestions(prefix: String) -> Result<Vec<String>, String> {
    Ok(instruction::get_instruction_suggestions(&prefix))
}

#[tauri::command]
fn save_project(path: String, state: State<Mutex<ProjectState>>) -> Result<(), String> {
    let project = state.lock().map_err(|e| e.to_string())?;
    project.save_to_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_project(path: String, state: State<Mutex<ProjectState>>) -> Result<serde_json::Value, String> {
    let mut project = state.lock().map_err(|e| e.to_string())?;
    project.load_from_file(&path).map_err(|e| e.to_string())?;
    project.to_json().map_err(|e| e.to_string())
}

#[tauri::command]
fn add_comment(offset: usize, length: usize, comment: String, state: State<Mutex<ProjectState>>) -> Result<(), String> {
    let mut project = state.lock().map_err(|e| e.to_string())?;
    project.add_comment(offset, length, comment);
    Ok(())
}

#[tauri::command]
fn add_breakpoint(offset: usize, state: State<Mutex<ProjectState>>) -> Result<(), String> {
    let mut project = state.lock().map_err(|e| e.to_string())?;
    project.add_breakpoint(offset);
    Ok(())
}

#[tauri::command]
fn remove_breakpoint(offset: usize, state: State<Mutex<ProjectState>>) -> Result<(), String> {
    let mut project = state.lock().map_err(|e| e.to_string())?;
    project.remove_breakpoint(offset);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(BinaryBuffer::new()))
        .manage(Mutex::new(ProjectState::new()))
        .invoke_handler(tauri::generate_handler![
            load_binary,
            get_binary_bytes,
            update_byte,
            update_bytes,
            save_binary,
            parse_elf,
            disassemble_at,
            assemble_instruction,
            get_instruction_suggestions,
            save_project,
            load_project,
            add_comment,
            add_breakpoint,
            remove_breakpoint,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
