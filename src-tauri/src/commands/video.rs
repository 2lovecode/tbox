//! 视频格式转换后端模块：
//! - 优先探测并使用系统 FFmpeg（PATH / 常见安装路径 / Unix 登录 shell），缺失时支持
//!   按需下载集成到 `~/.toolbox/bin/ffmpeg`（支持镜像回退与自定义路径）；
//! - 支持 `ffprobe` 与无 `ffprobe` 时的 `ffmpeg -i` 元数据探测回退；
//! - 支持多格式转码、`-progress pipe:1` 实时进度、安全取消与残留清理、原生文件对话框。

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use flate2::read::GzDecoder;
use regex::Regex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const VIDEO_PREFS_FILE: &str = "video_converter.json";
const BIN_SUBDIR: &str = "bin";

pub const EVENT_CONVERT_PROGRESS: &str = "video://convert-progress";
pub const EVENT_FFMPEG_DOWNLOAD_PROGRESS: &str = "video://ffmpeg-download-progress";
pub const EVENT_FFMPEG_DOWNLOAD_SUCCEEDED: &str = "video://ffmpeg-download-succeeded";
pub const EVENT_FFMPEG_DOWNLOAD_FAILED: &str = "video://ffmpeg-download-failed";

const SUPPORTED_FORMATS: &[&str] = &["mp4", "mov", "mkv", "webm", "avi", "gif", "mp3", "m4a"];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub(crate) fn bg_command<S: AsRef<OsStr>>(program: S) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

// ---------------------------------------------------------------------------
// 偏好与运行时状态
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFfmpegPrefs {
    #[serde(default = "default_source_mode")]
    pub source_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_path: Option<String>,
}

fn default_source_mode() -> String {
    "auto".to_string()
}

impl Default for VideoFfmpegPrefs {
    fn default() -> Self {
        Self {
            source_mode: default_source_mode(),
            custom_path: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveConvertJob {
    pub cancel: Arc<AtomicBool>,
    pub pid: u32,
}

#[derive(Default)]
pub struct VideoRuntimeState {
    pub active_jobs: Arc<Mutex<HashMap<String, ActiveConvertJob>>>,
    pub ffmpeg_download_cancel: Mutex<Option<Arc<AtomicBool>>>,
}

impl VideoRuntimeState {
    /// 应用退出时终止全部进行中的转换与下载任务，防止残留子进程。
    pub fn cancel_all(&self) {
        if let Ok(jobs) = self.active_jobs.lock() {
            for job in jobs.values() {
                job.cancel.store(true, Ordering::SeqCst);
                terminate_process_by_pid(job.pid);
            }
        }
        if let Ok(guard) = self.ffmpeg_download_cancel.lock() {
            if let Some(flag) = guard.as_ref() {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }
}

pub(crate) fn terminate_process_by_pid(pid: u32) {
    if pid == 0 {
        return;
    }
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(windows)]
    {
        let _ = bg_command("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn toolbox_dir() -> Result<PathBuf, String> {
    let mut dir = dirs::home_dir().ok_or_else(|| "无法获取用户主目录".to_string())?;
    dir.push(".toolbox");
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    Ok(dir)
}

fn prefs_path() -> Result<PathBuf, String> {
    Ok(toolbox_dir()?.join(VIDEO_PREFS_FILE))
}

pub fn managed_ffmpeg_path() -> Result<PathBuf, String> {
    let mut dir = toolbox_dir()?;
    dir.push(BIN_SUBDIR);
    fs::create_dir_all(&dir).map_err(|e| format!("创建 bin 目录失败: {e}"))?;
    let name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    Ok(dir.join(name))
}

fn load_prefs() -> VideoFfmpegPrefs {
    let Ok(path) = prefs_path() else {
        return VideoFfmpegPrefs::default();
    };
    let Ok(bytes) = fs::read(&path) else {
        return VideoFfmpegPrefs::default();
    };
    let mut prefs: VideoFfmpegPrefs = serde_json::from_slice(&bytes).unwrap_or_default();
    if !matches!(
        prefs.source_mode.as_str(),
        "auto" | "system" | "managed" | "custom"
    ) {
        prefs.source_mode = default_source_mode();
    }
    prefs
}

fn save_prefs_to_disk(prefs: &VideoFfmpegPrefs) -> Result<(), String> {
    let path = prefs_path()?;
    let json = serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("保存 FFmpeg 配置失败: {e}"))
}

// ---------------------------------------------------------------------------
// FFmpeg 探测与状态
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct FfmpegCandidate {
    path: PathBuf,
    version: String,
    ffprobe_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegStatus {
    pub ready: bool,
    pub active_source: Option<String>,
    pub active_path: Option<String>,
    pub version: Option<String>,
    pub has_ffprobe: bool,
    pub source_mode: String,
    pub custom_path: Option<String>,
    pub system_detected: bool,
    pub system_path: Option<String>,
    pub system_version: Option<String>,
    pub managed_installed: bool,
    pub managed_path: String,
    pub managed_version: Option<String>,
    pub bundled_detected: bool,
    pub bundled_path: Option<String>,
    pub platform_label: String,
    pub error: Option<String>,
}

pub fn parse_ffmpeg_version_line(output: &str) -> Option<String> {
    let first = output.lines().find(|l| !l.trim().is_empty())?.trim();
    if let Some(rest) = first.strip_prefix("ffmpeg version ") {
        let ver = rest.split_whitespace().next().unwrap_or(rest).trim();
        if !ver.is_empty() {
            return Some(ver.to_string());
        }
    }
    if first.to_ascii_lowercase().contains("ffmpeg") {
        return Some(first.chars().take(64).collect());
    }
    None
}

fn validate_ffmpeg_binary(path: &Path) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let output = bg_command(path)
        .arg("-version")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    parse_ffmpeg_version_line(&stdout).or_else(|| parse_ffmpeg_version_line(&stderr))
}

fn same_path(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

fn find_ffprobe_for(ffmpeg_path: &Path) -> Option<PathBuf> {
    let probe_name = if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    };
    if let Some(parent) = ffmpeg_path.parent() {
        let sibling = parent.join(probe_name);
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(probe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    let common: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/opt/homebrew/bin/ffprobe",
            "/usr/local/bin/ffprobe",
            "/opt/ffprobe",
            "/usr/bin/ffprobe",
        ]
    } else if cfg!(target_os = "linux") {
        &["/usr/bin/ffprobe", "/usr/local/bin/ffprobe", "/snap/bin/ffprobe"]
    } else {
        &[]
    };
    for p in common {
        let cand = PathBuf::from(p);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

#[cfg(unix)]
fn detect_via_login_shell() -> Option<PathBuf> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
    let mut child = Command::new(&shell)
        .args(["-lc", "command -v ffmpeg"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait().ok()? {
            Some(status) => {
                if !status.success() {
                    return None;
                }
                let mut out = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    let _ = stdout.read_to_string(&mut out);
                }
                let line = out.lines().next()?.trim();
                if line.is_empty() {
                    return None;
                }
                return Some(PathBuf::from(line));
            }
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            None => std::thread::sleep(Duration::from_millis(25)),
        }
    }
}

fn collect_system_candidates() -> Vec<PathBuf> {
    let bin_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let mut candidates = Vec::new();

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            candidates.push(dir.join(bin_name));
        }
    }

    #[cfg(target_os = "macos")]
    {
        for p in [
            "/opt/homebrew/bin/ffmpeg",
            "/usr/local/bin/ffmpeg",
            "/opt/ffmpeg",
            "/opt/local/bin/ffmpeg",
            "/usr/bin/ffmpeg",
        ] {
            candidates.push(PathBuf::from(p));
        }
    }

    #[cfg(target_os = "linux")]
    {
        for p in [
            "/usr/bin/ffmpeg",
            "/usr/local/bin/ffmpeg",
            "/snap/bin/ffmpeg",
        ] {
            candidates.push(PathBuf::from(p));
        }
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".local/bin/ffmpeg"));
        }
    }

    #[cfg(windows)]
    {
        if let Ok(out) = bg_command("where").arg("ffmpeg").output() {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        candidates.push(PathBuf::from(trimmed));
                    }
                }
            }
        }
        candidates.push(PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"));
        candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin\ffmpeg.exe"));
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local_app).join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
        }
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(r"scoop\shims\ffmpeg.exe"));
        }
    }

    candidates
}

