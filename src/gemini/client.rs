use anyhow::{Context, Result};
use reqwest::Client;

use super::{GenerateContentRequest, GenerateContentResponse, Message};

pub const URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct GeminiClient {
    client: Client,
    api_key: String,
    model: String,
}

impl GeminiClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: "gemini-2.5-flash".to_string(),
        }
    }

    pub async fn generate(&self, messages: &[Message]) -> Result<String> {
        let url = format!("{URL}/{model}:generateContent", model = self.model);

        let request = GenerateContentRequest {
            contents: messages.to_vec(),
        };

        let response = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Gemini")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Gemini API error ({status}): {error_text}");
        }

        let response_data: GenerateContentResponse = response
            .json()
            .await
            .context("Failed to parse Gemini response")?;

        let text = response_data
            .candidates
            .first()
            .context("No candidates in response")?
            .content
            .text();

        Ok(text)
    }
}

