use serde::{Deserialize, Serialize};
use tauri::State;

use crate::config;
use crate::db::{self, queries, Db};

use super::openai::ChatCompletionClient;
use super::prompts;

/// AI analysis result parsed from LLM JSON response.
#[derive(Debug, Deserialize)]
struct AiAnalysis {
    summary: String,
    category: String,
    translation: String,
}

/// Analysis statistics returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisReport {
    pub total: u32,
    pub succeeded: u32,
    pub failed: u32,
    pub errors: Vec<String>,
}

/// Analyze all contents with `ai_status = 'pending_analysis'`.
/// Processes contents sequentially to respect API rate limits.
#[tauri::command]
pub async fn trigger_analysis(state: State<'_, Db>) -> Result<AnalysisReport, String> {
    let llm_cfg = config::get_llm_config(&state)?.ok_or("LLM 未配置，请先在设置中配置 API")?;
    let client = ChatCompletionClient::new(&llm_cfg).await?;

    // Fetch pending contents — drop guard before async work
    let pending: Vec<db::models::Content> = {
        let conn = state.conn.lock().map_err(|e| e.to_string())?;
        queries::get_pending_analysis(&conn, 50).map_err(|e| e.to_string())?
    };

    let total = pending.len() as u32;
    let mut succeeded = 0u32;
    let mut failed = 0u32;
    let mut errors: Vec<String> = Vec::new();

    for content in &pending {
        // Mark as analyzing (short sync block — guard dropped before await)
        {
            let conn = state.conn.lock().map_err(|e| e.to_string())?;
            queries::update_content_ai(&conn, content.id, &None, &None, &None, "analyzing")
                .map_err(|e| e.to_string())?;
        }

        // Async analysis — no MutexGuard held
        match analyze_single(&client, content).await {
            Ok(analysis) => {
                let conn = state.conn.lock().map_err(|e| e.to_string())?;
                if let Err(e) = queries::update_content_ai(
                    &conn,
                    content.id,
                    &Some(analysis.summary),
                    &Some(analysis.category),
                    &Some(analysis.translation),
                    "ready",
                ) {
                    errors.push(format!("数据库更新失败 [{}]: {}", content.id, e));
                    failed += 1;
                } else {
                    succeeded += 1;
                }
            }
            Err(e) => {
                let conn = state.conn.lock().map_err(|e| e.to_string())?;
                let _ = queries::update_content_ai(&conn, content.id, &None, &None, &None, "failed");
                errors.push(format!("分析失败 [{}] {}: {}", content.id, content.title, e));
                failed += 1;
            }
        }
    }

    Ok(AnalysisReport {
        total,
        succeeded,
        failed,
        errors,
    })
}

/// Retry failed analyses by specific content IDs.
#[tauri::command]
pub async fn retry_analysis(
    state: State<'_, Db>,
    content_ids: Vec<i64>,
) -> Result<AnalysisReport, String> {
    let llm_cfg = config::get_llm_config(&state)?.ok_or("LLM 未配置，请先在设置中配置 API")?;
    let client = ChatCompletionClient::new(&llm_cfg).await?;

    // Fetch contents by ID — drop guard before async
    let to_retry: Vec<db::models::Content> = {
        let conn = state.conn.lock().map_err(|e| e.to_string())?;
        content_ids
            .iter()
            .filter_map(|&id| queries::get_content_by_id(&conn, id).ok())
            .collect()
    };

    let total = to_retry.len() as u32;
    let mut succeeded = 0u32;
    let mut failed = 0u32;
    let mut errors: Vec<String> = Vec::new();

    for content in &to_retry {
        // Mark as analyzing
        {
            let conn = state.conn.lock().map_err(|e| e.to_string())?;
            let _ = queries::update_content_ai(&conn, content.id, &None, &None, &None, "analyzing");
        }

        match analyze_single(&client, content).await {
            Ok(analysis) => {
                let conn = state.conn.lock().map_err(|e| e.to_string())?;
                if let Err(e) = queries::update_content_ai(
                    &conn,
                    content.id,
                    &Some(analysis.summary),
                    &Some(analysis.category),
                    &Some(analysis.translation),
                    "ready",
                ) {
                    errors.push(format!("数据库更新失败 [{}]: {}", content.id, e));
                    failed += 1;
                } else {
                    succeeded += 1;
                }
            }
            Err(e) => {
                let conn = state.conn.lock().map_err(|e| e.to_string())?;
                let _ = queries::update_content_ai(&conn, content.id, &None, &None, &None, "failed");
                errors.push(format!("重试失败 [{}] {}: {}", content.id, content.title, e));
                failed += 1;
            }
        }
    }

    Ok(AnalysisReport {
        total,
        succeeded,
        failed,
        errors,
    })
}

/// Analyze a single content item using LLM. No MutexGuard held.
async fn analyze_single(
    client: &ChatCompletionClient,
    content: &db::models::Content,
) -> Result<AiAnalysis, String> {
    let messages = [
        ("system", prompts::ANALYSIS_SYSTEM),
        ("user", &prompts::analysis_user(&content.original_text)),
    ];

    let raw = client.chat(&messages).await?;

    // Extract JSON from response (LLM may wrap in ```json ... ```)
    let json_str = if let Some(start) = raw.find("```json") {
        let after = &raw[start + 7..];
        if let Some(end) = after.find("```") {
            &after[..end]
        } else {
            after
        }
    } else if let Some(start) = raw.find('{') {
        &raw[start..]
    } else {
        return Err("LLM 响应格式异常: 未找到 JSON".into());
    };

    let analysis: AiAnalysis = serde_json::from_str(json_str.trim()).map_err(|e| {
        format!(
            "JSON 解析失败: {} | 原始响应: {}",
            e,
            raw.chars().take(200).collect::<String>()
        )
    })?;

    Ok(analysis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ai_analysis_json() {
        let sample = r#"{
            "summary": "这是一篇关于 Rust 异步编程的文章，介绍了 tokio 运行时和 async/await 语法。",
            "category": "后端",
            "translation": "Rust 的异步编程模型基于 Future trait..."
        }"#;
        let analysis: AiAnalysis = serde_json::from_str(sample).unwrap();
        assert_eq!(analysis.category, "后端");
        assert!(analysis.summary.contains("Rust"));
        assert!(analysis.translation.contains("Future"));
    }

    #[test]
    fn test_extract_json_from_code_block() {
        let raw = "Here is the result:\n```json\n{\"summary\": \"test\", \"category\": \"AI\", \"translation\": \"测试\"}\n```\nDone.";
        let start = raw.find("```json").unwrap();
        let after = &raw[start + 7..];
        let end = after.find("```").unwrap();
        let json_str = after[..end].trim();
        let analysis: AiAnalysis = serde_json::from_str(json_str).unwrap();
        assert_eq!(analysis.category, "AI");
    }
}