fn detect_system_ffmpeg() -> Option<FfmpegCandidate> {
    let managed = managed_ffmpeg_path().ok();
    let mut tried: Vec<PathBuf> = Vec::new();

    for cand in collect_system_candidates() {
        if let Some(ref m) = managed {
            if same_path(&cand, m) {
                continue;
            }
        }
        if tried.iter().any(|p| same_path(p, &cand)) {
            continue;
        }
        tried.push(cand.clone());
        if let Some(version) = validate_ffmpeg_binary(&cand) {
            let ffprobe_path = find_ffprobe_for(&cand);
            return Some(FfmpegCandidate {
                path: cand,
                version,
                ffprobe_path,
            });
        }
    }

    #[cfg(unix)]
    if let Some(shell_path) = detect_via_login_shell() {
        let is_managed = managed
            .as_ref()
            .map(|m| same_path(&shell_path, m))
            .unwrap_or(false);
        if !is_managed && !tried.iter().any(|p| same_path(p, &shell_path)) {
            if let Some(version) = validate_ffmpeg_binary(&shell_path) {
                let ffprobe_path = find_ffprobe_for(&shell_path);
                return Some(FfmpegCandidate {
                    path: shell_path,
                    version,
                    ffprobe_path,
                });
            }
        }
    }

    None
}

fn detect_managed_ffmpeg() -> Option<FfmpegCandidate> {
    let path = managed_ffmpeg_path().ok()?;
    let version = validate_ffmpeg_binary(&path)?;
    let ffprobe_path = find_ffprobe_for(&path);
    Some(FfmpegCandidate {
        path,
        version,
        ffprobe_path,
    })
}

fn detect_bundled_ffmpeg() -> Option<FfmpegCandidate> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let bin_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let cand = dir.join(bin_name);
    if let Ok(managed) = managed_ffmpeg_path() {
        if same_path(&cand, &managed) {
            return None;
        }
    }
    let version = validate_ffmpeg_binary(&cand)?;
    let ffprobe_path = find_ffprobe_for(&cand);
    Some(FfmpegCandidate {
        path: cand,
        version,
        ffprobe_path,
    })
}

fn platform_label() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

fn resolve_status(prefs: &VideoFfmpegPrefs) -> (FfmpegStatus, Option<(String, FfmpegCandidate)>) {
    let system = detect_system_ffmpeg();
    let managed = detect_managed_ffmpeg();
    let bundled = detect_bundled_ffmpeg();
    let managed_path_str = managed_ffmpeg_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut error: Option<String> = None;
    let active: Option<(String, FfmpegCandidate)> = match prefs.source_mode.as_str() {
        "system" => {
            if let Some(c) = system.clone() {
                Some(("system".to_string(), c))
            } else {
                error = Some("未检测到系统 FFmpeg，可切换为「自动」或一键下载集成内置 FFmpeg".to_string());
                None
            }
        }
        "managed" => {
            if let Some(c) = managed.clone() {
                Some(("managed".to_string(), c))
            } else {
                error = Some("尚未下载内置 FFmpeg，请点击「一键下载并集成 FFmpeg」".to_string());
                None
            }
        }
        "custom" => {
            let custom = prefs
                .custom_path
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            match custom {
                Some(p) => {
                    let path = PathBuf::from(p);
                    if let Some(version) = validate_ffmpeg_binary(&path) {
                        let ffprobe_path = find_ffprobe_for(&path);
                        Some((
                            "custom".to_string(),
                            FfmpegCandidate {
                                path,
                                version,
                                ffprobe_path,
                            },
                        ))
                    } else {
                        error = Some(format!("自定义 FFmpeg 路径无效或不可执行：{p}"));
                        None
                    }
                }
                None => {
                    error = Some("已选择自定义模式，但尚未设置 FFmpeg 可执行文件路径".to_string());
                    None
                }
            }
        }
        _ => {
            if let Some(c) = system.clone() {
                Some(("system".to_string(), c))
            } else if let Some(c) = managed.clone() {
                Some(("managed".to_string(), c))
            } else if let Some(c) = bundled.clone() {
                Some(("bundled".to_string(), c))
            } else {
                None
            }
        }
    };

    let status = FfmpegStatus {
        ready: active.is_some(),
        active_source: active.as_ref().map(|(s, _)| s.clone()),
        active_path: active
            .as_ref()
            .map(|(_, c)| c.path.to_string_lossy().into_owned()),
        version: active.as_ref().map(|(_, c)| c.version.clone()),
        has_ffprobe: active
            .as_ref()
            .map(|(_, c)| c.ffprobe_path.is_some())
            .unwrap_or(false),
        source_mode: prefs.source_mode.clone(),
        custom_path: prefs.custom_path.clone(),
        system_detected: system.is_some(),
        system_path: system.as_ref().map(|c| c.path.to_string_lossy().into_owned()),
        system_version: system.as_ref().map(|c| c.version.clone()),
        managed_installed: managed.is_some(),
        managed_path: managed_path_str,
        managed_version: managed.as_ref().map(|c| c.version.clone()),
        bundled_detected: bundled.is_some(),
        bundled_path: bundled.as_ref().map(|c| c.path.to_string_lossy().into_owned()),
        platform_label: platform_label(),
        error,
    };

    (status, active)
}

pub(crate) fn resolve_active_ffmpeg_path() -> Option<PathBuf> {
    let prefs = load_prefs();
    let (_, active) = resolve_status(&prefs);
    active.map(|(_, cand)| cand.path)
}

