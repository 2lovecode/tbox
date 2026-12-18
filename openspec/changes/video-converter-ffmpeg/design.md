## Context

TBox 是基于 Tauri 2 + Vue 3 + Rust 的本地开发者工具箱。现有 `src/views/VideoConverter.vue` 仅通过浏览器 `<input type="file">` 选取文件并用 `setInterval` 模拟进度。在桌面端，macOS/Linux/Windows 用户从 Finder/Dock/开始菜单启动 GUI 应用时，`PATH` 往往比终端精简；部分用户本机已有独立 `ffmpeg`（如 `/opt/ffmpeg`、`/opt/homebrew/bin/ffmpeg`，且不一定配套 `ffprobe`），另一些用户则完全未安装 `ffmpeg`。

## Goals / Non-Goals

**Goals:**
- 系统已有 FFmpeg 时零配置优先使用；系统没有时提供一键下载并集成到 `~/.toolbox/bin/`，也支持自定义路径。
- 探测与转码不强依赖 `ffprobe`，单文件 `ffmpeg` 即可完成时长/分辨率/编码探测与精确进度计算。
- 通过 `tauri-plugin-dialog`（仅 Rust 侧）与 WebView 原生拖拽获取真实本地路径，支持批量转换、取消与残留清理。
- 保持 `package.json` / `pnpm-lock.yaml` 不变，避免破坏 CI `--frozen-lockfile`。

**Non-Goals:**
- 不将 FFmpeg 打包进安装包，不引入 GPL 静态产物分发负担。
- 不为视频转码注册 Agent tool。

## Decisions

1. **FFmpeg 探测优先级与偏好持久化**：
   - 偏好保存在 `~/.toolbox/video_converter.json`（`sourceMode`: `auto` | `system` | `managed` | `custom`，`customPath`）。
   - `auto` 模式顺序：`system` → `managed`（`~/.toolbox/bin/ffmpeg`）→ `bundled`（可执行文件同目录 sidecar）。
   - `detect_system_ffmpeg` 按 `PATH` → 平台常见路径（macOS 含 `/opt/homebrew/bin/ffmpeg`、`/usr/local/bin/ffmpeg`、`/opt/ffmpeg`、`/opt/local/bin/ffmpeg`、`/usr/bin/ffmpeg`；Linux 含 `/usr/bin/ffmpeg`、`/usr/local/bin/ffmpeg`、`/snap/bin/ffmpeg`、`~/.local/bin/ffmpeg`；Windows 含 `where ffmpeg` 与 WinGet/Scoop/Chocolatey/`C:\ffmpeg\bin`）→ Unix 登录 shell `$SHELL -lc 'command -v ffmpeg'`（2 秒超时）探测，排除 `managed_ffmpeg_path()` 并以 `-version` 校验。

2. **按需集成内置 FFmpeg**：
   - 从 `eugeneware/ffmpeg-static`（`b6.1.1` → `b6.0`）按平台标签（`darwin-arm64` / `darwin-x64` / `linux-x64` / `linux-arm64` / `win32-x64` / `win32-ia32`）构建下载候选 URL，自动附加 `registry.npmmirror.com/-/binary/ffmpeg-static` 镜像回退，并支持 `FFMPEG_BINARIES_URL` 与前端自定义 URL。
   - 流式写入 `.download.part`，按需通过 `flate2::read::GzDecoder` 解压（校验 gzip 魔数 `0x1f, 0x8b`，若遇到未压缩二进制也兼容处理）到 `.tmp`，Unix 设 `0o755`，执行 `-version` 校验通过后原子重命名落盘（Windows 先删除旧目标再重命名）。

3. **无 `ffprobe` 回退探测**：
   - 若同目录或系统存在 `ffprobe`，优先使用 `ffprobe -v quiet -print_format json -show_format -show_streams`。
   - 若缺失或失败，回退运行 `ffmpeg -hide_banner -i <path>`，从 stderr 提取 `Duration: HH:MM:SS.xx`、`bitrate: N kb/s`、`Video: ... WxH ... fps` 与 `Audio: ...`。

4. **转码参数与奇数维度防御**：
   - `copy` 模式仅支持视频容器且未开启分辨率/帧率调整，否则返回明确错误（前端同步禁用）。
   - H.264（`mp4` / `mov` / `mkv`）强制 `-pix_fmt yuv420p`，并附加偶数维度滤镜（原尺寸 `scale=trunc(iw/2)*2:trunc(ih/2)*2`，缩放 `scale=-2:'min(H,trunc(ih/2)*2)':flags=lanczos`），避免录屏奇数尺寸报错。
   - `webm` 用 `libvpx-vp9` + `libopus`；`avi` 用 `mpeg4 -vtag xvid` + `libmp3lame`；`gif` 用单次 `palettegen`/`paletteuse`；`mp3`/`m4a` 用 `-vn` 提取音频。

5. **实时进度、取消与退出清理**：
   - 启用 `-progress pipe:1 -nostats`；独立线程读取 stderr 尾部 40 行用于失败诊断，工作线程逐行解析 stdout 进度（支持 `out_time_us` 与 `out_time=HH:MM:SS.fff` 兜底，忽略 `"N/A"` 与负值），约 100ms 节流派发 `video://convert-progress`。
   - `VideoRuntimeState` 记录 `active_jobs`（`cancel: AtomicBool` + `pid: u32`）与 `ffmpeg_download_cancel`；取消时设标志并用平台原生命杀进程（Unix `kill -TERM`，Windows `taskkill /PID ... /T /F`）立即中断阻塞读取，转换线程回收子进程并删除未完成输出文件；`RunEvent::Exit` 时调用 `cancel_all()`。

## Risks / Trade-offs

- **GitHub 访问受限网络**：通过 `npmmirror` 镜像回退与自定义 URL 入口缓解。
- **部分静态 FFmpeg 精简构建缺少特定编码器（如 `libvpx-vp9`）**：若转码失败，捕获 stderr 尾部信息并清晰呈现给用户，同时保留系统 FFmpeg（通常包含完整编码器）作为优先引擎。
- **Windows 弹窗闪烁**：所有后台 `Command` 在 Windows 下设置 `creation_flags(0x08000000)`（`CREATE_NO_WINDOW`）。
