//! 轻量级内置视频播放器后端：
//! - 惰性启动仅绑定 `127.0.0.1:0` 的极简 HTTP/1.1 流媒体服务（随机 128-bit Token +
//!   注册式 `media_id` 映射，绝不在 URL 中接收任意磁盘路径）；
//! - 原生格式（MP4/MOV/M4V/MP3/M4A/WAV 等）通过完整 `HEAD` + `Range` / `206 Partial Content`
//!   零转码直放；
//! - 非原生格式（MKV/AVI/FLV/WMV/TS/HEVC 等）按需调用已有 FFmpeg 输出 fragmented MP4
//!   （`frag_keyframe+empty_moov+default_base_moof`）实时流，支持 `-ss` 跳转与断管自动终止子进程。

use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::commands::video::{
    bg_command, probe_video_blocking, resolve_active_ffmpeg_path, terminate_process_by_pid,
    VideoProbeInfo,
};

const MAX_REGISTERED_MEDIA: usize = 64;
const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone)]
pub struct RegisteredMedia {
    pub path: PathBuf,
    pub mime_type: String,
    pub has_video: bool,
    pub has_audio: bool,
}

#[derive(Default)]
pub struct MediaRegistry {
    entries: HashMap<String, RegisteredMedia>,
    order: VecDeque<String>,
}

impl MediaRegistry {
    fn insert(&mut self, id: String, media: RegisteredMedia) {
        if !self.entries.contains_key(&id) {
            self.order.push_back(id.clone());
        }
        self.entries.insert(id, media);
        while self.order.len() > MAX_REGISTERED_MEDIA {
            if let Some(old_id) = self.order.pop_front() {
                self.entries.remove(&old_id);
            }
        }
    }

    fn get(&self, id: &str) -> Option<RegisteredMedia> {
        self.entries.get(id).cloned()
    }

    fn remove(&mut self, id: &str) {
        self.entries.remove(id);
    }
}

pub type ActiveStreamMap = Arc<Mutex<HashMap<String, Vec<u32>>>>;

struct LocalMediaServer {
    addr: SocketAddr,
    token: String,
}

#[derive(Default)]
pub struct VideoPlayerState {
    server: Mutex<Option<LocalMediaServer>>,
    registry: Arc<Mutex<MediaRegistry>>,
    active_streams: ActiveStreamMap,
}

impl VideoPlayerState {
    fn ensure_server(&self) -> Result<(SocketAddr, String), String> {
        let mut guard = self.server.lock().map_err(|e| e.to_string())?;
        if let Some(ref srv) = *guard {
            return Ok((srv.addr, srv.token.clone()));
        }

        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|e| format!("启动本地媒体流服务失败: {e}"))?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let token = uuid::Uuid::new_v4().simple().to_string();

        let srv_token = token.clone();
        let registry = Arc::clone(&self.registry);
        let active_streams = Arc::clone(&self.active_streams);

        std::thread::Builder::new()
            .name("tbox-video-player-httpd".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    let Ok(conn) = stream else {
                        continue;
                    };
                    let tok = srv_token.clone();
                    let reg = Arc::clone(&registry);
                    let streams = Arc::clone(&active_streams);
                    std::thread::spawn(move || {
                        let _ = handle_connection(conn, &tok, &reg, &streams);
                    });
                }
            })
            .map_err(|e| format!("启动媒体流监听线程失败: {e}"))?;

        *guard = Some(LocalMediaServer {
            addr,
            token: token.clone(),
        });
        Ok((addr, token))
    }

    /// 应用退出时清理全部进行中的 FFmpeg 实时转流子进程。
    pub fn shutdown(&self) {
        if let Ok(mut map) = self.active_streams.lock() {
            for pids in map.values() {
                for &pid in pids {
                    terminate_process_by_pid(pid);
                }
            }
            map.clear();
        }
    }
}

fn kill_streams_for(active_streams: &ActiveStreamMap, media_id: &str) {
    if let Ok(mut map) = active_streams.lock() {
        if let Some(pids) = map.remove(media_id) {
            for pid in pids {
                terminate_process_by_pid(pid);
            }
        }
    }
}

