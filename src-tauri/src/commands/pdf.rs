use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Bookmark, Document, Object, ObjectId, Stream};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tauri::WebviewWindow;
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct PdfInfo {
    pub path: String,
    pub file_name: String,
    pub file_size: u64,
    pub page_count: usize,
    pub version: String,
}

#[derive(Serialize)]
pub struct PdfMergeResult {
    pub output_path: String,
    pub page_count: usize,
    pub output_size_bytes: u64,
}

#[derive(Serialize)]
pub struct PdfSplitResult {
    pub output_files: Vec<String>,
    pub total_pages: usize,
}

#[derive(Serialize)]
pub struct PdfCompressResult {
    pub output_path: String,
    pub original_size: u64,
    pub compressed_size: u64,
    pub saved_percentage: f64,
}

#[derive(Serialize)]
pub struct PdfWatermarkResult {
    pub output_path: String,
    pub page_count: usize,
    pub output_size_bytes: u64,
}

#[tauri::command]
pub async fn get_pdf_info(input_path: String) -> Result<PdfInfo, String> {
    let trimmed = input_path.trim().to_string();
    let doc = Document::load(&trimmed).map_err(|e| format!("无法加载 PDF 文件: {}", e))?;
    let file_size = std::fs::metadata(&trimmed)
        .map_err(|e| format!("无法读取文件信息: {}", e))?
        .len();
    let file_name = Path::new(&trimmed)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&trimmed)
        .to_string();
    let page_count = doc.get_pages().len();
    Ok(PdfInfo {
        path: trimmed,
        file_name,
        file_size,
        page_count,
        version: doc.version,
    })
}

#[tauri::command]
pub async fn merge_pdfs(
    input_paths: Vec<String>,
    output_path: String,
) -> Result<PdfMergeResult, String> {
    if input_paths.len() < 2 {
        return Err("请至少选择两个 PDF 文件进行合并".to_string());
    }

    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut ordered_page_ids: Vec<ObjectId> = Vec::new();
    let mut first_version = "1.5".to_string();

    for (idx, path) in input_paths.iter().enumerate() {
        let mut doc = Document::load(path.trim())
            .map_err(|e| format!("无法加载 PDF 文件 {}: {}", path, e))?;
        if idx == 0 {
            first_version = doc.version.clone();
        }
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_page_num, page_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(page_id) {
                documents_pages.insert(page_id, obj.clone());
                ordered_page_ids.push(page_id);
            }
        }
        documents_objects.extend(doc.objects);
    }

    if ordered_page_ids.is_empty() {
        return Err("所选 PDF 文件中没有可合并的页面".to_string());
    }

    let mut merged = Document::with_version(first_version);
    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects.iter() {
        match object.type_name().unwrap_or("") {
            "Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((*object_id, object.clone()));
                }
            }
            "Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dict) = existing.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        if let Some((id, _)) = pages_object {
                            id
                        } else {
                            *object_id
                        },
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            "Page" | "Outlines" | "Outline" => {}
            _ => {
                merged.objects.insert(*object_id, object.clone());
            }
        }
    }

    let (pages_id, pages_obj) =
        pages_object.ok_or_else(|| "未能找到 PDF 页面树 Root".to_string())?;
    let (catalog_id, catalog_obj) =
        catalog_object.ok_or_else(|| "未能找到 PDF Catalog".to_string())?;

    for page_id in &ordered_page_ids {
        if let Some(Object::Dictionary(dict)) = documents_pages.get(page_id) {
            let mut page_dict = dict.clone();
            page_dict.set("Parent", pages_id);
            merged.objects.insert(*page_id, Object::Dictionary(page_dict));
        }
    }

    if let Object::Dictionary(mut dict) = pages_obj {
        dict.set("Count", ordered_page_ids.len() as i64);
        dict.set(
            "Kids",
            ordered_page_ids
                .iter()
                .map(|id| Object::Reference(*id))
                .collect::<Vec<_>>(),
        );
        merged.objects.insert(pages_id, Object::Dictionary(dict));
    }

    if let Object::Dictionary(mut dict) = catalog_obj {
        dict.set("Pages", pages_id);
        dict.remove(b"Outlines");
        dict.remove(b"PageLabels");
        dict.remove(b"AcroForm");
        merged.objects.insert(catalog_id, Object::Dictionary(dict));
    }

    merged.trailer.set("Root", catalog_id);
    merged.max_id = merged.objects.keys().map(|(id, _)| *id).max().unwrap_or(0);
    merged.renumber_objects();
    merged.adjust_zero_pages();
    if let Some(n) = merged.objects.keys().map(|(id, _)| *id).max() {
        merged.max_id = n;
    }
    let _: Vec<Bookmark> = Vec::new();
    merged.compress();

    merged
        .save(output_path.trim())
        .map_err(|e| format!("保存合并后的 PDF 失败: {}", e))?;

    let output_size_bytes = std::fs::metadata(output_path.trim())
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(PdfMergeResult {
        output_path,
        page_count: ordered_page_ids.len(),
        output_size_bytes,
    })
}

