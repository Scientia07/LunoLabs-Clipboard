use anyhow::Result;
use async_openai::{
    Client as OpenAIClient,
    config::OpenAIConfig,
    types::{
        CreateChatCompletionRequestArgs, ChatCompletionRequestSystemMessageArgs,
        ChatCompletionRequestUserMessageArgs,
    },
};

use crate::models::{CreateCheatsheet, CreateCommand};

#[derive(Clone)]
pub struct LLMService {
    client: Option<OpenAIClient<OpenAIConfig>>,
}

impl LLMService {
    pub fn new(api_key: Option<String>) -> Self {
        let client = api_key.map(|key| {
            let config = OpenAIConfig::new().with_api_key(key);
            OpenAIClient::with_config(config)
        });

        Self { client }
    }

    pub async fn generate_cheatsheet(
        &self,
        application: &str,
        custom_instructions: Option<&str>,
    ) -> Result<CreateCheatsheet> {
        let client = self.client.as_ref()
            .ok_or_else(|| anyhow::anyhow!("LLM service not configured"))?;

        let system_prompt = format!(
            "You are a helpful assistant that creates command cheatsheets. \
            Generate a comprehensive cheatsheet for {} with useful commands. \
            Return the response as valid JSON matching this structure: \
            {{\"name\": \"...\", \"description\": \"...\", \"category\": \"...\", \
            \"commands\": [{{\"name\": \"...\", \"description\": \"...\", \"command\": \"...\"}}]}}",
            application
        );

        let user_prompt = custom_instructions.unwrap_or(&format!(
            "Create a cheatsheet for {} with the most commonly used commands",
            application
        ));

        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-3.5-turbo")
            .messages([
                ChatCompletionRequestSystemMessageArgs::default()
                    .content(system_prompt)
                    .build()?
                    .into(),
                ChatCompletionRequestUserMessageArgs::default()
                    .content(user_prompt)
                    .build()?
                    .into(),
            ])
            .temperature(0.7)
            .build()?;

        let response = client.chat().create(request).await?;

        let content = response.choices[0].message.content.as_ref()
            .ok_or_else(|| anyhow::anyhow!("No content in LLM response"))?;

        let cheatsheet: CreateCheatsheet = serde_json::from_str(content)?;

        Ok(cheatsheet)
    }

    pub async fn suggest_commands(
        &self,
        context: &str,
        existing_commands: Vec<String>,
    ) -> Result<Vec<CreateCommand>> {
        let client = self.client.as_ref()
            .ok_or_else(|| anyhow::anyhow!("LLM service not configured"))?;

        let existing_list = existing_commands.join(", ");

        let prompt = format!(
            "Suggest 5 additional commands for the context: {}. \
            Avoid these existing commands: {}. \
            Return as JSON array of objects with name, description, and command fields.",
            context, existing_list
        );

        let request = CreateChatCompletionRequestArgs::default()
            .model("gpt-3.5-turbo")
            .messages([
                ChatCompletionRequestUserMessageArgs::default()
                    .content(prompt)
                    .build()?
                    .into(),
            ])
            .temperature(0.8)
            .build()?;

        let response = client.chat().create(request).await?;

        let content = response.choices[0].message.content.as_ref()
            .ok_or_else(|| anyhow::anyhow!("No content in LLM response"))?;

        let commands: Vec<CreateCommand> = serde_json::from_str(content)?;

        Ok(commands)
    }
}