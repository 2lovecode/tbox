## 1. 后端流式播放与工具注册

- [x] 1.1 在 `src-tauri/src/commands/video.rs` 将 `bg_command`、`terminate_process_by_pid`、`probe_video_blocking` 设为 `pub(crate)` 并导出 `resolve_active_ffmpeg_path`（验证：`cargo check`）
- [x] 1.2 新建 `src-tauri/src/commands/video_player.rs`：实现回环 HTTP/1.1 服务（Token 校验、Range 206、FFmpeg chunked fMP4 转流、同 `media_id` 旧流清理）、`decide_playback_mode`、`build_stream_ffmpeg_args`、`prepare_video_playback`、`release_video_playback`、`pick_playable_media_files` 及完整单测/回环集成测试（验证：`cargo test --lib video_player`）
- [x] 1.3 在 `src-tauri/src/commands/mod.rs`、`src-tauri/src/lib.rs`、`src-tauri/src/commands/tool.rs` 注册 `video_player` 模块、状态管理、退出清理与工具 `37`「视频播放器」（验证：`cargo check`）

## 2. 前端组件、独立页面与转换页预览

- [x] 2.1 新建 `src/components/VideoPlayerSurface.vue`：实现 Direct / MSE(fMP4) 双模式播放、自动降级、背压与滑窗清理、流式跳转、倍速/音量/全屏/快捷键控制栏（验证：`pnpm build`）
- [x] 2.2 新建 `src/views/VideoPlayer.vue` 并接入 `src/router/main.ts`、`src/views/ToolboxPage.vue`、`src/components/SpotlightSearch.vue`、`src/App.vue`（加入 `excludedFromCache`）与 `src-tauri/skills/toolbox.media.md`（验证：`pnpm build`）
- [x] 2.3 更新 `src/views/VideoConverter.vue` 接入内置预览弹窗（支持预览源视频与转换结果、快捷键隔离、一键跳转独立播放器）（验证：`pnpm build`）

## 3. 全量验证

- [x] 3.1 运行 `cargo check`、`cargo test --lib video_player`、`cargo test --lib video`、`pnpm build` 与 `openspec validate "video-player"` 全部通过