fn parse_page_ranges(spec: &str, total_pages: usize) -> Result<Vec<Vec<u32>>, String> {
    let mut groups = Vec::new();
    for part in spec.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some((start_s, end_s)) = part.split_once('-') {
            let start: u32 = start_s
                .trim()
                .parse()
                .map_err(|_| format!("无效页码范围: {}", part))?;
            let end: u32 = end_s
                .trim()
                .parse()
                .map_err(|_| format!("无效页码范围: {}", part))?;
            if start == 0 || end < start || end as usize > total_pages {
                return Err(format!(
                    "页码范围 {} 超出文档总页数 (1-{})",
                    part, total_pages
                ));
            }
            groups.push((start..=end).collect());
        } else {
            let page: u32 = part
                .parse()
                .map_err(|_| format!("无效页码: {}", part))?;
            if page == 0 || page as usize > total_pages {
                return Err(format!("页码 {} 超出文档总页数 (1-{})", page, total_pages));
            }
            groups.push(vec![page]);
        }
    }
    if groups.is_empty() {
        return Err("请输入有效的页码范围，例如 1-3, 5, 8-10".to_string());
    }
    Ok(groups)
}

#[tauri::command]
pub async fn split_pdf(
    input_path: String,
    pages_per_file: Option<usize>,
    output_dir: Option<String>,
    mode: Option<String>,
    page_ranges: Option<String>,
) -> Result<PdfSplitResult, String> {
    let doc = Document::load(input_path.trim())
        .map_err(|e| format!("无法加载 PDF 文件: {}", e))?;

    let total_pages = doc.get_pages().len();
    if total_pages == 0 {
        return Err("PDF 文件没有页面".to_string());
    }

    let input_path_buf = PathBuf::from(input_path.trim());
    let stem = input_path_buf
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("split");
    let target_dir = output_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            input_path_buf
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_path_buf()
        });

    let groups: Vec<(String, Vec<u32>)> = if mode.as_deref() == Some("ranges") {
        let spec = page_ranges.as_deref().unwrap_or("").trim();
        parse_page_ranges(spec, total_pages)?
            .into_iter()
            .enumerate()
            .map(|(idx, pages)| {
                let first = pages[0];
                let last = *pages.last().unwrap_or(&first);
                let label = if first == last {
                    format!("{}_page_{}.pdf", stem, first)
                } else {
                    format!("{}_part{}_pages_{}-{}.pdf", stem, idx + 1, first, last)
                };
                (label, pages)
            })
            .collect()
    } else {
        let step = pages_per_file.unwrap_or(10).max(1);
        (0..total_pages)
            .step_by(step)
            .map(|start| {
                let end = (start + step).min(total_pages);
                let pages: Vec<u32> = ((start as u32 + 1)..=(end as u32)).collect();
                let label = format!("{}_pages_{}_to_{}.pdf", stem, start + 1, end);
                (label, pages)
            })
            .collect()
    };

    let mut output_files = Vec::with_capacity(groups.len());
    for (filename, keep_pages) in groups {
        let keep_set: BTreeSet<u32> = keep_pages.into_iter().collect();
        let delete_list: Vec<u32> = (1..=(total_pages as u32))
            .filter(|p| !keep_set.contains(p))
            .collect();

        let mut chunk = doc.clone();
        if !delete_list.is_empty() {
            chunk.delete_pages(&delete_list);
            chunk.prune_objects();
            chunk.renumber_objects();
        }
        chunk.compress();

        let out_path = target_dir.join(filename);
        chunk
            .save(&out_path)
            .map_err(|e| format!("保存拆分 PDF 失败: {}", e))?;
        output_files.push(out_path.to_string_lossy().to_string());
    }

    Ok(PdfSplitResult {
        output_files,
        total_pages,
    })
}