fn register_stream_pid(active_streams: &ActiveStreamMap, media_id: &str, pid: u32) {
    if let Ok(mut map) = active_streams.lock() {
        map.entry(media_id.to_string()).or_default().push(pid);
    }
}

fn unregister_stream_pid(active_streams: &ActiveStreamMap, media_id: &str, pid: u32) {
    if let Ok(mut map) = active_streams.lock() {
        if let Some(pids) = map.get_mut(media_id) {
            pids.retain(|&p| p != pid);
            if pids.is_empty() {
                map.remove(media_id);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 播放模式判定与参数构建
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSession {
    pub media_id: String,
    pub path: String,
    pub file_name: String,
    pub mode: String,
    pub engine: String,
    pub reason: String,
    pub stream_url: String,
    pub transcode_url: String,
    pub ffmpeg_ready: bool,
    pub mime_type: String,
    pub probe: VideoProbeInfo,
}

fn mime_type_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "flv" => "video/x-flv",
        "wmv" => "video/x-ms-wmv",
        "ts" | "mts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "m4a" | "aac" => "audio/mp4",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

pub fn decide_playback_mode(
    probe: &VideoProbeInfo,
    force_transcode: bool,
) -> (&'static str, &'static str, &'static str) {
    if force_transcode {
        return ("transcode", "server", "强制 FFmpeg 实时转码");
    }

    let ext = Path::new(&probe.path)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let vcodec = probe
        .video_codec
        .as_deref()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let acodec = probe
        .audio_codec
        .as_deref()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    // 原生音频直放
    if vcodec.is_empty() && matches!(ext.as_str(), "mp3" | "m4a" | "wav" | "aac") {
        return ("direct", "native", "原生音频直放");
    }

    let audio_native_mp4 = acodec.is_empty()
        || matches!(
            acodec.as_str(),
            "aac" | "mp3" | "alac" | "flac" | "pcm_s16le" | "pcm_s16be"
        );

    // 原生视频容器：MP4 / M4V / MOV
    if matches!(ext.as_str(), "mp4" | "m4v" | "mov") {
        #[cfg(target_os = "macos")]
        let video_native = matches!(vcodec.as_str(), "h264" | "hevc" | "h265");
        #[cfg(not(target_os = "macos"))]
        let video_native = vcodec == "h264";

        if video_native && audio_native_mp4 {
            return ("direct", "native", "原生直放");
        }
    }

    // 非 macOS 下 WebM 原生直放
    #[cfg(not(target_os = "macos"))]
    if ext == "webm"
        && matches!(vcodec.as_str(), "vp8" | "vp9" | "av1")
        && (acodec.is_empty() || matches!(acodec.as_str(), "opus" | "vorbis"))
    {
        return ("direct", "native", "原生 WebM 直放");
    }

    // 非原生容器但视频流本身是 H.264 -> 仅换封装 + 音频转 AAC（近零 CPU）
    if vcodec == "h264" {
        return ("remux", "server", "FFmpeg 极速无损换封装");
    }

    ("transcode", "server", "FFmpeg 实时转流")
}

pub fn build_stream_ffmpeg_args(
    input_path: &Path,
    mode: &str,
    start_secs: f64,
    has_video: bool,
    has_audio: bool,
) -> Vec<String> {
    let mut args = vec![
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
    ];

    if start_secs.is_finite() && start_secs > 0.05 {
        args.push("-ss".to_string());
        args.push(format!("{start_secs:.3}"));
    }

    args.push("-i".to_string());
    args.push(input_path.to_string_lossy().into_owned());

    if !has_video {
        args.extend([
            "-vn".to_string(),
            "-c:a".to_string(),
            "aac".to_string(),
            "-b:a".to_string(),
            "192k".to_string(),
            "-ac".to_string(),
            "2".to_string(),
        ]);
    } else if mode == "remux" {
        args.extend(["-map".to_string(), "0:v:0".to_string(), "-c:v".to_string(), "copy".to_string()]);
        if has_audio {
            args.extend([
                "-map".to_string(),
                "0:a:0?".to_string(),
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                "192k".to_string(),
                "-ac".to_string(),
                "2".to_string(),
            ]);
        } else {
            args.push("-an".to_string());
        }
    } else {
        args.extend([
            "-map".to_string(),
            "0:v:0".to_string(),
            "-vf".to_string(),
            "scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string(),
            "-c:v".to_string(),
            "libx264".to_string(),
            "-profile:v".to_string(),
            "high".to_string(),
            "-level:v".to_string(),
            "4.1".to_string(),
            "-preset".to_string(),
            "ultrafast".to_string(),
            "-tune".to_string(),
            "zerolatency".to_string(),
            "-crf".to_string(),
            "23".to_string(),
            "-pix_fmt".to_string(),
            "yuv420p".to_string(),
            "-g".to_string(),
            "48".to_string(),
        ]);
        if has_audio {
            args.extend([
                "-map".to_string(),
                "0:a:0?".to_string(),
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                "160k".to_string(),
                "-ac".to_string(),
                "2".to_string(),
            ]);
        } else {
            args.push("-an".to_string());
        }
    }

    args.extend([
        "-movflags".to_string(),
        "frag_keyframe+empty_moov+default_base_moof".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        "pipe:1".to_string(),
    ]);
    args
}

// ---------------------------------------------------------------------------
// HTTP/1.1 本地流服务实现
// ---------------------------------------------------------------------------

pub fn parse_http_range(header_val: &str, total: u64) -> Result<(u64, u64), ()> {
    if total == 0 {
        return Err(());
    }
    let trimmed = header_val.trim();
    let spec = trimmed
        .strip_prefix("bytes=")
        .or_else(|| trimmed.strip_prefix("BYTES="))
        .ok_or(())?
        .split(',')
        .next()
        .ok_or(())?
        .trim();

    let (start_s, end_s) = spec.split_once('-').ok_or(())?;
    if start_s.is_empty() {
        // bytes=-SUFFIX
        let suffix: u64 = end_s.trim().parse().map_err(|_| ())?;
        if suffix == 0 {
            return Err(());
        }
        let start = total.saturating_sub(suffix);
        return Ok((start, total - 1));
    }

    let start: u64 = start_s.trim().parse().map_err(|_| ())?;
    if start >= total {
        return Err(());
    }
    let end = if end_s.trim().is_empty() {
        total - 1
    } else {
        let parsed: u64 = end_s.trim().parse().map_err(|_| ())?;
        if parsed < start {
            return Err(());
        }
        parsed.min(total - 1)
    };
    Ok((start, end))
}

fn write_simple_response(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nAccess-Control-Allow-Origin: *\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(header.as_bytes())
}

fn parse_query_params(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.to_string(), v.to_string());
        }
    }
    map
}

fn handle_connection(
    mut stream: TcpStream,
    expected_token: &str,
    registry: &Arc<Mutex<MediaRegistry>>,
    active_streams: &ActiveStreamMap,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut total_bytes = request_line.len();

    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        total_bytes += n;
        if total_bytes > MAX_HTTP_HEADER_BYTES {
            return write_simple_response(&mut stream, "431 Request Header Fields Too Large", "Header too large");
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("");

    if method == "OPTIONS" {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, HEAD, OPTIONS\r\nAccess-Control-Allow-Headers: Range, Content-Type\r\nConnection: close\r\n\r\n";
        return stream.write_all(resp.as_bytes());
    }

    if method != "GET" && method != "HEAD" {
        return write_simple_response(&mut stream, "405 Method Not Allowed", "Method not allowed");
    }

    let (path_part, query_part) = raw_target
        .split_once('?')
        .unwrap_or((raw_target, ""));
    let segments: Vec<&str> = path_part.trim_start_matches('/').split('/').collect();
    if segments.len() != 3 {
        return write_simple_response(&mut stream, "404 Not Found", "Not found");
    }

    let kind = segments[0];
    let token = segments[1];
    let media_id = segments[2];

    if token != expected_token {
        return write_simple_response(&mut stream, "403 Forbidden", "Forbidden");
    }

    let media = {
        let reg = registry.lock().map_err(|_| std::io::Error::other("registry lock poisoned"))?;
        reg.get(media_id)
    };
    let Some(media) = media else {
        return write_simple_response(&mut stream, "404 Not Found", "Media not found");
    };

    match kind {
        "media" => serve_direct_file(&mut stream, method == "HEAD", &media, headers.get("range").map(String::as_str)),
        "transcode" => {
            if method == "HEAD" {
                let ctype = if media.has_video { "video/mp4" } else { "audio/mp4" };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
                );
                return stream.write_all(resp.as_bytes());
            }
            let params = parse_query_params(query_part);
            let mode = params.get("mode").map(String::as_str).unwrap_or("transcode");
            let start_secs: f64 = params
                .get("start")
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.0)
                .unwrap_or(0.0);
            serve_ffmpeg_stream(&mut stream, media_id, &media, mode, start_secs, active_streams)
        }
        _ => write_simple_response(&mut stream, "404 Not Found", "Not found"),
    }
}

