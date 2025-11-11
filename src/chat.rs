use anyhow::Result;
use rustyline::DefaultEditor;

use crate::gemini::{GeminiClient, Message};

pub struct Chat {
    client: GeminiClient,
    conversation: Vec<Message>,
}

impl Chat {
    pub fn new(client: GeminiClient) -> Self {
        Self {
            client,
            conversation: Vec::new(),
        }
    }

    pub async fn send(&mut self, user_message: &str) -> Result<String> {
        self.conversation.push(Message::user(user_message));

        let response = self.client.generate(&self.conversation).await?;

        self.conversation.push(Message::model(&response));

        Ok(response)
    }

    pub fn _conversation(&self) -> &[Message] {
        &self.conversation
    }

    pub async fn start(&mut self, mut editor: DefaultEditor) -> Result<()> {
        loop {
            let readline = editor.readline("You: ");
            match readline {
                Ok(line) => {
                    let input = line.trim();

                    if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
                        println!("\n👋 Goodbye!");
                        break;
                    }

                    if input.is_empty() {
                        continue;
                    }

                    editor.add_history_entry(input)?;

                    match self.send(input).await {
                        Ok(response) => println!("Assistant: {response}\n"),
                        Err(e) => eprintln!("❌ Failed to get response: {e:#}"),
                    }
                }
                Err(_) => {
                    println!("\n👋 Goodbye!");
                    break;
                }
            }
        }

        Ok(())
    }
}