#[tauri::command]
pub async fn compress_pdf(
    input_path: String,
    output_path: String,
) -> Result<PdfCompressResult, String> {
    let trimmed_in = input_path.trim();
    let trimmed_out = output_path.trim();
    let original_size = std::fs::metadata(trimmed_in)
        .map_err(|e| format!("无法读取原文件大小: {}", e))?
        .len();

    let mut doc = Document::load(trimmed_in).map_err(|e| format!("无法加载 PDF 文件: {}", e))?;
    doc.prune_objects();
    doc.renumber_objects();
    doc.compress();
    doc.save(trimmed_out)
        .map_err(|e| format!("保存压缩 PDF 失败: {}", e))?;

    let compressed_size = std::fs::metadata(trimmed_out)
        .map_err(|e| format!("无法读取输出文件大小: {}", e))?
        .len();

    let saved_percentage = if original_size > 0 {
        ((original_size as f64 - compressed_size as f64) / original_size as f64) * 100.0
    } else {
        0.0
    };

    Ok(PdfCompressResult {
        output_path: trimmed_out.to_string(),
        original_size,
        compressed_size,
        saved_percentage,
    })
}

#[tauri::command]
pub async fn add_pdf_watermark(
    input_path: String,
    output_path: String,
    text: String,
    position: String,
    font_size: Option<f32>,
    opacity: Option<f32>,
) -> Result<PdfWatermarkResult, String> {
    let wm_text = text.trim().to_string();
    if wm_text.is_empty() {
        return Err("请输入水印文本".to_string());
    }
    if !wm_text.is_ascii() {
        return Err("内置标准 PDF 字体暂仅支持英文、数字和 ASCII 符号水印".to_string());
    }

    let size = font_size.unwrap_or(36.0).clamp(10.0, 120.0);
    let alpha = opacity.unwrap_or(0.28).clamp(0.05, 1.0);

    let mut doc = Document::load(input_path.trim())
        .map_err(|e| format!("无法加载 PDF 文件: {}", e))?;

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let gs_id = doc.add_object(dictionary! {
        "Type" => "ExtGState",
        "ca" => alpha,
        "CA" => alpha,
    });

    let page_ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    let page_count = page_ids.len();
    if page_count == 0 {
        return Err("PDF 文件没有页面".to_string());
    }

    for page_id in page_ids {
        let (page_w, page_h) = read_page_dimensions(&doc, page_id);
        let est_text_w = wm_text.len() as f32 * size * 0.52;
        let margin = 36.0f32;

        let (tx, ty, angle_rad) = match position.as_str() {
            "top-left" => (margin, (page_h - margin - size).max(margin), 0.0f32),
            "top-right" => (
                (page_w - margin - est_text_w).max(margin),
                (page_h - margin - size).max(margin),
                0.0f32,
            ),
            "bottom-left" => (margin, margin, 0.0f32),
            "bottom-right" => (
                (page_w - margin - est_text_w).max(margin),
                margin,
                0.0f32,
            ),
            _ => (
                ((page_w - est_text_w * 0.86) / 2.0).max(margin),
                (page_h / 2.0 - size * 0.4).max(margin),
                std::f32::consts::FRAC_PI_6, // 30°
            ),
        };

        let cos_a = angle_rad.cos();
        let sin_a = angle_rad.sin();

        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new("gs", vec![Object::Name(b"GS_TBOX_WM".to_vec())]),
                Operation::new("rg", vec![0.45.into(), 0.48.into(), 0.55.into()]),
                Operation::new("BT", vec![]),
                Operation::new(
                    "Tf",
                    vec![Object::Name(b"F_TBOX_WM".to_vec()), size.into()],
                ),
                Operation::new(
                    "Tm",
                    vec![
                        cos_a.into(),
                        sin_a.into(),
                        (-sin_a).into(),
                        cos_a.into(),
                        tx.into(),
                        ty.into(),
                    ],
                ),
                Operation::new("Tj", vec![Object::string_literal(wm_text.as_str())]),
                Operation::new("ET", vec![]),
                Operation::new("Q", vec![]),
            ],
        };
        let encoded = content
            .encode()
            .map_err(|e| format!("编码水印内容流失败: {}", e))?;
        let wm_stream_id = doc.add_object(Stream::new(dictionary! {}, encoded));

        attach_resources_and_stream(&mut doc, page_id, font_id, gs_id, wm_stream_id)?;
    }

    doc.compress();
    doc.save(output_path.trim())
        .map_err(|e| format!("保存带水印 PDF 失败: {}", e))?;

    let output_size_bytes = std::fs::metadata(output_path.trim())
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(PdfWatermarkResult {
        output_path,
        page_count,
        output_size_bytes,
    })
}

