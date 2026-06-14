use crate::config::LlmConfig;
use serde::{Deserialize, Serialize};

/// OpenAI-compatible Chat Completions API client.
pub struct ChatCompletionClient {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    http_client: reqwest::Client,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage<'a>],
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ChatResponseMessage,
}

#[derive(Deserialize)]
struct ChatResponseMessage {
    content: String,
}

impl ChatCompletionClient {
    pub async fn new(config: &LlmConfig) -> Result<Self, String> {
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

        Ok(Self {
            base_url: format!("{}/chat/completions", config.base_url.trim_end_matches('/')),
            api_key: config.api_key.clone(),
            model: config.model.clone(),
            http_client,
        })
    }

    /// Send a chat completion request and return the assistant's response text.
    pub async fn chat(&self, messages: &[(&str, &str)]) -> Result<String, String> {
        let msgs: Vec<ChatMessage> = messages
            .iter()
            .map(|(role, content)| ChatMessage { role, content })
            .collect();

        let request = ChatRequest {
            model: &self.model,
            messages: &msgs,
            max_tokens: Some(2048),
        };

        let resp = self
            .http_client
            .post(&self.base_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("API 请求失败: {}", e))?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(format!(
                "HTTP {}: {}",
                status.as_u16(),
                body.chars().take(300).collect::<String>()
            ));
        }

        let data: ChatResponse = resp
            .json()
            .await
            .map_err(|e| format!("解析响应失败: {}", e))?;

        data.choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .ok_or_else(|| "LLM 返回空响应".into())
    }
}
