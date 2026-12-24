// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use base64::{Engine, engine::general_purpose};
use serde::{Deserialize, Serialize};
use tauri::generate_context;
use tauri::generate_handler;
use tauri::Builder;

#[derive(Debug, Serialize, Deserialize)]
pub struct TranscribeRequest {
    pub wav_bytes: Vec<u8>,
    pub format: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TranscribeResponse {
    pub success: bool,
    pub midi_base64: Option<String>,
    pub xml_base64: Option<String>,
    pub note_count: usize,
    pub error: Option<String>,
}

fn find_audio2midi_exe() -> Option<PathBuf> {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            let candidates = [
                dir.join("audio2midi.exe"),
                dir.join("resources").join("audio2midi.exe"),
                dir.join("..").join("audio2midi.exe"),
            ];
            for c in &candidates {
                if c.exists() {
                    return Some(c.clone());
                }
            }
        }
    }
    None
}

fn run_transcribe(wav_path: &Path, output_base: &Path, format: &str) -> Result<TranscribeResponse, String> {
    let exe = find_audio2midi_exe().ok_or_else(|| "audio2midi.exe introuvable dans l'application".to_string())?;

    let mut cmd = Command::new(&exe);
    cmd.arg(wav_path)
       .arg(output_base)
       .arg(format)
       .stdout(Stdio::piped())
       .stderr(Stdio::piped());

    let output = cmd.output().map_err(|e| format!("Échec du lancement: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("audio2midi erreur: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let note_count = stdout
        .split_whitespace()
        .find(|s| s.chars().all(|c| c.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);

    let mut response = TranscribeResponse {
        success: true,
        midi_base64: None,
        xml_base64: None,
        note_count,
        error: None,
    };

    match format {
        "midi" => {
            let midi_path = output_base.with_extension("mid");
            if midi_path.exists() {
                let data = fs::read(&midi_path).map_err(|e| format!("Lecture MIDI: {}", e))?;
                response.midi_base64 = Some(general_purpose::STANDARD.encode(&data));
            }
        }
        "xml" => {
            let xml_path = output_base.with_extension("xml");
            if xml_path.exists() {
                let data = fs::read(&xml_path).map_err(|e| format!("Lecture XML: {}", e))?;
                response.xml_base64 = Some(general_purpose::STANDARD.encode(&data));
            }
        }
        "both" => {
            let midi_path = output_base.with_extension("mid");
            let xml_path = output_base.with_extension("xml");
            if midi_path.exists() {
                let data = fs::read(&midi_path).map_err(|e| format!("Lecture MIDI: {}", e))?;
                response.midi_base64 = Some(general_purpose::STANDARD.encode(&data));
            }
            if xml_path.exists() {
                let data = fs::read(&xml_path).map_err(|e| format!("Lecture XML: {}", e))?;
                response.xml_base64 = Some(general_purpose::STANDARD.encode(&data));
            }
        }
        _ => return Err(format!("Format inconnu: {}", format)),
    }

    Ok(response)
}

#[tauri::command]
fn transcribe(request: TranscribeRequest) -> TranscribeResponse {
    let temp_dir = match std::env::temp_dir().join("midinote") {
        p if !p.exists() => {
            if let Err(e) = fs::create_dir_all(&p) {
                return TranscribeResponse {
                    success: false,
                    midi_base64: None,
                    xml_base64: None,
                    note_count: 0,
                    error: Some(format!("Création temp dir: {}", e)),
                };
            }
            p
        }
        p => p,
    };

    let wav_path = temp_dir.join("input.wav");
    let output_base = temp_dir.join("output");

    let _ = fs::remove_file(&wav_path);
    let _ = fs::remove_file(output_base.with_extension("mid"));
    let _ = fs::remove_file(output_base.with_extension("xml"));

    if let Err(e) = fs::write(&wav_path, &request.wav_bytes) {
        return TranscribeResponse {
            success: false,
            midi_base64: None,
            xml_base64: None,
            note_count: 0,
            error: Some(format!("Écriture WAV: {}", e)),
        };
    }

    match run_transcribe(&wav_path, &output_base, &request.format) {
        Ok(resp) => resp,
        Err(e) => TranscribeResponse {
            success: false,
            midi_base64: None,
            xml_base64: None,
            note_count: 0,
            error: Some(e),
        },
    }
}

#[tauri::command]
fn transcribe_from_path(path: String, format: String) -> TranscribeResponse {
    let path = Path::new(&path);
    if !path.exists() {
        return TranscribeResponse {
            success: false,
            midi_base64: None,
            xml_base64: None,
            note_count: 0,
            error: Some(format!("Fichier introuvable: {}", path.display())),
        };
    }

    let temp_dir = std::env::temp_dir().join("midinote");
    if let Err(e) = fs::create_dir_all(&temp_dir) {
        return TranscribeResponse {
            success: false,
            midi_base64: None,
            xml_base64: None,
            note_count: 0,
            error: Some(format!("Création temp dir: {}", e)),
        };
    }

    let output_base = temp_dir.join("output");
    let _ = fs::remove_file(output_base.with_extension("mid"));
    let _ = fs::remove_file(output_base.with_extension("xml"));

    match run_transcribe(path, &output_base, &format) {
        Ok(resp) => resp,
        Err(e) => TranscribeResponse {
            success: false,
            midi_base64: None,
            xml_base64: None,
            note_count: 0,
            error: Some(e),
        },
    }
}

#[tauri::command]
fn select_file() -> Result<String, String> {
    let file = rfd::FileDialog::new()
        .add_filter("Fichiers audio", &["wav", "mp3"])
        .pick_file();
    match file {
        Some(path) => Ok(path.to_string_lossy().to_string()),
        None => Err("Aucun fichier sélectionné".to_string()),
    }
}

#[tauri::command]
fn save_file(data: String, name: String, kind: String) -> Result<String, String> {
    let bytes = general_purpose::STANDARD
        .decode(data.as_bytes())
        .map_err(|e| format!("Décodage base64: {}", e))?;

    let (filter_name, ext) = match kind.as_str() {
        "midi" => ("Fichier MIDI", "mid"),
        "xml" => ("MusicXML", "xml"),
        _ => ("Fichier", "bin"),
    };

    let path = rfd::FileDialog::new()
        .set_file_name(&name)
        .add_filter(filter_name, &[ext])
        .save_file()
        .ok_or_else(|| "Enregistrement annulé".to_string())?;

    fs::write(&path, &bytes).map_err(|e| format!("Écriture: {}", e))?;
    Ok(path.to_string_lossy().to_string())
}

fn main() {
  Builder::default()
    .plugin(tauri_plugin_log::Builder::default().build())
    .invoke_handler(generate_handler![transcribe, transcribe_from_path, select_file, save_file])
    .run(generate_context!())
    .expect("Erreur au lancement de MidiNote");
}
