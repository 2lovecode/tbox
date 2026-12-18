use serde_xml_rs;
use serde_json::{Value, to_string_pretty};

/// XML格式化（2空格缩进）
#[tauri::command]
pub fn format_xml(input: String) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("请输入 XML 内容".to_string());
    }
    let _: Value = serde_xml_rs::from_str(trimmed)
        .map_err(|e| format!("XML解析失败: {}", e))?;

    Ok(pretty_print_xml(trimmed))
}

fn pretty_print_xml(xml: &str) -> String {
    let mut tokens: Vec<String> = Vec::new();
    let mut i = 0;
    let bytes = xml.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(rel_end) = xml[i..].find('>') {
                tokens.push(xml[i..=i + rel_end].to_string());
                i += rel_end + 1;
            } else {
                tokens.push(xml[i..].to_string());
                break;
            }
        } else {
            let next_lt = xml[i..].find('<').map(|p| i + p).unwrap_or(xml.len());
            let text = xml[i..next_lt].trim();
            if !text.is_empty() {
                tokens.push(text.to_string());
            }
            i = next_lt;
        }
    }

    let mut out = String::new();
    let mut indent: usize = 0;
    let mut idx = 0;
    while idx < tokens.len() {
        let tok = &tokens[idx];
        if tok.starts_with("<?") || tok.starts_with("<!") {
            out.push_str(&"  ".repeat(indent));
            out.push_str(tok);
            out.push('\n');
        } else if tok.starts_with("</") {
            indent = indent.saturating_sub(1);
            out.push_str(&"  ".repeat(indent));
            out.push_str(tok);
            out.push('\n');
        } else if tok.starts_with('<') && tok.ends_with("/>") {
            out.push_str(&"  ".repeat(indent));
            out.push_str(tok);
            out.push('\n');
        } else if tok.starts_with('<') {
            if idx + 2 < tokens.len()
                && !tokens[idx + 1].starts_with('<')
                && tokens[idx + 2].starts_with("</")
            {
                out.push_str(&"  ".repeat(indent));
                out.push_str(tok);
                out.push_str(&tokens[idx + 1]);
                out.push_str(&tokens[idx + 2]);
                out.push('\n');
                idx += 2;
            } else {
                out.push_str(&"  ".repeat(indent));
                out.push_str(tok);
                out.push('\n');
                indent += 1;
            }
        } else {
            out.push_str(&"  ".repeat(indent));
            out.push_str(tok);
            out.push('\n');
        }
        idx += 1;
    }
    out.trim_end().to_string()
}

/// XML压缩
#[tauri::command]
pub fn minify_xml(input: String) -> Result<String, String> {
    let value: Value = serde_xml_rs::from_str(&input)
        .map_err(|e| format!("XML解析失败: {}", e))?;

    // 生成XML后移除所有换行和多余空格
    let xml = serde_xml_rs::to_string(&value)
        .map_err(|e| format!("XML序列化失败: {}", e))?;

    Ok(xml.split_whitespace().collect())
}

/// XML转JSON
#[tauri::command]
pub fn xml_to_json(input: String) -> Result<String, String> {
    let value: Value = serde_xml_rs::from_str(&input)
        .map_err(|e| format!("XML解析失败: {}", e))?;

    to_string_pretty(&value).map_err(|e| format!("JSON序列化失败: {}", e))
}

/// JSON转XML
#[tauri::command]
pub fn json_to_xml(input: String) -> Result<String, String> {
    let value: Value = serde_json::from_str(&input)
        .map_err(|e| format!("JSON解析失败: {}", e))?;

    serde_xml_rs::to_string(&value).map_err(|e| format!("XML生成失败: {}", e))
}

/// XML转YAML
#[tauri::command]
pub fn xml_to_yaml(input: String) -> Result<String, String> {
    let value: Value = serde_xml_rs::from_str(&input)
        .map_err(|e| format!("XML解析失败: {}", e))?;

    serde_yaml::to_string(&value).map_err(|e| format!("YAML序列化失败: {}", e))
}

/// YAML转XML
#[tauri::command]
pub fn yaml_to_xml(input: String) -> Result<String, String> {
    let value: Value = serde_yaml::from_str(&input)
        .map_err(|e| format!("YAML解析失败: {}", e))?;

    serde_xml_rs::to_string(&value).map_err(|e| format!("XML生成失败: {}", e))
}

/// XPath查询（简化实现）
#[tauri::command]
pub fn xpath_query(xml: String, _xpath: String) -> Result<String, String> {
    // 解析XML以验证格式
    let value: Value = serde_xml_rs::from_str(&xml)
        .map_err(|e| format!("XML解析失败: {}", e))?;

    // 简化实现：返回整个XML的JSON表示
    // 完整的XPath查询需要额外的XPath库
    to_string_pretty(&value).map_err(|e| format!("JSON序列化失败: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_xml_indents_nested_tags() {
        let out = format_xml("<root><user id=\"1\"><name>Tom</name></user></root>".to_string()).unwrap();
        assert_eq!(
            out,
            "<root>\n  <user id=\"1\">\n    <name>Tom</name>\n  </user>\n</root>"
        );
    }
}