#[tauri::command]
pub async fn get_ffmpeg_status() -> Result<FfmpegStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let prefs = load_prefs();
        Ok(resolve_status(&prefs).0)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn save_ffmpeg_prefs(
    source_mode: String,
    custom_path: Option<String>,
) -> Result<FfmpegStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mode = source_mode.trim().to_string();
        if !matches!(mode.as_str(), "auto" | "system" | "managed" | "custom") {
            return Err(format!("不支持的引擎模式：{mode}"));
        }
        let cleaned_custom = custom_path
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let prefs = VideoFfmpegPrefs {
            source_mode: mode,
            custom_path: cleaned_custom,
        };
        save_prefs_to_disk(&prefs)?;
        Ok(resolve_status(&prefs).0)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn remove_managed_ffmpeg() -> Result<FfmpegStatus, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let target = managed_ffmpeg_path()?;
        if target.is_file() {
            fs::remove_file(&target).map_err(|e| format!("移除内置 FFmpeg 失败: {e}"))?;
        }
        let prefs = load_prefs();
        Ok(resolve_status(&prefs).0)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------
// 按需下载集成内置 FFmpeg
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegDownloadProgress {
    pub stage: String,
    pub received: u64,
    pub total: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegDownloadFailed {
    pub message: String,
}

pub fn current_platform_tag() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Some("darwin-arm64"),
        ("macos", "x86_64") => Some("darwin-x64"),
        ("linux", "x86_64") => Some("linux-x64"),
        ("linux", "aarch64") => Some("linux-arm64"),
        ("windows", "x86_64") => Some("win32-x64"),
        ("windows", "x86") => Some("win32-ia32"),
        _ => None,
    }
}

pub fn download_url_candidates(
    platform_tag: &str,
    custom_url: Option<&str>,
    env_base_url: Option<&str>,
) -> Vec<String> {
    let mut urls = Vec::new();
    let asset = format!("ffmpeg-{platform_tag}.gz");

    if let Some(custom) = custom_url.map(str::trim).filter(|s| !s.is_empty()) {
        if custom.ends_with(".gz") || custom.ends_with(".exe") || custom.ends_with("/ffmpeg") {
            urls.push(custom.to_string());
        } else {
            let trimmed = custom.trim_end_matches('/');
            urls.push(format!("{trimmed}/{asset}"));
        }
    }

    if let Some(env_base) = env_base_url.map(str::trim).filter(|s| !s.is_empty()) {
        let trimmed = env_base.trim_end_matches('/');
        if trimmed.ends_with("b6.1.1") || trimmed.ends_with("b6.0") {
            urls.push(format!("{trimmed}/{asset}"));
        } else {
            urls.push(format!("{trimmed}/b6.1.1/{asset}"));
        }
    }

    for tag in ["b6.1.1", "b6.0"] {
        urls.push(format!(
            "https://github.com/eugeneware/ffmpeg-static/releases/download/{tag}/{asset}"
        ));
        urls.push(format!(
            "https://registry.npmmirror.com/-/binary/ffmpeg-static/{tag}/{asset}"
        ));
    }

    urls
}

pub fn unpack_downloaded_binary(part_path: &Path, tmp_path: &Path) -> Result<(), String> {
    let mut head = [0u8; 2];
    {
        let mut f = File::open(part_path).map_err(|e| format!("读取下载缓存失败: {e}"))?;
        let n = f.read(&mut head).map_err(|e| format!("读取下载缓存失败: {e}"))?;
        if n < 2 {
            return Err("下载文件不完整或为空".to_string());
        }
    }

    let is_gzip = head == [0x1f, 0x8b];
    let src = File::open(part_path).map_err(|e| format!("打开下载文件失败: {e}"))?;
    let mut dst = File::create(tmp_path).map_err(|e| format!("创建目标临时文件失败: {e}"))?;

    if is_gzip {
        let mut decoder = GzDecoder::new(BufReader::new(src));
        std::io::copy(&mut decoder, &mut dst).map_err(|e| format!("解压 FFmpeg 失败: {e}"))?;
    } else {
        let mut reader = BufReader::new(src);
        std::io::copy(&mut reader, &mut dst).map_err(|e| format!("写入 FFmpeg 失败: {e}"))?;
    }
    dst.flush().map_err(|e| format!("刷新文件缓冲失败: {e}"))?;
    Ok(())
}

fn download_managed_ffmpeg_blocking(
    app: &AppHandle,
    cancel: &AtomicBool,
    custom_url: Option<String>,
) -> Result<FfmpegStatus, String> {
    let tag = current_platform_tag().ok_or_else(|| {
        format!(
            "当前平台（{}）暂不支持自动下载静态 FFmpeg，请通过系统包管理器安装或手动指定路径",
            platform_label()
        )
    })?;

    let target_path = managed_ffmpeg_path()?;
    let part_path = target_path.with_extension("download.part");
    let tmp_path = target_path.with_extension("tmp");
    let _ = fs::remove_file(&part_path);
    let _ = fs::remove_file(&tmp_path);

    let env_url = std::env::var("FFMPEG_BINARIES_URL").ok();
    let urls = download_url_candidates(tag, custom_url.as_deref(), env_url.as_deref());

    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))?;

    let mut last_err = String::new();
    let mut downloaded_url = String::new();
    let mut success_download = false;

    for url in &urls {
        if cancel.load(Ordering::SeqCst) {
            return Err("下载已取消".to_string());
        }
        let _ = app.emit(
            EVENT_FFMPEG_DOWNLOAD_PROGRESS,
            FfmpegDownloadProgress {
                stage: "downloading".to_string(),
                received: 0,
                total: 0,
                url: url.clone(),
            },
        );

        let resp = match client.get(url).send() {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                last_err = format!("HTTP {}", r.status());
                continue;
            }
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };

        let total = resp.content_length().unwrap_or(0);
        let mut reader = resp;
        let mut out = match File::create(&part_path) {
            Ok(f) => f,
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };

        let mut received = 0u64;
        let mut buf = [0u8; 32 * 1024];
        let mut last_emit = Instant::now();
        let mut stream_err: Option<String> = None;

        loop {
            if cancel.load(Ordering::SeqCst) {
                stream_err = Some("下载已取消".to_string());
                break;
            }
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if let Err(e) = out.write_all(&buf[..n]) {
                        stream_err = Some(e.to_string());
                        break;
                    }
                    received += n as u64;
                    if last_emit.elapsed() >= Duration::from_millis(120) {
                        let _ = app.emit(
                            EVENT_FFMPEG_DOWNLOAD_PROGRESS,
                            FfmpegDownloadProgress {
                                stage: "downloading".to_string(),
                                received,
                                total,
                                url: url.clone(),
                            },
                        );
                        last_emit = Instant::now();
                    }
                }
                Err(e) => {
                    stream_err = Some(e.to_string());
                    break;
                }
            }
        }
        drop(out);

        if let Some(err) = stream_err {
            let _ = fs::remove_file(&part_path);
            if cancel.load(Ordering::SeqCst) {
                return Err("下载已取消".to_string());
            }
            last_err = err;
            continue;
        }

        let _ = app.emit(
            EVENT_FFMPEG_DOWNLOAD_PROGRESS,
            FfmpegDownloadProgress {
                stage: "downloading".to_string(),
                received,
                total: if total > 0 { total } else { received },
                url: url.clone(),
            },
        );
        downloaded_url = url.clone();
        success_download = true;
        break;
    }

    if !success_download {
        let _ = fs::remove_file(&part_path);
        return Err(format!(
            "下载内置 FFmpeg 失败（已尝试 {} 个源）：{last_err}",
            urls.len()
        ));
    }

    let _ = app.emit(
        EVENT_FFMPEG_DOWNLOAD_PROGRESS,
        FfmpegDownloadProgress {
            stage: "extracting".to_string(),
            received: 0,
            total: 0,
            url: downloaded_url.clone(),
        },
    );

    if let Err(e) = unpack_downloaded_binary(&part_path, &tmp_path) {
        let _ = fs::remove_file(&part_path);
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    let _ = fs::remove_file(&part_path);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o755)) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("设置可执行权限失败: {e}"));
        }
    }

    let _ = app.emit(
        EVENT_FFMPEG_DOWNLOAD_PROGRESS,
        FfmpegDownloadProgress {
            stage: "verifying".to_string(),
            received: 0,
            total: 0,
            url: downloaded_url,
        },
    );

    if validate_ffmpeg_binary(&tmp_path).is_none() {
        let _ = fs::remove_file(&tmp_path);
        return Err("下载的 FFmpeg 二进制校验失败（无法运行 -version）".to_string());
    }

    #[cfg(windows)]
    if target_path.exists() {
        let _ = fs::remove_file(&target_path);
    }

    fs::rename(&tmp_path, &target_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("写入内置 FFmpeg 失败: {e}")
    })?;

    let prefs = load_prefs();
    Ok(resolve_status(&prefs).0)
}

