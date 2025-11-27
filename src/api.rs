use reqwest;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct Payload {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Deserialize)]
struct Choice {
    message: MessageResponse,
}

#[derive(Deserialize)]
struct MessageResponse {
    content: String,
}

#[derive(Deserialize)]
struct ApiResponse {
    choices: Vec<Choice>,
}

pub struct Agent {
    pub base_url: String,
    pub api_key: String,
    pub model_id: String,
    pub prompt: String,
    client: reqwest::Client,
}

impl Agent {
    pub fn new(base_url: String, api_key: String, model_id: String, prompt: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            base_url,
            api_key,
            model_id,
            prompt,
            client,
        }
    }

    pub async fn ask(&self, content: &str) -> (u16, String) {
        let messages = vec![
            Message {
                role: "system".to_string(),
                content: self.prompt.clone(),
            },
            Message {
                role: "user".to_string(),
                content: content.to_string(),
            },
        ];

        let payload = Payload {
            model: self.model_id.clone(),
            messages,
            temperature: 0.7,
            max_tokens: 1000,
        };

        let request = self
            .client
            .post(&self.base_url)
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&payload);

        match request.send().await {
            Ok(response) => {
                let status = response.status().as_u16();
                if !response.status().is_success() {
                    return (status, format!("HTTP error: status {}", status));
                }

                match response.json::<ApiResponse>().await {
                    Ok(api_resp) => {
                        if let Some(choice) = api_resp.choices.first() {
                            (200, choice.message.content.clone())
                        } else {
                            (500, "API返回格式不符合预期：choices 为空".to_string())
                        }
                    }
                    Err(e) => (500, format!("解析错误: 无法解析API返回的JSON: {}", e)),
                }
            }
            Err(e) => {
                // 映射常见错误到类 HTTP 状态码
                if e.is_timeout() {
                    (408, "超时错误: API请求超时".to_string())
                } else if e.is_connect() {
                    (503, "连接错误: 无法连接到API服务器".to_string())
                } else if e.is_request() {
                    // 例如 URL 格式错误等
                    (400, format!("请求错误: {}", e))
                } else {
                    (500, format!("未知错误: {}", e))
                }
            }
        }
    }
}