use axum::{
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::{Html, Json},
    routing::{get, post},
    Router,
};
use serde::{Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};
use std::sync::Arc;
use tokio::fs;
use tokio::process::Command;
use tokio::sync::Mutex;
use tokio::time::sleep;
use uuid::Uuid;

type AppState = Arc<Mutex<ServerState>>;

struct ServerState {
    /// id -> (midi_bytes, xml_bytes, original_audio_bytes)
    outputs: HashMap<String, (Vec<u8>, Vec<u8>, Vec<u8>)>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self { outputs: HashMap::new() }
    }
}

#[derive(Serialize)]
struct TranscribeResponse {
    ok: bool,
    id: Option<String>,
    note_count: Option<usize>,
    error: Option<String>,
}

async fn transcribe(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<TranscribeResponse> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut file_name: Option<String> = None;
    let mut format = String::from("both");

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            file_name = field.file_name().map(|s| s.to_string());
            file_bytes = Some(field.bytes().await.unwrap_or_default().to_vec());
        } else if name == "format" {
            format = field.text().await.unwrap_or_else(|_| "both".to_string());
        }
    }

    let bytes = match file_bytes {
        Some(b) if !b.is_empty() => b,
        _ => return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some("Aucun fichier fourni".into()) }),
    };

    let temp_dir = std::env::temp_dir().join("midinote-server");
    let _ = fs::create_dir_all(&temp_dir).await;

    let id = Uuid::new_v4().to_string();
    // Garder l'extension originale pour que audio2midi puisse distinguer WAV/MP3
    let ext = file_name
        .as_deref()
        .and_then(|n| n.rsplit('.').next())
        .unwrap_or("wav");
    let input_path = temp_dir.join(format!("{}.{}", id, ext));
    let output_base = temp_dir.join(format!("{}", id));

    if let Err(e) = fs::write(&input_path, &bytes).await {
        return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some(format!("Écriture fichier: {}", e)) });
    }

    let exe = match find_audio2midi_exe() {
        Some(e) => e,
        None => return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some("audio2midi.exe introuvable".into()) }),
    };

    let mut cmd = Command::new(&exe);
    cmd.arg(&input_path).arg(&output_base).arg(&format)
       .stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some(format!("Lancement audio2midi: {}", e)) }),
    };

    let start = std::time::Instant::now();
    let timeout = Duration::from_secs(180);
    loop {
        if let Ok(Some(_status)) = child.try_wait() {
            break;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some("audio2midi: timeout (180s dépassé)".into()) });
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    let output = match child.wait_with_output().await {
        Ok(o) => o,
        Err(e) => return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some(format!("Lecture sortie audio2midi: {}", e)) }),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Json(TranscribeResponse { ok: false, id: None, note_count: None, error: Some(format!("audio2midi: {}", stderr)) });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let note_count = stdout.split_whitespace()
        .find(|s| s.chars().all(|c| c.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);

    let mut midi_bytes: Option<Vec<u8>> = None;
    let mut xml_bytes: Option<Vec<u8>> = None;

    let midi_path = output_base.with_extension("mid");
    let xml_path = output_base.with_extension("xml");

    if format == "midi" || format == "both" {
        if let Ok(d) = fs::read(&midi_path).await { midi_bytes = Some(d); }
    }
    if format == "xml" || format == "both" {
        if let Ok(d) = fs::read(&xml_path).await { xml_bytes = Some(d); }
    }

    {
        let mut state = state.lock().await;
        if midi_bytes.is_some() || xml_bytes.is_some() {
            state.outputs.insert(id.clone(), (midi_bytes.unwrap_or_default(), xml_bytes.unwrap_or_default(), bytes.clone()));
        }
    }

    let _ = fs::remove_file(&input_path).await;

    Json(TranscribeResponse {
        ok: true,
        id: Some(id),
        note_count: Some(note_count),
        error: None,
    })
}

async fn download(
    State(state): State<AppState>,
    Path((id, r#type)): Path<(String, String)>,
) -> Result<axum::response::Response, StatusCode> {
    let (bytes, mime, filename) = {
        let state = state.lock().await;
        let entry = match state.outputs.get(&id) {
            Some(e) => e,
            None => return Err(StatusCode::NOT_FOUND),
        };
        match r#type.as_str() {
            "midi" => (entry.0.clone(), "audio/midi".to_string(), "transcription.mid".to_string()),
            "xml" => (entry.1.clone(), "application/xml".to_string(), "transcription.xml".to_string()),
            _ => return Err(StatusCode::NOT_FOUND),
        }
    };

    if bytes.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(axum::response::Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", filename))
        .body(axum::body::Body::from(bytes))
        .unwrap())
}

async fn audio(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<axum::response::Response, StatusCode> {
    let state = state.lock().await;
    let entry = match state.outputs.get(&id) {
        Some(e) => e,
        None => return Err(StatusCode::NOT_FOUND),
    };
    let bytes = entry.2.clone();
    drop(state);

    if bytes.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Détecter le MIME selon l'extension (par défaut octet-stream)
    let mime = "audio/mpeg".to_string();

    Ok(axum::response::Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .body(axum::body::Body::from(bytes))
        .unwrap())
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

#[tokio::main]
async fn main() {
    // Charger le HTML embarqué
    let html = include_str!("../static/index.html").to_string();
    eprintln!("[MidiNote] HTML chargé, {} octets", html.len());

    let state = AppState::new(Mutex::new(ServerState::default()));

    let app = Router::new()
        .route("/", get(move || { let h = html.clone(); async move { Html(h) } }))
        .route("/transcribe", post(transcribe))
        .route("/download/:id/:type", get(download))
        .route("/audio/:id", get(audio))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8081").await.unwrap();
    eprintln!("[MidiNote] Serveur démarré sur http://127.0.0.1:8081");
    println!("MidiNote server listening on http://127.0.0.1:8081");

    axum::serve(listener, app).await.unwrap();
}