#[tauri::command]
pub async fn download_managed_ffmpeg(
    app: AppHandle,
    state: State<'_, VideoRuntimeState>,
    custom_url: Option<String>,
) -> Result<(), String> {
    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state
            .ffmpeg_download_cancel
            .lock()
            .map_err(|e| e.to_string())?;
        if let Some(existing) = guard.as_ref() {
            if !existing.load(Ordering::SeqCst) {
                return Err("内置 FFmpeg 正在下载中".to_string());
            }
        }
        *guard = Some(Arc::clone(&cancel_flag));
    }

    let app_clone = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        download_managed_ffmpeg_blocking(&app_clone, &cancel_flag, custom_url)
    })
    .await;

    if let Ok(mut guard) = state.ffmpeg_download_cancel.lock() {
        *guard = None;
    }

    match res {
        Ok(Ok(status)) => {
            let _ = app.emit(EVENT_FFMPEG_DOWNLOAD_SUCCEEDED, status);
            Ok(())
        }
        Ok(Err(message)) => {
            let _ = app.emit(
                EVENT_FFMPEG_DOWNLOAD_FAILED,
                FfmpegDownloadFailed {
                    message: message.clone(),
                },
            );
            Err(message)
        }
        Err(e) => {
            let message = format!("下载任务异常结束: {e}");
            let _ = app.emit(
                EVENT_FFMPEG_DOWNLOAD_FAILED,
                FfmpegDownloadFailed {
                    message: message.clone(),
                },
            );
            Err(message)
        }
    }
}

#[tauri::command]
pub async fn cancel_ffmpeg_download(state: State<'_, VideoRuntimeState>) -> Result<(), String> {
    let guard = state
        .ffmpeg_download_cancel
        .lock()
        .map_err(|e| e.to_string())?;
    if let Some(flag) = guard.as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 视频元数据探测（ffprobe 优先 + ffmpeg -i 回退）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoProbeInfo {
    pub path: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub format_name: Option<String>,
    pub duration_secs: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<f64>,
    pub bitrate_kbps: Option<u64>,
    pub probe_source: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct ParsedProbe {
    pub duration_secs: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<f64>,
    pub bitrate_kbps: Option<u64>,
}

fn parse_hms_to_secs(hms: &str) -> Option<f64> {
    let parts: Vec<&str> = hms.trim().split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let s: f64 = parts[2].parse().ok()?;
    let total = h * 3600.0 + m * 60.0 + s;
    if total.is_finite() && total >= 0.0 {
        Some(total)
    } else {
        None
    }
}

pub fn parse_ffmpeg_probe_stderr(stderr: &str) -> ParsedProbe {
    let mut out = ParsedProbe::default();

    if let Ok(re) = Regex::new(r"Duration:\s*(\d+:\d+:\d+(?:\.\d+)?)") {
        if let Some(cap) = re.captures(stderr) {
            out.duration_secs = parse_hms_to_secs(&cap[1]);
        }
    }
    if let Ok(re) = Regex::new(r"bitrate:\s*(\d+)\s*kb/s") {
        if let Some(cap) = re.captures(stderr) {
            out.bitrate_kbps = cap[1].parse().ok();
        }
    }

    let re_video = Regex::new(r"Stream\s+#\d+:\d+[^:]*:\s*Video:\s*([^\s,(]+)").ok();
    let re_dim = Regex::new(r"(?:,\s*|\s)(\d{2,5})x(\d{2,5})(?:\s|,|\[|$)").ok();
    let re_fps = Regex::new(r"(\d+(?:\.\d+)?)\s*(?:fps|tbr)").ok();
    let re_audio = Regex::new(r"Stream\s+#\d+:\d+[^:]*:\s*Audio:\s*([^\s,(]+)").ok();

    for line in stderr.lines() {
        if out.video_codec.is_none() && line.contains("Video:") {
            if let Some(ref re) = re_video {
                if let Some(cap) = re.captures(line) {
                    out.video_codec = Some(cap[1].to_string());
                }
            }
            if let Some(ref re) = re_dim {
                if let Some(cap) = re.captures(line) {
                    out.width = cap[1].parse().ok();
                    out.height = cap[2].parse().ok();
                }
            }
            if let Some(ref re) = re_fps {
                if let Some(cap) = re.captures(line) {
                    out.fps = cap[1].parse().ok();
                }
            }
        }
        if out.audio_codec.is_none() && line.contains("Audio:") {
            if let Some(ref re) = re_audio {
                if let Some(cap) = re.captures(line) {
                    out.audio_codec = Some(cap[1].to_string());
                }
            }
        }
    }

    out
}

fn parse_ffprobe_ratio(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if let Some((num, den)) = trimmed.split_once('/') {
        let n: f64 = num.parse().ok()?;
        let d: f64 = den.parse().ok()?;
        if d > 0.0 && n > 0.0 {
            return Some((n / d * 100.0).round() / 100.0);
        }
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|v| *v > 0.0)
}

fn probe_with_ffprobe(ffprobe: &Path, input: &Path) -> Option<(ParsedProbe, Option<String>)> {
    let output = bg_command(ffprobe)
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(input)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let mut parsed = ParsedProbe::default();
    let format_name = val
        .get("format")
        .and_then(|f| f.get("format_name"))
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    if let Some(dur) = val
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|s| s.as_str())
        .and_then(|s| s.parse::<f64>().ok())
    {
        parsed.duration_secs = Some(dur);
    }
    if let Some(br) = val
        .get("format")
        .and_then(|f| f.get("bit_rate"))
        .and_then(|s| s.as_str())
        .and_then(|s| s.parse::<u64>().ok())
    {
        parsed.bitrate_kbps = Some(br / 1000);
    }

    if let Some(streams) = val.get("streams").and_then(|s| s.as_array()) {
        for stream in streams {
            let codec_type = stream
                .get("codec_type")
                .and_then(|s| s.as_str())
                .unwrap_or("");
            if codec_type == "video" && parsed.video_codec.is_none() {
                parsed.video_codec = stream
                    .get("codec_name")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string());
                parsed.width = stream
                    .get("width")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32);
                parsed.height = stream
                    .get("height")
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32);
                parsed.fps = stream
                    .get("avg_frame_rate")
                    .or_else(|| stream.get("r_frame_rate"))
                    .and_then(|s| s.as_str())
                    .and_then(parse_ffprobe_ratio);
            } else if codec_type == "audio" && parsed.audio_codec.is_none() {
                parsed.audio_codec = stream
                    .get("codec_name")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string());
            }
        }
    }

    Some((parsed, format_name))
}

