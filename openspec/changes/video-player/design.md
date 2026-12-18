## Context

TBox 已在 `commands/video.rs` 实现 FFmpeg 引擎探测与 `probe_video_blocking` 媒体信息解析。Tauri 2 在 macOS 上使用 WKWebView（底层 `AVPlayer`），对本地视频流有以下约束：
1. 原生 `<video src="http://127.0.0.1:port/...">` 必须正确响应 `HEAD` 与 `Range: bytes=0-1`（返回 `206 Partial Content`、`Content-Range` 与精确 `Content-Length`），绝不能对 Range 请求返回 `Transfer-Encoding: chunked`。
2. `AVPlayer` 不接受无 `Content-Length` 的 `Transfer-Encoding: chunked` `video/mp4` 直连地址；因此 FFmpeg 实时生成的 fragmented MP4（fMP4）流需要由前端通过 `fetch()` 读取流并喂入 `MediaSource`（MSE）`SourceBuffer`。

## Goals / Non-Goals

**Goals:**
- 零新增 `Cargo.toml` / `package.json` 依赖，复用 `std::net::TcpListener`、`uuid` 与已有 `video.rs` FFmpeg 探测/进程管理。
- 原生可播格式零转码直放；非原生格式无缝走 FFmpeg `remux`（H.264 极速换封装）或 `transcode`（`libx264` ultrafast + AAC fMP4）。
- 通过会话 Token + `MediaRegistry`（不允许 URL 传任意路径）确保本地回环服务安全。
- 跳转、切换或关闭页面时立即中止请求并终止 FFmpeg 子进程，无僵尸进程或后台声音泄漏。

**Non-Goals:**
- 不实现 `libmpv` 原生嵌入、软字幕渲染或多音轨选择。

## Decisions

1. **本地 HTTP/1.1 服务与安全边界**：
   - 惰性启动单实例 `TcpListener::bind("127.0.0.1:0")`，生成随机 128-bit `token`。
   - 前端调用 `prepare_video_playback(path, force_transcode)` 校验文件并分配 `media_id`（保留最近 64 条映射），返回受 token 保护的 `/media/<token>/<media_id>` 与 `/transcode/<token>/<media_id>` URL。
   - 错误 token 返回 `403`，未知 `media_id` 返回 `404`。

2. **播放模式判定矩阵**：
   - `force_transcode` → `transcode`
   - 原生音频 `mp3 | m4a | wav | aac`（无视频轨）→ `direct`
   - `mp4 | m4v | mov` 且视频为 `h264`（macOS 含 `hevc`）、音频为空或 `aac | mp3 | alac | flac | pcm_s16le | pcm_s16be` → `direct`
   - 非 macOS 下 `webm`（`vp8 | vp9 | av1` + `opus | vorbis`）→ `direct`
   - 其余容器但视频为 `h264` → `remux`（`-c:v copy -c:a aac`）
   - 其余全部 → `transcode`（`libx264 ultrafast zerolatency` + `scale=trunc(iw/2)*2:trunc(ih/2)*2` + `aac`）

3. **MSE 流式消费与防爆内存**：
   - `remux`/`transcode` 模式前端使用 `MediaSource` + `fetch(url, { signal })` 写入 `SourceBuffer`。
   - 按探针编解码动态构造 `codecs` 字符串并按 `MediaSource.isTypeSupported` 逐一尝试；实现约 25s 前瞻缓冲背压与 15s 滑窗 `sourceBuffer.remove`；若 MSE 不可用则回退直连 URL。
   - 跳转时中止旧 `fetch`（触发服务端断管立即 `child.kill()`）、服务端同时在启动新流前清理同一 `media_id` 的旧活跃 PID，避免快速拖拽堆积进程。

4. **共享组件与路由集成**：
   - `VideoPlayerSurface.vue` 封装全部播放引擎与自定义控制栏，被 `VideoPlayer.vue`（`/video-player`，工具 id `37`）与 `VideoConverter.vue`（预览弹窗）共同复用。
   - `VideoPlayer` 加入 `App.vue` `excludedFromCache`，切离页面即卸载释放资源。

## Risks / Trade-offs

- **WKWebView MSE codecs 匹配严格**：提供多组候选 `video/mp4; codecs="..."` 并在 `remux` 失败时自动降级 `transcode`。
- **高码率 4K 软件实时转码 CPU 占用高**：采用 `ultrafast` + `zerolatency` + `-g 48`，并在控制条清晰标识「实时转码」。
