# Video Converter

## Purpose

为 TBox `/video-converter`（工具 id `2`）提供本地真实视频格式转换能力，优先复用系统已安装的 FFmpeg，缺失时支持一键按需下载集成内置版本，并提供元数据探测、多格式转码、实时进度、取消清理与批量队列管理。

## ADDED Requirements

### Requirement: FFmpeg Engine Detection And Managed Integration
系统 MUST 按确定优先级解析可用的 `ffmpeg` 可执行文件，并在缺失时支持按需集成。

- 默认 `auto` 模式 MUST 优先探测系统 `ffmpeg`（`PATH` → 平台常见路径含 `/opt/ffmpeg`、`/opt/homebrew/bin/ffmpeg` 等 → Unix 登录 shell 兜底，且排除托管路径），若系统不可用则依次回退到 TBox 内置托管版（`~/.toolbox/bin/ffmpeg`，Windows 为 `ffmpeg.exe`）与相邻 sidecar。
- 用户 MUST 可切换引擎模式（`auto` / `system` / `managed` / `custom`）、指定自定义路径，或在缺失时一键下载集成内置版（支持镜像回退与取消下载）及移除内置版。
- 下载完成后 MUST 校验可执行文件（`-version` 成功）再原子落盘。

#### Scenario: System FFmpeg is preferred in auto mode
- **WHEN** 本机已安装系统 `ffmpeg`（例如 `/opt/ffmpeg`）且用户处于 `auto` 模式
- **THEN** `get_ffmpeg_status` 返回就绪状态，活跃来源为 `system` 并展示对应版本与路径

#### Scenario: Managed FFmpeg download and verification
- **WHEN** 系统无 `ffmpeg` 且用户触发一键下载集成内置 FFmpeg
- **THEN** 后端流式下载并解压至 `~/.toolbox/bin/`、通过 `-version` 校验，并向前端派发进度与成功事件

### Requirement: Video Metadata Probe Without Requiring Ffprobe
系统 MUST 支持在不强依赖独立 `ffprobe` 的情况下探测本地视频元数据。

- 若存在同目录或系统 `ffprobe`，优先通过 JSON 输出获取时长、分辨率、视频/音频编码、帧率与码率。
- 若不存在 `ffprobe`，MUST 回退为执行 `ffmpeg -hide_banner -i <path>` 并解析 stderr 中的媒体流与时长信息。
- 若 FFmpeg 暂未就绪，仍 MUST 返回文件名、体积与扩展名等基础文件信息。

#### Scenario: Probe succeeds when only ffmpeg binary exists
- **WHEN** 环境仅存在 `/opt/ffmpeg` 而无 `ffprobe`
- **THEN** `probe_video_file` 通过解析 `ffmpeg -i` 输出返回正确的时长、分辨率与编码字段

### Requirement: Multi-Format Video Conversion And Safe Output Naming
系统 MUST 支持多格式、多质量档位转码并保护源文件不被意外覆盖。

- 支持输出格式：`mp4`、`mov`、`mkv`、`webm`、`avi`、`gif`、`mp3`、`m4a`。
- 支持质量模式：`copy`、`high`、`medium`、`low`；当目标为 `gif`/`mp3`/`m4a` 或开启分辨率/帧率调整时 MUST 拒绝 `copy` 模式。
- H.264 转码 MUST 自动保证输出宽高为偶数，防止奇数尺寸视频转码失败。
- 未开启覆盖且目标路径已存在或与输入路径相同时，MUST 自动生成 `_converted` / `_converted_N` 后缀路径。

#### Scenario: Copy mode rejected for audio extraction
- **WHEN** 用户选择输出格式 `mp3` 且质量模式为 `copy`
- **THEN** 参数校验返回明确的中文错误提示，不启动无效转码

#### Scenario: Output path avoids overwriting source file
- **WHEN** 输入为 `demo.mp4`、输出格式为 `mp4` 且未开启覆盖
- **THEN** 解析出的输出路径为同目录下的 `demo_converted.mp4`（若已存在则递增后缀）

### Requirement: Real-Time Progress, Cancellation, And Cleanup
转码过程 MUST 实时推送进度并支持随时安全取消。

- 转码进程使用 `-progress pipe:1 -nostats` 实时汇报进度百分比与倍速，经 `video://convert-progress` 事件推送前端。
- 用户取消转码或应用退出时 MUST 立即终止对应子进程并删除未完成的输出文件，不留残留进程或损坏文件。

#### Scenario: Cancelling an active conversion removes partial output
- **WHEN** 转码进行中用户调用 `cancel_video_conversion`
- **THEN** FFmpeg 进程被终止，未完成的目标文件被删除，前端任务状态标记为已取消

### Requirement: Native File Picking, Drag-Drop, Batch Queue, And Output Actions
页面 MUST 支持原生多选、拖拽添加、批量转换与结果打开，且适配深色主题。

- 通过 Rust 侧 `tauri-plugin-dialog` 选择视频文件、输出目录与自定义 FFmpeg；通过 WebView `onDragDropEvent` 支持拖入本地文件。
- 完成后支持展示体积变化比例，并调用 `tauri-plugin-opener` 打开所在目录或默认播放器播放。

#### Scenario: Batch queue processes multiple videos sequentially
- **WHEN** 用户添加多个视频文件并点击批量转换
- **THEN** 前端按队列依次执行转换，每项独立展示进度、耗时与结果体积