fn probe_with_ffmpeg(ffmpeg: &Path, input: &Path) -> Option<ParsedProbe> {
    let output = bg_command(ffmpeg)
        .args(["-hide_banner", "-i"])
        .arg(input)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .ok()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let parsed = parse_ffmpeg_probe_stderr(&stderr);
    if parsed.duration_secs.is_some()
        || parsed.video_codec.is_some()
        || parsed.audio_codec.is_some()
    {
        Some(parsed)
    } else {
        None
    }
}

pub(crate) fn probe_video_blocking(path_str: &str) -> Result<VideoProbeInfo, String> {
    let input = PathBuf::from(path_str.trim());
    if !input.is_file() {
        return Err(format!("视频文件不存在: {}", input.display()));
    }
    let meta = fs::metadata(&input).map_err(|e| format!("读取文件信息失败: {e}"))?;
    let file_name = input
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("video")
        .to_string();
    let ext_format = input
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    let prefs = load_prefs();
    let (_, active) = resolve_status(&prefs);

    if let Some((_, cand)) = active {
        if let Some(ref ffprobe) = cand.ffprobe_path {
            if let Some((parsed, fmt)) = probe_with_ffprobe(ffprobe, &input) {
                return Ok(VideoProbeInfo {
                    path: path_str.to_string(),
                    file_name,
                    size_bytes: meta.len(),
                    format_name: fmt.or(ext_format),
                    duration_secs: parsed.duration_secs,
                    width: parsed.width,
                    height: parsed.height,
                    video_codec: parsed.video_codec,
                    audio_codec: parsed.audio_codec,
                    fps: parsed.fps,
                    bitrate_kbps: parsed.bitrate_kbps,
                    probe_source: "ffprobe".to_string(),
                });
            }
        }
        if let Some(parsed) = probe_with_ffmpeg(&cand.path, &input) {
            return Ok(VideoProbeInfo {
                path: path_str.to_string(),
                file_name,
                size_bytes: meta.len(),
                format_name: ext_format,
                duration_secs: parsed.duration_secs,
                width: parsed.width,
                height: parsed.height,
                video_codec: parsed.video_codec,
                audio_codec: parsed.audio_codec,
                fps: parsed.fps,
                bitrate_kbps: parsed.bitrate_kbps,
                probe_source: "ffmpeg".to_string(),
            });
        }
    }

    Ok(VideoProbeInfo {
        path: path_str.to_string(),
        file_name,
        size_bytes: meta.len(),
        format_name: ext_format,
        duration_secs: None,
        width: None,
        height: None,
        video_codec: None,
        audio_codec: None,
        fps: None,
        bitrate_kbps: None,
        probe_source: "none".to_string(),
    })
}

