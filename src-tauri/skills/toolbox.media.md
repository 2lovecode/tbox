---
name: 媒体与文档
description: 图片压缩、视频格式选择、PDF 合并分割压缩水印、图片↔Base64/信息、二维码与条码。纯文本 Base64 用 encoding。
tool_id: image.info, image.to_base64, qrcode.generate, qrcode.parse, barcode.generate
toolbox_id: 1, 2, 4, 25, 29, 37
keywords: 图片压缩, 视频转换, 视频播放, 播放器, MKV, AVI, PDF, 合并PDF, 二维码, 条形码, CODE128, EAN, 图片转Base64, QR
avoid_keywords: JSON, Base64文本编解码工具, 屏幕标尺
---

# 媒体与文档

## 何时使用 / 何时不用

- **用**：图片压缩、视频输出格式、PDF 处理、图片↔Base64/详情、二维码/条码
- **不用**：纯文本 Base64 → `encoding`；量屏幕 → `toolbox.design`

全部为工具箱页面。图片信息、图片转 Base64、二维码与条码可调用：`image.info`、`image.to_base64`、`qrcode.generate`、`qrcode.parse`、`barcode.generate`。

图片压缩画布、视频真实转码、本地视频播放、PDF 本地处理 **没有** Agent tool。

## 页面完整能力

- `/image-compression`(1)：选图/拖拽 Canvas 压缩；quality / maxWidth / maxHeight / 输出格式（JPEG/WebP/PNG）；对比与下载
- `/video-converter`(2)：真实 FFmpeg 视频格式转换（优先探测并使用系统 FFmpeg，缺失时支持一键下载集成内置版或自定义路径）；支持 MP4/MOV/MKV/WebM/AVI/GIF/MP3/M4A，质量档位 copy/high/medium/low、分辨率缩放、帧率、去音轨、批量队列、实时进度、取消与内置预览
- `/video-player`(37)：内置轻量级视频播放器；MP4/MOV/MP3/M4A 等原生直放，MKV/AVI/FLV/WMV/TS 等借助 FFmpeg 实时转流兼容；支持播放列表、倍速、全屏与快捷键
- `/pdf-toolbox`(4)：真实本地 PDF 合并（多选排序）/ 拆分（按每 N 页或页码范围）/ 压缩 / ASCII 水印（原生文件与保存对话框，支持打开所在目录）
- `/image-tools`(25)：原生选图与保存；格式转换（PNG/JPEG/WebP/GIF/BMP/ICO/TIFF）· 尺寸与旋转/翻转变换 · 图片→Base64 · Base64→图片保存 · 详细信息
- `/qrcode-tools`(29)：生成二维码（可调尺寸）· 解析 · 条码 CODE128/EAN13/EAN8/UPC/CODE39

## 样本

**用户**：压缩图 → 引导 `/image-compression`（画布压缩，无工具）  
**用户**：把 MOV 视频转成 MP4 → 引导 `/video-converter`（支持系统 FFmpeg 与一键内置集成，无工具）  
**用户**：播放本地 MKV / AVI / MP4 视频 → 引导 `/video-player`（内置轻量级视频播放器，支持原生直放与 FFmpeg 实时兼容，无工具）  
**用户**：图转 Base64 → `image.to_base64`  
**用户**：生成二维码 → `qrcode.generate`
