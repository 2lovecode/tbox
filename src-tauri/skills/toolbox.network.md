---
name: 网络调试
description: 真实延迟/抖动/下载/上传测速、HTTP GET/POST/PUT/DELETE/PATCH/HEAD 联调（Query 参数/自定义 Headers/Body/响应头/历史）。只拆 URL 用 encoding。
tool_id: http.request
toolbox_id: 8, 17
keywords: 网速, 测速, speed test, HTTP, API请求, GET, POST, PUT, DELETE, Headers
avoid_keywords: URL解析成JSON, curl危险命令
---

# 网络调试

## 何时使用 / 何时不用

- **用**：发 HTTP 请求（`http.request`，需用户批准）；真实网络测速引导至 `/network-speed-test` 页面
- **不用**：只拆 URL → `encoding` 的 `url.parse`；任意 shell 下载 → `os.shell`（常被拒）

## 页面完整能力

- `/network-speed-test`(8)：真实 HTTP Ping/抖动、流式下载与上传测速，支持自定义端点、体量档位与本地历史记录
- `/http-request`(17)：GET/POST/PUT/DELETE/PATCH/HEAD · Query 同步 · 自定义 Headers/预设 · Body · 状态/耗时/响应头/JSON 格式化与历史（`http_request`）

## 样本

**用户**：测网速 → 引导 `/network-speed-test`（真实 HTTP 测速）  
**用户**：发 POST → `http.request`