fn serve_direct_file(
    stream: &mut TcpStream,
    head_only: bool,
    media: &RegisteredMedia,
    range_header: Option<&str>,
) -> std::io::Result<()> {
    let mut file = match File::open(&media.path) {
        Ok(f) => f,
        Err(_) => return write_simple_response(stream, "404 Not Found", "File missing"),
    };
    let total = file.metadata()?.len();

    if total == 0 {
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: 0\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            media.mime_type
        );
        return stream.write_all(head.as_bytes());
    }

    let (status_line, start, end, content_range_hdr) = if let Some(rh) = range_header {
        match parse_http_range(rh, total) {
            Ok((s, e)) => (
                "HTTP/1.1 206 Partial Content",
                s,
                e,
                format!("Content-Range: bytes {s}-{e}/{total}\r\n"),
            ),
            Err(()) => {
                let resp = format!(
                    "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n"
                );
                return stream.write_all(resp.as_bytes());
            }
        }
    } else {
        ("HTTP/1.1 200 OK", 0, total - 1, String::new())
    };

    let len = end - start + 1;
    let header = format!(
        "{status_line}\r\nContent-Type: {}\r\n{content_range_hdr}Content-Length: {len}\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        media.mime_type
    );
    stream.write_all(header.as_bytes())?;

    if head_only {
        return Ok(());
    }

    file.seek(SeekFrom::Start(start))?;
    let mut remaining = len;
    let mut buf = [0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let n = file.read(&mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        stream.write_all(&buf[..n])?;
        remaining -= n as u64;
    }
    Ok(())
}