fn read_page_dimensions(doc: &Document, page_id: ObjectId) -> (f32, f32) {
    let fallback = (595.0, 842.0);
    let Ok(page_dict) = doc.get_dictionary(page_id) else {
        return fallback;
    };
    let Ok(Object::Array(arr)) = page_dict.get(b"MediaBox") else {
        return fallback;
    };
    if arr.len() < 4 {
        return fallback;
    }
    let to_f32 = |o: &Object| -> Option<f32> {
        match o {
            Object::Integer(i) => Some(*i as f32),
            Object::Real(r) => Some(*r),
            _ => None,
        }
    };
    match (to_f32(&arr[2]), to_f32(&arr[3])) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => (w, h),
        _ => fallback,
    }
}

fn attach_resources_and_stream(
    doc: &mut Document,
    page_id: ObjectId,
    font_id: ObjectId,
    gs_id: ObjectId,
    wm_stream_id: ObjectId,
) -> Result<(), String> {
    let page_dict = doc
        .get_dictionary(page_id)
        .map_err(|e| format!("读取页面字典失败: {}", e))?
        .clone();

    let mut resources_dict = match page_dict.get(b"Resources") {
        Ok(Object::Reference(res_id)) => doc
            .get_dictionary(*res_id)
            .cloned()
            .unwrap_or_else(|_| lopdf::Dictionary::new()),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => lopdf::Dictionary::new(),
    };

    let mut font_dict = match resources_dict.get(b"Font") {
        Ok(Object::Reference(fid)) => doc
            .get_dictionary(*fid)
            .cloned()
            .unwrap_or_else(|_| lopdf::Dictionary::new()),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => lopdf::Dictionary::new(),
    };
    font_dict.set("F_TBOX_WM", font_id);
    resources_dict.set("Font", font_dict);

    let mut gs_dict = match resources_dict.get(b"ExtGState") {
        Ok(Object::Reference(gid)) => doc
            .get_dictionary(*gid)
            .cloned()
            .unwrap_or_else(|_| lopdf::Dictionary::new()),
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => lopdf::Dictionary::new(),
    };
    gs_dict.set("GS_TBOX_WM", gs_id);
    resources_dict.set("ExtGState", gs_dict);

    let existing_contents: Vec<Object> = match page_dict.get(b"Contents") {
        Ok(Object::Array(arr)) => arr.clone(),
        Ok(Object::Reference(cid)) => vec![Object::Reference(*cid)],
        _ => Vec::new(),
    };
    let mut next_contents = existing_contents;
    next_contents.push(Object::Reference(wm_stream_id));

    let target_page_dict = doc
        .get_object_mut(page_id)
        .and_then(Object::as_dict_mut)
        .map_err(|e| format!("更新页面字典失败: {}", e))?;
    target_page_dict.set("Resources", resources_dict);
    target_page_dict.set("Contents", Object::Array(next_contents));
    Ok(())
}

