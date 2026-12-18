# Video Player

## Purpose

为 TBox 提供内置轻量级全格式视频播放器，通过本地回环流服务与 FFmpeg 实时转流支持 MP4/MOV 等原生格式直放以及 MKV/AVI/FLV/WMV/TS 等格式兼容播放，并提供独立工具页面与视频转换页内置预览。

## ADDED Requirements

### Requirement: Local Loopback Media Server With Token And HTTP Range Support
系统 MUST 启动仅绑定本机回环地址的轻量级本地 HTTP/1.1 流服务以安全提供本地媒体播放。

- 服务 MUST 仅监听 `127.0.0.1:0` 并生成随机 128-bit 会话 Token；URL MUST 仅使用注册后的 `media_id`，MUST NOT 接受任意磁盘路径参数。
- 错误 Token 请求 MUST 返回 `403`，未知 `media_id` MUST 返回 `404`。
- 原生直放端点 `/media/<token>/<media_id>` MUST 正确处理 `HEAD` 与 `Range: bytes=...` 请求，返回 `206 Partial Content`、`Content-Range` 与精确 `Content-Length`（不得混用 `Transfer-Encoding: chunked`），越界 Range 返回 `416`。

#### Scenario: Range probe returns 206 Partial Content
- **WHEN** 播放器向 `/media/<token>/<media_id>` 发送 `Range: bytes=0-1`
- **THEN** 服务返回 HTTP `206`、`Content-Range: bytes 0-1/<total>`、`Content-Length: 2` 与精确的 2 字节内容

#### Scenario: Invalid token is rejected
- **WHEN** 请求携带错误会话 Token 访问媒体端点
- **THEN** 服务返回 HTTP `403` 且不读取任何本地文件

### Requirement: Multi-Format Playback Mode Selection And FFmpeg Live Streaming
系统 MUST 根据媒体探测结果自动选择最优播放模式，并在非原生格式时借助 FFmpeg 实时转流。

- 原生兼容的容器与编码（如 H.264/AAC 的 MP4/MOV、原生音频 MP3/M4A/WAV）MUST 选择 `direct` 直放模式，零转码开销。
- 非原生容器但视频为 H.264 时 MUST 优先选择 `remux` 无损换封装模式；其余格式（AVI/FLV/WMV/MKV-HEVC/ProRes 等）MUST 选择 `transcode` 实时转码模式，输出 fragmented MP4（`frag_keyframe+empty_moov+default_base_moof`）流。
- 当 `direct` 或 `remux` 播放失败且 FFmpeg 可用时，播放器 MUST 自动降级为 `transcode`；当缺少 FFmpeg 且遇到非原生格式时，MUST 提示引导集成 FFmpeg 或使用系统播放器打开。

#### Scenario: MKV or AVI plays via FFmpeg fragmented MP4 stream
- **WHEN** 用户播放本地 `.mkv` 或 `.avi` 视频且本地 FFmpeg 可用
- **THEN** 后端通过 `/transcode/<token>/<media_id>` 输出含 `ftyp`/`moov`/`moof` 的 fMP4 流，前端正常播放画面与声音

### Requirement: Streaming Seek And Subprocess Lifecycle Cleanup
流式播放 MUST 支持任意时间点跳转，并在切换、关闭或应用退出时彻底清理 FFmpeg 子进程。

- 跳转时携带 `?start=<secs>`（服务端在 `-i` 之前传入 `-ss`），并在启动新流前终止同一 `media_id` 的旧活跃 FFmpeg 进程。
- 客户端断开连接、调用 `release_video_playback` 或应用退出时 MUST 立即终止对应 FFmpeg 子进程。

#### Scenario: Seeking replaces previous FFmpeg stream process
- **WHEN** 流式播放过程中用户拖拽进度条触发新位置请求
- **THEN** 旧 FFmpeg 转流进程被立即终止，新流从目标时间点开始输出

### Requirement: Standalone Video Player Page And Converter Built-In Preview
系统 MUST 提供独立「视频播放器」页面及「视频格式转换」页内置预览弹窗。

- 独立页面 `/video-player`（工具 id `37`）MUST 支持原生多选打开、文件拖拽、播放列表（点击切换、播完自动下一首、移除/清空）、自定义控制条（进度与缓冲、±5s、倍速 `0.5x–2x`、音量静音、全屏）与播放快捷键。
- `/video-converter` 任务行点击「预览」或「播放」MUST 弹出内置播放器预览，并保留「系统打开」「打开所在目录」「在独立播放器中打开」快捷操作。

#### Scenario: Playing converted video in VideoConverter opens built-in preview
- **WHEN** 用户在视频格式转换页点击已完成任务的「播放」按钮
- **THEN** 页面弹出内置视频播放器弹窗并开始播放该输出文件