fn serve_ffmpeg_stream(
    stream: &mut TcpStream,
    media_id: &str,
    media: &RegisteredMedia,
    mode: &str,
    start_secs: f64,
    active_streams: &ActiveStreamMap,
) -> std::io::Result<()> {
    let Some(ffmpeg_path) = resolve_active_ffmpeg_path() else {
        return write_simple_response(stream, "503 Service Unavailable", "FFmpeg not available");
    };

    // 同一媒体开启新流前立即清理旧 FFmpeg 进程，防止连续拖拽堆积
    kill_streams_for(active_streams, media_id);

    let effective_mode = if mode == "remux" { "remux" } else { "transcode" };
    let args = build_stream_ffmpeg_args(
        &media.path,
        effective_mode,
        start_secs,
        media.has_video,
        media.has_audio,
    );

    let mut child = match bg_command(&ffmpeg_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return write_simple_response(stream, "500 Internal Server Error", &format!("Spawn ffmpeg failed: {e}"));
        }
    };

    let pid = child.id();
    register_stream_pid(active_streams, media_id, pid);

    let ctype = if media.has_video { "video/mp4" } else { "audio/mp4" };
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nTransfer-Encoding: chunked\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    if let Err(e) = stream.write_all(header.as_bytes()) {
        let _ = child.kill();
        let _ = child.wait();
        unregister_stream_pid(active_streams, media_id, pid);
        return Err(e);
    }

    let mut aborted = false;
    if let Some(mut stdout) = child.stdout.take() {
        let mut buf = [0u8; 32 * 1024];
        loop {
            match stdout.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let chunk_head = format!("{n:x}\r\n");
                    if stream.write_all(chunk_head.as_bytes()).is_err()
                        || stream.write_all(&buf[..n]).is_err()
                        || stream.write_all(b"\r\n").is_err()
                    {
                        aborted = true;
                        break;
                    }
                }
                Err(_) => {
                    aborted = true;
                    break;
                }
            }
        }
    }

    if aborted {
        let _ = child.kill();
    } else {
        let _ = stream.write_all(b"0\r\n\r\n");
        let _ = stream.flush();
    }
    let _ = child.wait();
    unregister_stream_pid(active_streams, media_id, pid);
    Ok(())
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn prepare_video_playback(
    state: State<'_, VideoPlayerState>,
    path: String,
    force_transcode: Option<bool>,
) -> Result<PlaybackSession, String> {
    let trimmed = path.trim().to_string();
    if trimmed.is_empty() {
        return Err("媒体文件路径不能为空".to_string());
    }
    let path_buf = PathBuf::from(&trimmed);
    if !path_buf.is_file() {
        return Err(format!("文件不存在: {}", path_buf.display()));
    }

    let (addr, token) = state.ensure_server()?;
    let registry = Arc::clone(&state.registry);
    let force = force_transcode.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || {
        let probe = probe_video_blocking(&trimmed)?;
        let ffmpeg_ready = resolve_active_ffmpeg_path().is_some();
        let (mode, engine, reason) = decide_playback_mode(&probe, force);

        let mime_type = mime_type_for_path(&path_buf).to_string();
        let has_video = probe.video_codec.is_some();
        let has_audio = probe.audio_codec.is_some() || !has_video;

        let media_id = uuid::Uuid::new_v4().simple().to_string();
        {
            let mut reg = registry.lock().map_err(|e| e.to_string())?;
            reg.insert(
                media_id.clone(),
                RegisteredMedia {
                    path: path_buf.clone(),
                    mime_type: mime_type.clone(),
                    has_video,
                    has_audio,
                },
            );
        }

        let base = format!("http://127.0.0.1:{}", addr.port());
        let direct_url = format!("{base}/media/{token}/{media_id}");
        let transcode_url = format!("{base}/transcode/{token}/{media_id}?mode=transcode");
        let stream_url = match mode {
            "direct" => direct_url,
            "remux" => format!("{base}/transcode/{token}/{media_id}?mode=remux"),
            _ => transcode_url.clone(),
        };

        Ok(PlaybackSession {
            media_id,
            path: trimmed,
            file_name: probe.file_name.clone(),
            mode: mode.to_string(),
            engine: engine.to_string(),
            reason: reason.to_string(),
            stream_url,
            transcode_url,
            ffmpeg_ready,
            mime_type,
            probe,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn release_video_playback(
    state: State<'_, VideoPlayerState>,
    media_id: String,
) -> Result<(), String> {
    let id = media_id.trim();
    if id.is_empty() {
        return Ok(());
    }
    kill_streams_for(&state.active_streams, id);
    if let Ok(mut reg) = state.registry.lock() {
        reg.remove(id);
    }
    Ok(())
}

#[tauri::command]
pub async fn pick_playable_media_files(window: WebviewWindow) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择视频或音频文件")
            .add_filter(
                "媒体文件",
                &[
                    "mp4", "mov", "mkv", "avi", "webm", "flv", "wmv", "m4v", "ts", "mts", "3gp",
                    "mp3", "m4a", "wav", "flac", "aac", "ogg",
                ],
            )
            .add_filter("所有文件", &["*"])
            .blocking_pick_files();

        let Some(files) = picked else {
            return Ok(Vec::new());
        };
        let mut out = Vec::with_capacity(files.len());
        for f in files {
            let p = f.into_path().map_err(|e| e.to_string())?;
            out.push(p.to_string_lossy().into_owned());
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------
// 单元测试与回环集成测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn sample_probe(path: &str, vcodec: Option<&str>, acodec: Option<&str>) -> VideoProbeInfo {
        VideoProbeInfo {
            path: path.to_string(),
            file_name: "sample".to_string(),
            size_bytes: 1024,
            format_name: None,
            duration_secs: Some(10.0),
            width: Some(1280),
            height: Some(720),
            video_codec: vcodec.map(String::from),
            audio_codec: acodec.map(String::from),
            fps: Some(30.0),
            bitrate_kbps: Some(1000),
            probe_source: "ffmpeg".to_string(),
        }
    }

    #[test]
    fn parse_http_range_cases() {
        assert_eq!(parse_http_range("bytes=0-1", 100), Ok((0, 1)));
        assert_eq!(parse_http_range("bytes=10-", 100), Ok((10, 99)));
        assert_eq!(parse_http_range("bytes=-5", 100), Ok((95, 99)));
        assert_eq!(parse_http_range("bytes=50-500", 100), Ok((50, 99)));
        assert!(parse_http_range("bytes=100-105", 100).is_err());
        assert!(parse_http_range("bytes=50-10", 100).is_err());
        assert!(parse_http_range("bytes=0-1", 0).is_err());
    }

    #[test]
    fn decide_playback_mode_matrix() {
        assert_eq!(
            decide_playback_mode(&sample_probe("/a/v.mp4", Some("h264"), Some("aac")), false).0,
            "direct"
        );
        assert_eq!(
            decide_playback_mode(&sample_probe("/a/v.mp4", Some("h264"), Some("aac")), true).0,
            "transcode"
        );
        assert_eq!(
            decide_playback_mode(&sample_probe("/a/v.mkv", Some("h264"), Some("ac3")), false).0,
            "remux"
        );
        assert_eq!(
            decide_playback_mode(&sample_probe("/a/v.avi", Some("mpeg4"), Some("mp3")), false).0,
            "transcode"
        );
        assert_eq!(
            decide_playback_mode(&sample_probe("/a/s.mp3", None, Some("mp3")), false).0,
            "direct"
        );
    }

    #[test]
    fn build_stream_args_places_ss_before_input() {
        let args = build_stream_ffmpeg_args(Path::new("/tmp/a.mkv"), "transcode", 12.5, true, true);
        let ss_idx = args.iter().position(|x| x == "-ss").unwrap();
        let i_idx = args.iter().position(|x| x == "-i").unwrap();
        assert!(ss_idx < i_idx);
        assert!(args.contains(&"scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string()));
        assert!(args.contains(&"frag_keyframe+empty_moov+default_base_moof".to_string()));

        let remux = build_stream_ffmpeg_args(Path::new("/tmp/a.mkv"), "remux", 0.0, true, false);
        assert!(!remux.contains(&"-ss".to_string()));
        assert!(remux.contains(&"copy".to_string()));
        assert!(remux.contains(&"-an".to_string()));
    }

    fn send_http(addr: SocketAddr, req: &str) -> Vec<u8> {
        let mut conn = TcpStream::connect(addr).unwrap();
        conn.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        conn.read_to_end(&mut buf).unwrap();
        buf
    }

    fn decode_chunked_body(raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut pos = 0;
        while pos < raw.len() {
            let Some(rel_end) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
                break;
            };
            let size_str = std::str::from_utf8(&raw[pos..pos + rel_end]).unwrap().trim();
            let size = usize::from_str_radix(size_str, 16).unwrap();
            pos += rel_end + 2;
            if size == 0 {
                break;
            }
            out.extend_from_slice(&raw[pos..pos + size]);
            pos += size + 2;
        }
        out
    }

    #[test]
    fn loopback_server_range_security_and_ffmpeg_fmp4_stream() {
        let dir = std::env::temp_dir().join("tbox-video-player-test");
        let _ = fs::create_dir_all(&dir);
        let raw_file = dir.join("bytes.mp4");
        fs::write(&raw_file, b"0123456789ABCDEF").unwrap();

        let state = VideoPlayerState::default();
        let (addr, token) = state.ensure_server().unwrap();
        {
            let mut reg = state.registry.lock().unwrap();
            reg.insert(
                "m1".to_string(),
                RegisteredMedia {
                    path: raw_file.clone(),
                    mime_type: "video/mp4".to_string(),
                    has_video: true,
                    has_audio: false,
                },
            );
        }

        // 1. 错误 Token 返回 403
        let resp_403 = send_http(addr, &format!("GET /media/badtoken/m1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"));
        assert!(String::from_utf8_lossy(&resp_403).starts_with("HTTP/1.1 403"));

        // 2. 不存在 media_id 返回 404
        let resp_404 = send_http(addr, &format!("GET /media/{token}/missing HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"));
        assert!(String::from_utf8_lossy(&resp_404).starts_with("HTTP/1.1 404"));

        // 3. Range: bytes=0-1 返回 206 与精确 2 字节
        let resp_206 = send_http(
            addr,
            &format!("GET /media/{token}/m1 HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=0-1\r\n\r\n"),
        );
        let split = resp_206.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head_str = String::from_utf8_lossy(&resp_206[..split]);
        assert!(head_str.contains("206 Partial Content"));
        assert!(head_str.contains("Content-Range: bytes 0-1/16"));
        assert!(head_str.contains("Content-Length: 2"));
        assert_eq!(&resp_206[split + 4..], b"01");

        // 4. HEAD 只返回响应头
        let resp_head = send_http(
            addr,
            &format!("HEAD /media/{token}/m1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"),
        );
        let split_h = resp_head.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        assert_eq!(resp_head[split_h + 4..].len(), 0);

        // 5. 若系统有 FFmpeg，生成 .avi 与 .mkv 并验证 fMP4 实时转流包含 ftyp/moov/moof
        if let Some(ffmpeg) = resolve_active_ffmpeg_path() {
            for (ext, vcodec) in [("avi", "mpeg4"), ("mkv", "libx264")] {
                let sample = dir.join(format!("clip.{ext}"));
                let gen = bg_command(&ffmpeg)
                    .args([
                        "-hide_banner",
                        "-y",
                        "-f",
                        "lavfi",
                        "-i",
                        "testsrc=duration=1:size=320x240:rate=15",
                        "-f",
                        "lavfi",
                        "-i",
                        "sine=frequency=440:duration=1",
                        "-c:v",
                        vcodec,
                        "-c:a",
                        "aac",
                        "-shortest",
                    ])
                    .arg(&sample)
                    .output()
                    .unwrap();
                assert!(gen.status.success(), "生成 {ext} 测试文件失败");

                let mid = format!("stream-{ext}");
                {
                    let mut reg = state.registry.lock().unwrap();
                    reg.insert(
                        mid.clone(),
                        RegisteredMedia {
                            path: sample,
                            mime_type: "video/mp4".to_string(),
                            has_video: true,
                            has_audio: true,
                        },
                    );
                }

                let mode = if ext == "mkv" { "remux" } else { "transcode" };
                let resp = send_http(
                    addr,
                    &format!("GET /transcode/{token}/{mid}?mode={mode} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"),
                );
                let split_s = resp.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
                let header = String::from_utf8_lossy(&resp[..split_s]);
                assert!(header.contains("200 OK"), "{header}");
                assert!(header.contains("Transfer-Encoding: chunked"), "{header}");

                let body = decode_chunked_body(&resp[split_s + 4..]);
                assert!(body.windows(4).any(|w| w == b"ftyp"), "{ext} 缺少 ftyp");
                assert!(body.windows(4).any(|w| w == b"moov"), "{ext} 缺少 moov");
                assert!(body.windows(4).any(|w| w == b"moof"), "{ext} 缺少 moof");
            }
        }

        state.shutdown();
        let _ = fs::remove_dir_all(&dir);
    }
}
