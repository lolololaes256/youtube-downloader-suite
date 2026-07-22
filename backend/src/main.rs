use axum::{
    body::Body,
    extract::{Json, Path},
    http::{header, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::fs;
use tokio::process::Command;
use tokio_util::io::ReaderStream;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Deserialize)]
struct DownloadRequest {
    url: String,
    format: String,
}

#[derive(Serialize)]
struct DownloadResponse {
    success: bool,
    message: String,
    download_url: Option<String>,
    details: Option<String>,
}

#[tokio::main]
async fn main() {
    let _ = fs::remove_dir_all("downloads").await;
    fs::create_dir_all("downloads").await.unwrap();

    let cors = CorsLayer::new()
        .allow_origin("*".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::POST, Method::GET, Method::OPTIONS])
        .allow_headers([
            axum::http::header::ORIGIN,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
        ]);

    let app = Router::new()
        .route("/test", get(|| async { "test" }))
        .route("/api/prepare", post(handle_prepare))
        .route("/api/download/:folder/:filename", get(serve_file))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Downloader Rust backend humming on port 3000");
    axum::serve(listener, app).await.unwrap();
}

async fn handle_prepare(
    Json(payload): Json<DownloadRequest>,
) -> (StatusCode, Json<DownloadResponse>) {
    if payload.url.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(DownloadResponse {
                success: false,
                message: "YouTube URL is required".to_string(),
                download_url: None,
                details: None,
            }),
        );
    }

    let audio_formats = ["mp3", "m4a", "webm", "aac", "flac", "opus", "ogg", "wav"];
    let video_formats = ["144", "240", "360", "480", "720", "1080", "1440", "4k"];

    let session_id = Uuid::new_v4().to_string();
    let out_dir = format!("downloads/{}", session_id);
    fs::create_dir_all(&out_dir).await.unwrap();

    let output_template = format!("{}/%(title)s.%(ext)s", out_dir);

    let ytdlp_binary = if std::path::Path::new("./yt-dlp").exists() {
        "./yt-dlp"
    } else {
        "yt-dlp"
    };

    let mut args: Vec<String> = vec!["-o".to_string(), output_template];

    if audio_formats.contains(&payload.format.as_str()) {
        args.extend(vec![
            "-f".to_string(),
            "bestaudio".to_string(),
            "--extract-audio".to_string(),
            "--audio-format".to_string(),
            payload.format.clone(),
        ]);
    } else if video_formats.contains(&payload.format.as_str()) {
        if payload.format == "4k" {
            args.extend(vec![
                "-f".to_string(),
                "bestvideo[height<=2160]+bestaudio/best[height<=2160]".to_string(),
                "--merge-output-format".to_string(),
                "webm".to_string(),
            ]);
        } else {
            args.extend(vec![
                "-f".to_string(),
                format!(
                    "bestvideo[height<={}]+bestaudio/best[height<={}]",
                    payload.format, payload.format
                ),
                "--merge-output-format".to_string(),
                "mp4".to_string(),
            ]);
        }
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(DownloadResponse {
                success: false,
                message: format!("Unsupported format type: {}", payload.format),
                download_url: None,
                details: None,
            }),
        );
    }

    args.push(payload.url);
    println!("Running yt-dlp...");

    let child = Command::new(ytdlp_binary)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    match child {
        Ok(child_process) => {
            let output = child_process.wait_with_output().await.unwrap();
            
            if !output.status.success() {
                let stderr_string = String::from_utf8_lossy(&output.stderr).to_string();
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(DownloadResponse {
                        success: false,
                        message: "Download failed".to_string(),
                        download_url: None,
                        details: Some(stderr_string.trim().to_string()),
                    }),
                );
            }

            let mut read_dir = fs::read_dir(&out_dir).await.unwrap();
            
            if let Some(entry) = read_dir.next_entry().await.unwrap() {
                let file_name = entry.file_name().into_string().unwrap();
                let encoded_file_name = urlencoding::encode(&file_name).into_owned();

                let cleanup_dir = out_dir.clone();
                tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(600)).await;
                if let Err(e) = fs::remove_dir_all(&cleanup_dir).await {
                        eprintln!("Failed to clean up directory {}: {}", cleanup_dir, e);
                    } else {
                        println!("Successfully cleaned up expired session: {}", cleanup_dir);
                    }
                });
                let download_url = format!(
                    "http://localhost:3000/api/download/{}/{}",
                    session_id, encoded_file_name
                );
                
                (
                    StatusCode::OK,
                    Json(DownloadResponse {
                        success: true,
                        message: "Processing complete. Starting download...".to_string(),
                        download_url: Some(download_url),
                        details: None,
                    }),
                )
            } else {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(DownloadResponse {
                        success: false,
                        message: "File not found after processing".to_string(),
                        download_url: None,
                        details: None,
                    }),
                )
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(DownloadResponse {
                success: false,
                message: "Failed to start yt-dlp process".to_string(),
                download_url: None,
                details: Some(e.to_string()),
            }),
        ),
    }
}

async fn serve_file(Path((folder, filename)): Path<(String, String)>) -> impl IntoResponse {
    let decoded_filename = match urlencoding::decode(&filename) {
        Ok(decoded) => decoded.into_owned(),
        Err(_) => return Err((StatusCode::BAD_REQUEST, "Invalid file name encoding".to_string())),
    };

    let file_path = format!("downloads/{}/{}", folder, decoded_filename);

    let file = match fs::File::open(&file_path).await {
        Ok(file) => file,
        Err(_) => return Err((StatusCode::NOT_FOUND, "File not found".to_string())),
    };

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{}\"", decoded_filename)).unwrap(),
    );

    Ok((headers, body))
}