#[tauri::command]
pub async fn probe_video_file(path: String) -> Result<VideoProbeInfo, String> {
    tauri::async_runtime::spawn_blocking(move || probe_video_blocking(&path))
        .await
        .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------
// 输出路径解析、转码参数构建与实时转码
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertVideoRequest {
    pub job_id: String,
    pub input_path: String,
    pub output_format: String,
    pub quality: String,
    #[serde(default)]
    pub output_dir: Option<String>,
    #[serde(default)]
    pub output_path: Option<String>,
    #[serde(default)]
    pub max_height: Option<u32>,
    #[serde(default)]
    pub fps: Option<u32>,
    #[serde(default)]
    pub remove_audio: bool,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertVideoResult {
    pub job_id: String,
    pub input_path: String,
    pub output_path: String,
    pub input_size_bytes: u64,
    pub output_size_bytes: u64,
    pub duration_ms: u64,
    pub engine_source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertProgressEvent {
    pub job_id: String,
    pub percent: f64,
    pub out_time_secs: f64,
    pub duration_secs: Option<f64>,
    pub speed: Option<String>,
    pub status: String,
}

pub fn resolve_output_path(
    input_path: &Path,
    output_format: &str,
    output_dir: Option<&str>,
    explicit_output: Option<&str>,
    overwrite: bool,
) -> Result<PathBuf, String> {
    let fmt = output_format.trim().to_ascii_lowercase();
    if !SUPPORTED_FORMATS.contains(&fmt.as_str()) {
        return Err(format!("不支持的输出格式: {output_format}"));
    }

    if let Some(explicit) = explicit_output.map(str::trim).filter(|s| !s.is_empty()) {
        let out = PathBuf::from(explicit);
        if same_path(input_path, &out) {
            return Err("输入路径与输出路径不能为同一文件".to_string());
        }
        return Ok(out);
    }

    let target_dir = match output_dir.map(str::trim).filter(|s| !s.is_empty()) {
        Some(dir) => {
            let d = PathBuf::from(dir);
            if !d.is_dir() {
                return Err(format!("输出目录不存在: {}", d.display()));
            }
            d
        }
        None => input_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf(),
    };

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("video");

    let direct = target_dir.join(format!("{stem}.{fmt}"));
    let same_as_input = same_path(input_path, &direct);

    if !same_as_input && (overwrite || !direct.exists()) {
        return Ok(direct);
    }

    let first_converted = target_dir.join(format!("{stem}_converted.{fmt}"));
    if !same_path(input_path, &first_converted) && (overwrite || !first_converted.exists()) {
        return Ok(first_converted);
    }

    for idx in 2..=999 {
        let cand = target_dir.join(format!("{stem}_converted_{idx}.{fmt}"));
        if !same_path(input_path, &cand) && !cand.exists() {
            return Ok(cand);
        }
    }

    Err("无法生成不冲突的输出文件名".to_string())
}

pub fn build_ffmpeg_args(
    req: &ConvertVideoRequest,
    input_path: &Path,
    output_path: &Path,
) -> Result<Vec<String>, String> {
    let fmt = req.output_format.trim().to_ascii_lowercase();
    if !SUPPORTED_FORMATS.contains(&fmt.as_str()) {
        return Err(format!("不支持的输出格式: {}", req.output_format));
    }
    let quality = req.quality.trim().to_ascii_lowercase();
    if !matches!(quality.as_str(), "copy" | "high" | "medium" | "low") {
        return Err(format!("不支持的质量模式: {}", req.quality));
    }

    if quality == "copy" {
        if matches!(fmt.as_str(), "gif" | "mp3" | "m4a") {
            return Err("GIF 或纯音频导出不支持「无损快速封装」模式，请选择高质量、中等质量或高压缩".to_string());
        }
        if req.max_height.is_some() || req.fps.is_some() {
            return Err("「无损快速封装」模式不支持调整分辨率或帧率，请切换为重编码质量档位".to_string());
        }
    }

    let mut args = vec![
        "-hide_banner".to_string(),
        "-y".to_string(),
        "-i".to_string(),
        input_path.to_string_lossy().into_owned(),
        "-progress".to_string(),
        "pipe:1".to_string(),
        "-nostats".to_string(),
    ];

    if quality == "copy" {
        args.extend(["-c:v".to_string(), "copy".to_string()]);
        if req.remove_audio {
            args.push("-an".to_string());
        } else {
            args.extend(["-c:a".to_string(), "copy".to_string()]);
        }
        if matches!(fmt.as_str(), "mp4" | "mov") {
            args.extend(["-movflags".to_string(), "+faststart".to_string()]);
        }
        args.push(output_path.to_string_lossy().into_owned());
        return Ok(args);
    }

    match fmt.as_str() {
        "mp4" | "mov" | "mkv" => {
            let crf = match quality.as_str() {
                "high" => "18",
                "low" => "28",
                _ => "23",
            };
            let vf = match req.max_height {
                Some(h) => format!("scale=-2:'min({h},trunc(ih/2)*2)':flags=lanczos"),
                None => "scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string(),
            };
            args.extend(["-vf".to_string(), vf]);
            if let Some(fps) = req.fps {
                args.extend(["-r".to_string(), fps.to_string()]);
            }
            args.extend([
                "-c:v".to_string(),
                "libx264".to_string(),
                "-preset".to_string(),
                "medium".to_string(),
                "-crf".to_string(),
                crf.to_string(),
                "-pix_fmt".to_string(),
                "yuv420p".to_string(),
            ]);
            if req.remove_audio {
                args.push("-an".to_string());
            } else {
                let ab = match quality.as_str() {
                    "high" => "192k",
                    "low" => "96k",
                    _ => "128k",
                };
                args.extend([
                    "-c:a".to_string(),
                    "aac".to_string(),
                    "-b:a".to_string(),
                    ab.to_string(),
                ]);
            }
            if matches!(fmt.as_str(), "mp4" | "mov") {
                args.extend(["-movflags".to_string(), "+faststart".to_string()]);
            }
        }
        "webm" => {
            let crf = match quality.as_str() {
                "high" => "26",
                "low" => "38",
                _ => "32",
            };
            if let Some(h) = req.max_height {
                args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)':flags=lanczos")]);
            }
            if let Some(fps) = req.fps {
                args.extend(["-r".to_string(), fps.to_string()]);
            }
            args.extend([
                "-c:v".to_string(),
                "libvpx-vp9".to_string(),
                "-b:v".to_string(),
                "0".to_string(),
                "-crf".to_string(),
                crf.to_string(),
                "-row-mt".to_string(),
                "1".to_string(),
                "-deadline".to_string(),
                "good".to_string(),
                "-cpu-used".to_string(),
                "2".to_string(),
            ]);
            if req.remove_audio {
                args.push("-an".to_string());
            } else {
                let ab = match quality.as_str() {
                    "high" => "160k",
                    "low" => "96k",
                    _ => "128k",
                };
                args.extend([
                    "-c:a".to_string(),
                    "libopus".to_string(),
                    "-b:a".to_string(),
                    ab.to_string(),
                ]);
            }
        }
        "avi" => {
            let qv = match quality.as_str() {
                "high" => "3",
                "low" => "9",
                _ => "5",
            };
            if let Some(h) = req.max_height {
                args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)':flags=lanczos")]);
            }
            if let Some(fps) = req.fps {
                args.extend(["-r".to_string(), fps.to_string()]);
            }
            args.extend([
                "-c:v".to_string(),
                "mpeg4".to_string(),
                "-vtag".to_string(),
                "xvid".to_string(),
                "-q:v".to_string(),
                qv.to_string(),
            ]);
            if req.remove_audio {
                args.push("-an".to_string());
            } else {
                let ab = match quality.as_str() {
                    "high" => "192k",
                    "low" => "96k",
                    _ => "128k",
                };
                args.extend([
                    "-c:a".to_string(),
                    "libmp3lame".to_string(),
                    "-b:a".to_string(),
                    ab.to_string(),
                ]);
            }
        }
        "gif" => {
            let target_fps = req.fps.unwrap_or(15);
            let target_h = req.max_height.unwrap_or(480);
            let max_colors = match quality.as_str() {
                "high" => 256,
                "low" => 64,
                _ => 128,
            };
            let filter = format!(
                "fps={target_fps},scale=-2:'min({target_h},ih)':flags=lanczos,split[s0][s1];[s0]palettegen=max_colors={max_colors}[p];[s1][p]paletteuse"
            );
            args.extend([
                "-vf".to_string(),
                filter,
                "-loop".to_string(),
                "0".to_string(),
                "-an".to_string(),
            ]);
        }
        "mp3" => {
            let ab = match quality.as_str() {
                "high" => "320k",
                "low" => "128k",
                _ => "192k",
            };
            args.extend([
                "-vn".to_string(),
                "-c:a".to_string(),
                "libmp3lame".to_string(),
                "-b:a".to_string(),
                ab.to_string(),
            ]);
        }
        "m4a" => {
            let ab = match quality.as_str() {
                "high" => "256k",
                "low" => "96k",
                _ => "160k",
            };
            args.extend([
                "-vn".to_string(),
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                ab.to_string(),
            ]);
        }
        _ => return Err(format!("不支持的输出格式: {}", req.output_format)),
    }

    args.push(output_path.to_string_lossy().into_owned());
    Ok(args)
}

pub fn parse_progress_time_secs(key: &str, value: &str) -> Option<f64> {
    let val = value.trim();
    if val.is_empty() || val.eq_ignore_ascii_case("N/A") {
        return None;
    }
    match key {
        "out_time_us" | "out_time_ms" => {
            let us: i64 = val.parse().ok()?;
            if us < 0 {
                return None;
            }
            Some(us as f64 / 1_000_000.0)
        }
        "out_time" => parse_hms_to_secs(val),
        _ => None,
    }
}

fn convert_video_blocking(
    app: &AppHandle,
    active_jobs: &Arc<Mutex<HashMap<String, ActiveConvertJob>>>,
    req: ConvertVideoRequest,
) -> Result<ConvertVideoResult, String> {
    let input_path = PathBuf::from(req.input_path.trim());
    if !input_path.is_file() {
        return Err(format!("输入视频文件不存在: {}", input_path.display()));
    }
    let input_size_bytes = fs::metadata(&input_path)
        .map_err(|e| format!("读取输入文件大小失败: {e}"))?
        .len();

    let prefs = load_prefs();
    let (_, active) = resolve_status(&prefs);
    let (engine_source, cand) =
        active.ok_or_else(|| "未检测到可用 FFmpeg，请先安装或一键集成内置 FFmpeg".to_string())?;

    let output_path = resolve_output_path(
        &input_path,
        &req.output_format,
        req.output_dir.as_deref(),
        req.output_path.as_deref(),
        req.overwrite,
    )?;

    let args = build_ffmpeg_args(&req, &input_path, &output_path)?;
    let duration_secs = probe_video_blocking(&req.input_path)
        .ok()
        .and_then(|p| p.duration_secs)
        .filter(|d| *d > 0.0);

    let start = Instant::now();
    let cancel_flag = Arc::new(AtomicBool::new(false));

    let mut child = bg_command(&cand.path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("启动 FFmpeg 失败: {e}"))?;

    let pid = child.id();
    {
        let mut jobs = active_jobs.lock().map_err(|e| e.to_string())?;
        jobs.insert(
            req.job_id.clone(),
            ActiveConvertJob {
                cancel: Arc::clone(&cancel_flag),
                pid,
            },
        );
    }

    let stderr_handle = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            let mut tail: Vec<String> = Vec::new();
            for line in reader.lines().map_while(Result::ok) {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    tail.push(trimmed.to_string());
                    if tail.len() > 40 {
                        tail.remove(0);
                    }
                }
            }
            tail
        })
    });

    let mut out_time_secs = 0.0f64;
    let mut speed: Option<String> = None;
    let mut last_emit = Instant::now();

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if cancel_flag.load(Ordering::SeqCst) {
                break;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            if matches!(key, "out_time_us" | "out_time_ms" | "out_time") {
                if let Some(t) = parse_progress_time_secs(key, val) {
                    out_time_secs = t;
                }
            } else if key == "speed" {
                if !val.is_empty() && !val.eq_ignore_ascii_case("N/A") {
                    speed = Some(val.to_string());
                }
            } else if key == "progress" {
                let is_end = val == "end";
                if is_end || last_emit.elapsed() >= Duration::from_millis(100) {
                    let percent = match duration_secs {
                        Some(d) if d > 0.0 => {
                            if is_end {
                                100.0
                            } else {
                                ((out_time_secs / d) * 100.0).clamp(0.0, 99.9)
                            }
                        }
                        _ => {
                            if is_end {
                                100.0
                            } else {
                                0.0
                            }
                        }
                    };
                    let _ = app.emit(
                        EVENT_CONVERT_PROGRESS,
                        ConvertProgressEvent {
                            job_id: req.job_id.clone(),
                            percent,
                            out_time_secs,
                            duration_secs,
                            speed: speed.clone(),
                            status: val.to_string(),
                        },
                    );
                    last_emit = Instant::now();
                }
            }
        }
    }

    if cancel_flag.load(Ordering::SeqCst) {
        let _ = child.kill();
    }
    let exit_status = child.wait().map_err(|e| format!("等待 FFmpeg 退出失败: {e}"))?;
    let stderr_tail = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    if let Ok(mut jobs) = active_jobs.lock() {
        jobs.remove(&req.job_id);
    }

    if cancel_flag.load(Ordering::SeqCst) {
        let _ = fs::remove_file(&output_path);
        return Err("转换已取消".to_string());
    }

    if !exit_status.success() {
        let _ = fs::remove_file(&output_path);
        let detail = if stderr_tail.is_empty() {
            format!("退出码 {}", exit_status.code().unwrap_or(-1))
        } else {
            stderr_tail
                .iter()
                .rev()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" | ")
        };
        return Err(format!("视频转换失败：{detail}"));
    }

    let output_size_bytes = fs::metadata(&output_path)
        .map_err(|e| format!("未找到输出文件: {e}"))?
        .len();

    let _ = app.emit(
        EVENT_CONVERT_PROGRESS,
        ConvertProgressEvent {
            job_id: req.job_id.clone(),
            percent: 100.0,
            out_time_secs: duration_secs.unwrap_or(out_time_secs),
            duration_secs,
            speed,
            status: "end".to_string(),
        },
    );

    Ok(ConvertVideoResult {
        job_id: req.job_id,
        input_path: input_path.to_string_lossy().into_owned(),
        output_path: output_path.to_string_lossy().into_owned(),
        input_size_bytes,
        output_size_bytes,
        duration_ms: start.elapsed().as_millis() as u64,
        engine_source,
    })
}

