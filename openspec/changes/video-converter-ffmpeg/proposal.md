## Why

当前 `/video-converter`（工具 id `2`）仍停留在演示阶段：前端仅用 `<input type="file">` 和 `setInterval` 模拟进度条，没有任何真实的视频探测或转码能力。同时许多开发者本机已经安装 `ffmpeg`（如 `/opt/ffmpeg`、Homebrew 等），另一些用户则没有预装。将视频格式转换升级为「系统 FFmpeg 优先 + 按需内置集成兜底」的真实可用工具，既能零配置复用系统已有能力，也能让未安装 FFmpeg 的用户一键集成并离线转码。

## What Changes

- **FFmpeg 引擎探测与按需集成**：
  - 默认 `auto` 模式按「系统 FFmpeg → TBox 内置托管版（`~/.toolbox/bin/ffmpeg`）→ 应用内置 sidecar」优先级解析；支持手动切换模式或指定自定义 `ffmpeg` 路径。
  - 系统未安装 FFmpeg 时，支持在页面一键从 `eugeneware/ffmpeg-static`（含 GitHub 与 `npmmirror` 镜像回退、自定义 URL）流式下载单文件 `.gz`、解压校验后集成至 `~/.toolbox/bin/`，并支持随时取消与清理。
- **视频元数据探测与真实转码**：
  - 优先调用 `ffprobe` 获取媒体信息，缺失 `ffprobe` 时自动回退到 `ffmpeg -hide_banner -i` 解析 stderr（适配仅带单文件 `ffmpeg` 的环境）。
  - 支持输出格式 `MP4` / `MOV` / `MKV` / `WebM` / `AVI` / `GIF` / `MP3` / `M4A`，支持 `copy`（无损快速封装）/ `high` / `medium` / `low` 质量档位，以及分辨率缩放（强制偶数维度保护）、目标帧率、去除音轨、自定义输出目录与防覆盖命名。
  - 通过 `-progress pipe:1 -nostats` 实时解析进度与倍速，经 Tauri 事件推送前端；支持随时取消任务并清理未完成输出文件。
- **前端体验与权限/Skill 联动**：
  - 接入 `tauri-plugin-dialog`（仅 Rust 端调用）与 WebView 文件拖拽，支持批量队列、任务状态追踪、完成后体积对比、打开所在目录与直接播放；全面改用主题 CSS 变量以支持深色模式。
  - 从 `App.vue` 的 `excludedFromCache` 移除 `VideoConverter`（拖拽监听由 `onActivated`/`onDeactivated` 管理），并更新 `src-tauri/skills/toolbox.media.md` 说明真实转换能力。

## Non-goals

- 不在 TBox 安装包中静态打包 ~80–120 MB 的 GPL FFmpeg 二进制（采用按需下载集成，避免安装包膨胀与多平台 CI 复杂度）。
- 不新增视频转码相关的 Agent tool（长耗时与本地磁盘写入副作用较大，仍由用户在工具页面操作）。
- 不涉及时间轴剪辑、多轨合成或硬件编解码器自动调优。

## Capabilities

### New Capabilities

- `video-converter`: 覆盖 FFmpeg 引擎探测与按需集成、视频元数据探测、多格式转码参数构建、实时进度与取消、批量队列与文件打开能力。

### Modified Capabilities

- `app-layer-tools-registered`: 更新「视频模拟转换」表述，明确 `/video-converter` 已接通真实 FFmpeg，但因长耗时与磁盘副作用仍不注册为 Agent tool。
- `skill-content-enrichment`: 更新 `toolbox.media.md` 中 `/video-converter`(2) 的真实能力说明与对话引导边界。

## Impact

- 前端：`src/views/VideoConverter.vue`、`src/App.vue`
- Rust：`src-tauri/Cargo.toml`、`src-tauri/capabilities/default.json`、`src-tauri/src/commands/mod.rs`、`src-tauri/src/commands/video.rs`、`src-tauri/src/lib.rs`
- Skill：`src-tauri/skills/toolbox.media.md`
- 工具元数据：工具 id `2`（`视频格式转换`）
