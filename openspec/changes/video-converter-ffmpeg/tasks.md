## 1. 依赖与权限配置

- [x] 1.1 在 `src-tauri/Cargo.toml` 添加 `tauri-plugin-dialog = "2"` 与 `flate2 = "1"`（验证：`cargo check --manifest-path src-tauri/Cargo.toml`）
- [x] 1.2 在 `src-tauri/capabilities/default.json` 权限列表添加 `"dialog:default"`（验证：JSON 格式有效且 Tauri 构建通过）

## 2. Rust 后端引擎与转码模块（`src-tauri/src/commands/video.rs`）

- [x] 2.1 实现偏好持久化（`~/.toolbox/video_converter.json`）、`VideoRuntimeState`（活动任务取消/PID 与下载取消标志）与系统/托管/sidecar/自定义 FFmpeg 探测及 `get_ffmpeg_status` / `save_ffmpeg_prefs` / `remove_managed_ffmpeg` 命令（验证：`cargo test --manifest-path src-tauri/Cargo.toml --lib video`）
- [x] 2.2 实现 `download_managed_ffmpeg` / `cancel_ffmpeg_download`（支持 `eugeneware/ffmpeg-static` 与 `npmmirror` 镜像回退、`.gz` 流式下载解压、权限设置、`-version` 校验与原子落盘）（验证：单测覆盖候选 URL 与 gzip 解压）
- [x] 2.3 实现 `probe_video_file`（优先 `ffprobe` JSON，缺失时回退 `ffmpeg -hide_banner -i` 解析 stderr）与防覆盖输出路径解析及多格式参数构建（含 `copy` 校验与 H.264 偶数维度保护）（验证：单测覆盖解析与参数构建）
- [x] 2.4 实现 `convert_video`（`-progress pipe:1` 实时进度事件、`stderr` 尾部诊断、取消清理）与 `cancel_video_conversion`、原生对话框（`pick_video_files` / `pick_output_directory` / `pick_ffmpeg_binary`）及结果打开命令（`reveal_video_file` / `open_video_file`）（验证：真实 FFmpeg `lavfi` 端到端单测通过）
- [x] 2.5 在 `src-tauri/src/commands/mod.rs` 导出 `video`，在 `src-tauri/src/lib.rs` 注册 `tauri_plugin_dialog::init()`、`VideoRuntimeState`、全部 12 个视频命令并在 `RunEvent::Exit` 清理活动任务（验证：`cargo check --manifest-path src-tauri/Cargo.toml`）

## 3. 前端页面与联动

- [x] 3.1 重构 `src/views/VideoConverter.vue`：引擎状态与一键集成卡片、原生选择与 WebView 拖拽、批量任务队列与实时进度/倍速、格式/质量/高级参数面板、结果对比与打开操作、完整主题 CSS 变量适配深色模式（验证：`pnpm build`）
- [x] 3.2 更新 `src/App.vue` 移除 `excludedFromCache` 中的 `VideoConverter`（保留切换时队列状态），更新 `src-tauri/skills/toolbox.media.md` 说明真实视频转换能力（验证：`pnpm build`）

## 4. 最终验证

- [x] 4.1 运行 `cargo test --manifest-path src-tauri/Cargo.toml --lib video`、`cargo check --manifest-path src-tauri/Cargo.toml`、`pnpm build` 与 `openspec validate "video-converter-ffmpeg"` 全部通过