#[tauri::command]
pub async fn convert_video(
    app: AppHandle,
    state: State<'_, VideoRuntimeState>,
    request: ConvertVideoRequest,
) -> Result<ConvertVideoResult, String> {
    let active_jobs = Arc::clone(&state.active_jobs);
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        convert_video_blocking(&app_clone, &active_jobs, request)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cancel_video_conversion(
    state: State<'_, VideoRuntimeState>,
    job_id: String,
) -> Result<(), String> {
    let job = {
        let jobs = state.active_jobs.lock().map_err(|e| e.to_string())?;
        jobs.get(job_id.trim()).cloned()
    };
    if let Some(j) = job {
        j.cancel.store(true, Ordering::SeqCst);
        terminate_process_by_pid(j.pid);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 原生文件对话框与结果打开
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn pick_video_files(window: WebviewWindow) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择视频文件")
            .add_filter(
                "视频文件",
                &[
                    "mp4", "mov", "mkv", "avi", "webm", "flv", "wmv", "m4v", "ts", "mts", "3gp",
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

#[tauri::command]
pub async fn pick_output_directory(window: WebviewWindow) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择输出目录")
            .blocking_pick_folder();

        let Some(folder) = picked else {
            return Ok(None);
        };
        let p = folder.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pick_ffmpeg_binary(window: WebviewWindow) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut builder = window
            .dialog()
            .file()
            .set_title("选择 FFmpeg 可执行文件");
        if cfg!(windows) {
            builder = builder.add_filter("可执行文件", &["exe"]);
        }
        let picked = builder.blocking_pick_file();
        let Some(file) = picked else {
            return Ok(None);
        };
        let p = file.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn reveal_video_file(app: AppHandle, path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err(format!("文件不存在: {}", target.display()));
    }
    app.opener()
        .reveal_item_in_dir(target)
        .map_err(|e| format!("打开所在目录失败: {e}"))
}

#[tauri::command]
pub async fn open_video_file(app: AppHandle, path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err(format!("文件不存在: {}", target.display()));
    }
    app.opener()
        .open_path(target.to_string_lossy().into_owned(), None::<&str>)
        .map_err(|e| format!("打开文件失败: {e}"))
}

// ---------------------------------------------------------------------------
// 单元测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;

    #[test]
    fn parse_version_extracts_tag() {
        let raw = "ffmpeg version N-117138-gcc73bf02ba-tessus  https://evermeet.cx/ffmpeg/\nbuilt with clang";
        assert_eq!(
            parse_ffmpeg_version_line(raw).as_deref(),
            Some("N-117138-gcc73bf02ba-tessus")
        );
    }

    #[test]
    fn parse_stderr_probe_handles_missing_ffprobe() {
        let sample = r#"
Input #0, mov,mp4,m4a,3gp,3g2,mj2, from '/tmp/demo.mov':
  Duration: 00:01:23.45, start: 0.000000, bitrate: 1850 kb/s
  Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(tv, bt709), 1920x1080 [SAR 1:1 DAR 16:9], 30 fps, 30 tbr, 15360 tbn (default)
  Stream #0:1[0x2](und): Audio: aac (LC) (mp4a / 0x6134706D), 48000 Hz, stereo, fltp, 128 kb/s (default)
"#;
        let p = parse_ffmpeg_probe_stderr(sample);
        assert!((p.duration_secs.unwrap() - 83.45).abs() < 0.01);
        assert_eq!(p.bitrate_kbps, Some(1850));
        assert_eq!(p.video_codec.as_deref(), Some("h264"));
        assert_eq!(p.width, Some(1920));
        assert_eq!(p.height, Some(1080));
        assert_eq!(p.fps, Some(30.0));
        assert_eq!(p.audio_codec.as_deref(), Some("aac"));
    }

    #[test]
    fn parse_progress_handles_us_and_hms() {
        assert_eq!(parse_progress_time_secs("out_time_us", "N/A"), None);
        assert_eq!(parse_progress_time_secs("out_time_us", "-100"), None);
        assert_eq!(
            parse_progress_time_secs("out_time_us", "2500000"),
            Some(2.5)
        );
        assert_eq!(
            parse_progress_time_secs("out_time", "00:00:12.500000"),
            Some(12.5)
        );
    }

    #[test]
    fn resolve_output_avoids_overwrite_and_same_file() {
        let dir = std::env::temp_dir().join("tbox-video-path-test");
        let _ = fs::create_dir_all(&dir);
        let input = dir.join("clip.mp4");
        fs::write(&input, b"dummy").unwrap();

        let out1 = resolve_output_path(&input, "mp4", None, None, false).unwrap();
        assert_eq!(out1, dir.join("clip_converted.mp4"));

        fs::write(&out1, b"dummy").unwrap();
        let out2 = resolve_output_path(&input, "mp4", None, None, false).unwrap();
        assert_eq!(out2, dir.join("clip_converted_2.mp4"));

        let diff_fmt = resolve_output_path(&input, "webm", None, None, false).unwrap();
        assert_eq!(diff_fmt, dir.join("clip.webm"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn build_args_rejects_invalid_copy_and_enforces_even_dims() {
        let base_req = ConvertVideoRequest {
            job_id: "j1".into(),
            input_path: "/tmp/in.mov".into(),
            output_format: "mp3".into(),
            quality: "copy".into(),
            output_dir: None,
            output_path: None,
            max_height: None,
            fps: None,
            remove_audio: false,
            overwrite: false,
        };
        let err = build_ffmpeg_args(&base_req, Path::new("/tmp/in.mov"), Path::new("/tmp/out.mp3"))
            .unwrap_err();
        assert!(err.contains("无损快速封装"));

        let mut scale_copy = base_req.clone();
        scale_copy.output_format = "mp4".into();
        scale_copy.max_height = Some(720);
        assert!(
            build_ffmpeg_args(&scale_copy, Path::new("/tmp/in.mov"), Path::new("/tmp/out.mp4"))
                .is_err()
        );

        let h264_req = ConvertVideoRequest {
            job_id: "j2".into(),
            input_path: "/tmp/in.mov".into(),
            output_format: "mp4".into(),
            quality: "medium".into(),
            output_dir: None,
            output_path: None,
            max_height: None,
            fps: Some(30),
            remove_audio: true,
            overwrite: false,
        };
        let args =
            build_ffmpeg_args(&h264_req, Path::new("/tmp/in.mov"), Path::new("/tmp/out.mp4"))
                .unwrap();
        assert!(args.contains(&"scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string()));
        assert!(args.contains(&"-an".to_string()));
        assert!(args.contains(&"+faststart".to_string()));
    }

    #[test]
    fn download_candidates_include_mirror_and_custom() {
        let urls = download_url_candidates("darwin-arm64", Some("https://example.com/ff"), None);
        assert_eq!(urls[0], "https://example.com/ff/ffmpeg-darwin-arm64.gz");
        assert!(urls
            .iter()
            .any(|u| u.contains("github.com/eugeneware/ffmpeg-static/releases/download/b6.1.1")));
        assert!(urls
            .iter()
            .any(|u| u.contains("registry.npmmirror.com/-/binary/ffmpeg-static/b6.1.1")));
    }

    #[test]
    fn unpack_gzip_and_raw_binary() {
        let dir = std::env::temp_dir().join("tbox-video-gz-test");
        let _ = fs::create_dir_all(&dir);
        let gz_part = dir.join("test.gz");
        let out_bin = dir.join("out.bin");

        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(b"fake-ffmpeg-binary").unwrap();
        let compressed = encoder.finish().unwrap();
        fs::write(&gz_part, compressed).unwrap();

        unpack_downloaded_binary(&gz_part, &out_bin).unwrap();
        assert_eq!(fs::read(&out_bin).unwrap(), b"fake-ffmpeg-binary");

        let raw_part = dir.join("raw.bin");
        let raw_out = dir.join("raw_out.bin");
        fs::write(&raw_part, b"ELF-raw-binary").unwrap();
        unpack_downloaded_binary(&raw_part, &raw_out).unwrap();
        assert_eq!(fs::read(&raw_out).unwrap(), b"ELF-raw-binary");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn end_to_end_probe_and_transcode_when_ffmpeg_available() {
        let Some(cand) = detect_system_ffmpeg().or_else(detect_managed_ffmpeg) else {
            return;
        };
        let dir = std::env::temp_dir().join("tbox-video-e2e-test");
        let _ = fs::create_dir_all(&dir);
        let src_mov = dir.join("sample.mov");
        let out_mp4 = dir.join("sample.mp4");
        let out_gif = dir.join("sample.gif");
        let out_mp3 = dir.join("sample.mp3");

        // 用 lavfi 生成 1 秒奇数分辨率测试视频（验证偶数保护 + 真实转码）
        let gen = bg_command(&cand.path)
            .args([
                "-hide_banner",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=1:size=321x241:rate=15",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&src_mov)
            .output()
            .expect("生成测试视频失败");
        assert!(
            gen.status.success(),
            "lavfi 生成失败: {}",
            String::from_utf8_lossy(&gen.stderr)
        );

        let probed = probe_video_blocking(&src_mov.to_string_lossy()).unwrap();
        assert!(probed.duration_secs.unwrap_or(0.0) >= 0.8);
        assert_eq!(probed.video_codec.as_deref(), Some("h264"));

        for (fmt, out) in [("mp4", &out_mp4), ("gif", &out_gif), ("mp3", &out_mp3)] {
            let req = ConvertVideoRequest {
                job_id: format!("test-{fmt}"),
                input_path: src_mov.to_string_lossy().into_owned(),
                output_format: fmt.to_string(),
                quality: "medium".to_string(),
                output_dir: None,
                output_path: Some(out.to_string_lossy().into_owned()),
                max_height: None,
                fps: None,
                remove_audio: false,
                overwrite: true,
            };
            let args = build_ffmpeg_args(&req, &src_mov, out).unwrap();
            let run = bg_command(&cand.path)
                .args(&args)
                .output()
                .expect("执行转码失败");
            assert!(
                run.status.success(),
                "{fmt} 转码失败: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert!(out.is_file() && fs::metadata(out).unwrap().len() > 0);
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
