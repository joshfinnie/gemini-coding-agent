mod chat;
mod gemini;

use anyhow::Result;
use chat::Chat;
use gemini::GeminiClient;
use rustyline::DefaultEditor;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("GEMINI_API_KEY")?;

    println!("✓ Environment loaded");
    println!("✓ API key found: {}...", &api_key[..20]);

    let client = GeminiClient::new(api_key);
    let mut chat = Chat::new(client);
    let rl = DefaultEditor::new()?;

    println!("Chat started! Type `exit` or `quit` to end the conversation.\n");

    chat.start(rl).await?;

    Ok(())
}