#[tauri::command]
pub async fn pick_pdf_files(window: WebviewWindow, multiple: bool) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let builder = window
            .dialog()
            .file()
            .set_title(if multiple { "选择 PDF 文件（可多选）" } else { "选择 PDF 文件" })
            .add_filter("PDF 文档", &["pdf"]);

        if multiple {
            let Some(files) = builder.blocking_pick_files() else {
                return Ok(Vec::new());
            };
            files
                .into_iter()
                .map(|f| {
                    f.into_path()
                        .map(|p| p.to_string_lossy().into_owned())
                        .map_err(|e| e.to_string())
                })
                .collect()
        } else {
            let Some(file) = builder.blocking_pick_file() else {
                return Ok(Vec::new());
            };
            let p = file.into_path().map_err(|e| e.to_string())?;
            Ok(vec![p.to_string_lossy().into_owned()])
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pick_pdf_save_path(
    window: WebviewWindow,
    default_name: String,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择保存位置")
            .set_file_name(&default_name)
            .add_filter("PDF 文档", &["pdf"])
            .blocking_save_file();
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
pub async fn pick_pdf_output_dir(window: WebviewWindow) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择输出目录")
            .blocking_pick_folder();
        let Some(folder) = picked else {
            return Ok(None);
        };
        let p = folder.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_sample_pdf(path: &Path, pages: usize) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id },
        });
        let mut kids = Vec::new();
        for idx in 0..pages {
            let content = Content {
                operations: vec![
                    Operation::new("BT", vec![]),
                    Operation::new("Tf", vec!["F1".into(), 18.into()]),
                    Operation::new("Td", vec![72.into(), 700.into()]),
                    Operation::new(
                        "Tj",
                        vec![Object::string_literal(format!("Page {}", idx + 1))],
                    ),
                    Operation::new("ET", vec![]),
                ],
            };
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
                "Contents" => content_id,
                "Resources" => resources_id,
            });
            kids.push(page_id.into());
        }
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => pages as i64,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.save(path).unwrap();
    }

    #[test]
    fn test_merge_split_compress_and_watermark() {
        tauri::async_runtime::block_on(async {
        let dir = std::env::temp_dir().join(format!("tbox_pdf_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("a.pdf");
        let p2 = dir.join("b.pdf");
        create_sample_pdf(&p1, 2);
        create_sample_pdf(&p2, 3);

        let merged_path = dir.join("merged.pdf");
        let merged = merge_pdfs(
            vec![p1.to_string_lossy().into(), p2.to_string_lossy().into()],
            merged_path.to_string_lossy().into(),
        )
        .await
        .unwrap();
        assert_eq!(merged.page_count, 5);
        assert!(merged.output_size_bytes > 0);

        let split_dir = dir.join("split");
        std::fs::create_dir_all(&split_dir).unwrap();
        let split = split_pdf(
            merged_path.to_string_lossy().into(),
            None,
            Some(split_dir.to_string_lossy().into()),
            Some("ranges".into()),
            Some("1-2, 4".into()),
        )
        .await
        .unwrap();
        assert_eq!(split.total_pages, 5);
        assert_eq!(split.output_files.len(), 2);
        assert_eq!(
            Document::load(&split.output_files[0]).unwrap().get_pages().len(),
            2
        );
        assert_eq!(
            Document::load(&split.output_files[1]).unwrap().get_pages().len(),
            1
        );

        let comp_path = dir.join("compressed.pdf");
        let comp = compress_pdf(
            merged_path.to_string_lossy().into(),
            comp_path.to_string_lossy().into(),
        )
        .await
        .unwrap();
        assert!(comp.compressed_size > 0);

        let wm_path = dir.join("watermarked.pdf");
        let wm = add_pdf_watermark(
            merged_path.to_string_lossy().into(),
            wm_path.to_string_lossy().into(),
            "CONFIDENTIAL".into(),
            "center".into(),
            Some(32.0),
            Some(0.3),
        )
        .await
        .unwrap();
        assert_eq!(wm.page_count, 5);
        assert_eq!(Document::load(&wm_path).unwrap().get_pages().len(), 5);

        let _ = std::fs::remove_dir_all(&dir);
        });
    }
}
