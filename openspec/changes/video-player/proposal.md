## Why

TBox 在视频格式转换（`/video-converter`）之后，用户经常需要直接预览源文件或检查转换后的成片（包含 MKV、AVI、FLV、WMV、TS 等 WebView 无法直接播放的格式），而目前仍需跳转外部系统播放器。内置一个零打包体积膨胀的轻量级全格式视频播放器，既能作为独立工具（`/video-player`，工具 id `37`）日常使用，也能无缝嵌入视频转换页提供即时预览。

## What Changes

- **轻量级本地流式播放引擎（零新增外部依赖）**：
  - 在 Rust 后端新增 `video_player` 模块，内置仅绑定 `127.0.0.1:0` 的极简 HTTP/1.1 服务（随机 128-bit 会话 Token + 注册式 `media_id` 映射）。
  - **原生格式直放（`direct`）**：MP4 / MOV / M4V / MP3 / M4A / WAV（非 macOS 含 WebM）通过完整 HTTP `HEAD` 与 `Range: bytes=...` / `206 Partial Content` 直出，秒开且支持瞬时拖拽。
  - **全格式兼容（`remux` / `transcode`）**：复用已有 FFmpeg 引擎输出 fragmented MP4（`frag_keyframe+empty_moov+default_base_moof`），前端通过 `MediaSource`（MSE）+ `fetch()` 流式消费（规避 macOS WKWebView `AVPlayer` 对 chunked MP4 的限制），支持无损换封装与实时转流、`-ss` 跳转重起流及断管自动终止子进程。
- **共享播放器组件与双入口**：
  - 新增共享组件 `src/components/VideoPlayerSurface.vue`（自适应深色画布、自定义进度条/缓冲条、倍速 `0.5x–2x`、音量/静音、全屏、快捷键与自动降级）。
  - 新增独立工具页 `src/views/VideoPlayer.vue`（工具 id `37`，路由 `/video-player`，支持多文件播放列表、拖拽、连播）。
  - 在 `src/views/VideoConverter.vue` 接入内置预览弹窗，点击「预览」/「播放」直接在应用内预览，并保留「系统打开」「在独立播放器中打开」入口。
- **工具注册、路由与 Skill 同步**：
  - 在 `tool.rs`（`create_all_tables` 与 `add_missing_tools`）、`router/main.ts`、`ToolboxPage.vue`、`SpotlightSearch.vue`、`App.vue`（加入 `excludedFromCache`）和 `src-tauri/skills/toolbox.media.md` 注册并记录工具 `37`。

## Non-goals

- 不集成 `libmpv` / VLC 等重型原生动态库，不增加跨平台构建与安装包体积负担。
- 不实现 ASS/SRT 外挂或内嵌软字幕渲染、多音轨切换。
- 不新增视频播放相关的 Agent tool。

## Capabilities

### New Capabilities

- `video-player`: 覆盖本地安全流式服务（Token 校验 + HTTP 206 Range）、Direct/Remux/Transcode 播放模式判定、FFmpeg fMP4 实时转流与跳转清理、独立 `/video-player` 页面及 `/video-converter` 内置预览。

### Modified Capabilities

- `tool-registry`: 在 SQLite 工具表与前端路由映射中新增工具 `37`「视频播放器」。
- `skill-content-enrichment`: 在 `toolbox.media.md` 中收录 `/video-player`(37) 的能力说明与引导样本。

## Impact

- Rust：`src-tauri/src/commands/video.rs`、`src-tauri/src/commands/video_player.rs`、`src-tauri/src/commands/mod.rs`、`src-tauri/src/commands/tool.rs`、`src-tauri/src/lib.rs`
- 前端：`src/components/VideoPlayerSurface.vue`、`src/views/VideoPlayer.vue`、`src/views/VideoConverter.vue`、`src/router/main.ts`、`src/views/ToolboxPage.vue`、`src/components/SpotlightSearch.vue`、`src/App.vue`
- Skill：`src-tauri/skills/toolbox.media.md`
