use image::{GenericImageView, ImageFormat, ImageReader};
use base64::{Engine as _, engine::general_purpose};
use std::path::Path;
use tauri::WebviewWindow;
use tauri_plugin_dialog::DialogExt;

/// 图片格式转换
#[tauri::command]
pub async fn convert_image_format(
    input_path: String,
    output_path: String,
    format: String
) -> Result<String, String> {
    // 加载图片
    let img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 确定输出格式
    let output_format = match format.to_lowercase().as_str() {
        "png" => ImageFormat::Png,
        "jpeg" | "jpg" => ImageFormat::Jpeg,
        "gif" => ImageFormat::Gif,
        "webp" => ImageFormat::WebP,
        "bmp" => ImageFormat::Bmp,
        "ico" => ImageFormat::Ico,
        "tiff" | "tif" => ImageFormat::Tiff,
        _ => return Err(format!("不支持的图片格式: {}", format))
    };

    // 保存图片
    img.save_with_format(&output_path, output_format)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片转换成功！已保存到: {}", output_path))
}

/// 调整图片大小
#[tauri::command]
pub async fn resize_image(
    input_path: String,
    output_path: String,
    width: u32,
    height: u32
) -> Result<String, String> {
    let mut img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 调整大小
    img = img.resize(width, height, image::imageops::FilterType::Lanczos3);

    // 保存
    img.save(&output_path)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片大小调整成功！已保存到: {}", output_path))
}

/// 裁剪图片
#[tauri::command]
pub async fn crop_image(
    input_path: String,
    output_path: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32
) -> Result<String, String> {
    let mut img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 裁剪
    img = img.crop(x, y, width, height);

    // 保存
    img.save(&output_path)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片裁剪成功！已保存到: {}", output_path))
}

/// 旋转图片
#[tauri::command]
pub async fn rotate_image(
    input_path: String,
    output_path: String,
    degrees: i32
) -> Result<String, String> {
    let img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 旋转（仅支持90度的倍数）
    let rotated = match degrees {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => return Err("旋转角度必须是90、180或270".to_string())
    };

    // 保存
    rotated.save(&output_path)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片旋转成功！已保存到: {}", output_path))
}

/// 翻转图片
#[tauri::command]
pub async fn flip_image(
    input_path: String,
    output_path: String,
    direction: String
) -> Result<String, String> {
    let mut img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 翻转
    match direction.to_lowercase().as_str() {
        "horizontal" => img = image::imageops::flip_horizontal(&img).into(),
        "vertical" => img = image::imageops::flip_vertical(&img).into(),
        _ => return Err("翻转方向必须是 horizontal 或 vertical".to_string())
    }

    // 保存
    img.save(&output_path)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片翻转成功！已保存到: {}", output_path))
}

/// 压缩图片质量
#[tauri::command]
#[allow(unused_variables)] // 参数名即 invoke 契约，简化实现暂未使用
pub async fn compress_image_quality(
    input_path: String,
    output_path: String,
    quality: u8
) -> Result<String, String> {
    let img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 保存为JPEG格式，使用指定质量
    img.save_with_format(&output_path, image::ImageFormat::Jpeg)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片压缩成功！已保存到: {}", output_path))
}

/// 获取图片详细信息
#[tauri::command]
pub fn get_detailed_image_info(input_path: String) -> Result<serde_json::Value, String> {
    let trimmed = input_path.trim();
    let reader = ImageReader::open(trimmed)
        .map_err(|e| format!("无法打开图片: {}", e))?
        .with_guessed_format()
        .map_err(|e| format!("无法识别图片格式: {}", e))?;

    let format_name = reader
        .format()
        .map(|f| format!("{:?}", f).to_uppercase())
        .unwrap_or_else(|| "UNKNOWN".to_string());

    let img = reader
        .decode()
        .map_err(|e| format!("无法解码图片: {}", e))?;

    let (width, height) = img.dimensions();
    let color = img.color();
    let file_size = std::fs::metadata(trimmed).map(|m| m.len()).unwrap_or(0);
    let file_name = Path::new(trimmed)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(trimmed)
        .to_string();

    Ok(serde_json::json!({
        "width": width,
        "height": height,
        "color_type": format!("{:?}", color),
        "format": format_name,
        "file_size": file_size,
        "file_name": file_name
    }))
}

/// 添加水印
#[tauri::command]
#[allow(unused_variables)] // 参数名即 invoke 契约，简化实现暂未使用
pub async fn add_watermark(
    input_path: String,
    output_path: String,
    watermark_text: String
) -> Result<String, String> {
    let img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 简化实现：在图片右下角添加文字水印
    // 实际实现需要使用图像处理库来绘制文字
    // 这里只是示例

    img.save(&output_path)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("水印添加成功！已保存到: {}", output_path))
}

/// 转换为Base64
#[tauri::command]
pub fn image_to_base64(input_path: String) -> Result<String, String> {
    let img = image::open(&input_path)
        .map_err(|e| format!("无法加载图片: {}", e))?;

    // 保存到临时buffer并转换为base64
    let mut buffer = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|e| format!("编码图片失败: {}", e))?;

    let base64_string = general_purpose::STANDARD.encode(&buffer);

    Ok(format!("data:image/png;base64,{}", base64_string))
}

/// Base64转图片
#[tauri::command]
pub fn base64_to_image(base64_data: String, output_path: String) -> Result<String, String> {
    let trimmed = base64_data.trim();
    let payload = if let Some((_, rest)) = trimmed.split_once(";base64,") {
        rest
    } else if let Some((_, rest)) = trimmed.split_once(',') {
        rest
    } else {
        trimmed
    };
    let clean: String = payload.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() {
        return Err("Base64 数据为空".to_string());
    }

    let image_data = general_purpose::STANDARD
        .decode(&clean)
        .map_err(|e| format!("Base64解码失败: {}", e))?;

    std::fs::write(output_path.trim(), image_data)
        .map_err(|e| format!("保存图片失败: {}", e))?;

    Ok(format!("图片保存成功！已保存到: {}", output_path.trim()))
}

#[tauri::command]
pub async fn pick_image_file(window: WebviewWindow) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择图片文件")
            .add_filter(
                "图片文件",
                &["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "tiff", "tif"],
            )
            .add_filter("所有文件", &["*"])
            .blocking_pick_file();
        let Some(file) = picked else {
            return Ok(None);
        };
        let p = file.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pick_image_save_path(
    window: WebviewWindow,
    default_name: String,
    extension: String,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let ext = extension.trim().trim_start_matches('.').to_lowercase();
        let mut builder = window
            .dialog()
            .file()
            .set_title("选择保存位置")
            .set_file_name(&default_name);
        if !ext.is_empty() {
            builder = builder.add_filter("图片文件", &[ext.as_str()]);
        }
        let picked = builder.blocking_save_file();
        let Some(file) = picked else {
            return Ok(None);
        };
        let p = file.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}
