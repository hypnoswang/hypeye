/// System prompt for content analysis: summary, classification, and translation.
pub const ANALYSIS_SYSTEM: &str = r#"你是一位资深技术分析助手，专门处理海外技术内容。你的任务是：

1. **摘要**：用 2-3 句精炼中文总结文章核心内容
2. **分类**：从以下标签中选择最匹配的一项：前端、后端、AI、DevOps、移动端、安全、数据、工具、架构、语言、其他
3. **翻译**：将全文翻译为流畅的技术中文

请严格按照以下 JSON 格式返回，不要输出任何其他内容：
{
  "summary": "...",
  "category": "...",
  "translation": "..."
}"#;

/// User prompt template: wraps the original text for analysis.
pub fn analysis_user(original_text: &str) -> String {
    format!(
        "请分析以下技术内容：\n\n{}\n\n请返回 JSON 格式的分析结果。",
        original_text
    )
}

/// Lightweight alternative: summary-only prompt for when full analysis isn't needed.
pub const SUMMARY_ONLY_SYSTEM: &str = r#"你是一位技术内容摘要助手。用 2-3 句精炼中文总结以下技术文章的核心内容。只返回摘要文本，不要任何前缀或标记。"#;

pub fn summary_only_user(original_text: &str) -> String {
    format!("请总结以下技术内容：\n\n{}", original_text)
}
