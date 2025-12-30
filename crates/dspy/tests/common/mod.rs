use dspy::models::{
    AWSBedrockModel, AnthropicModel, AzureOpenAIModel, GoogleModel, GroqModel, MistralModel,
    OpenAIModel,
};
use std::env;
use std::sync::Arc;
use tokio::sync::OnceCell;

static TRACING: OnceCell<()> = OnceCell::const_new();

pub async fn setup() {
    TRACING
        .get_or_init(|| async {
            let _ = dotenvy::dotenv(); // Load .env file if it exists
            // Initialize tracing if strictly needed, but usually cargo test handles output.
            // tracing_subscriber::fmt::init();
        })
        .await;
}

// --- Helpers to get models if keys exist ---

pub fn get_openai_model() -> Option<Arc<OpenAIModel>> {
    if env::var("OPENAI_API_KEY").is_ok() {
        Some(Arc::new(OpenAIModel::new()))
    } else {
        None
    }
}

pub fn get_anthropic_model() -> Option<Arc<AnthropicModel>> {
    if env::var("ANTHROPIC_API_KEY").is_ok() {
        // Assuming AnthropicModel::new() picks up the env var or we pass it
        // We might need to implement new() to read env var in the implementation.
        Some(Arc::new(AnthropicModel::new()))
    } else {
        None
    }
}

pub fn get_groq_model() -> Option<Arc<GroqModel>> {
    if env::var("GROQ_API_KEY").is_ok() {
        Some(Arc::new(GroqModel::new()))
    } else {
        None
    }
}

pub fn get_google_model() -> Option<Arc<GoogleModel>> {
    if env::var("GOOGLE_API_KEY").is_ok() {
        Some(Arc::new(GoogleModel::new()))
    } else {
        None
    }
}

pub fn get_mistral_model() -> Option<Arc<MistralModel>> {
    if env::var("MISTRAL_API_KEY").is_ok() {
        Some(Arc::new(MistralModel::new()))
    } else {
        None
    }
}

pub fn get_azure_model() -> Option<Arc<AzureOpenAIModel>> {
    if env::var("AZURE_OPENAI_API_KEY").is_ok() && env::var("AZURE_OPENAI_ENDPOINT").is_ok() {
        // Assuming AzureOpenAIModel has a default constructor that reads proper env vars
        // or we might need to pass them explicitly if the constructor takes args.
        // For now assuming ::new() or we will fix it when implementing the model.
        Some(Arc::new(AzureOpenAIModel::new()))
    } else {
        None
    }
}

pub async fn get_bedrock_model() -> Option<Arc<AWSBedrockModel>> {
    // Bedrock usually relies on AWS_ACCESS_KEY_ID / AWS_SECRET_ACCESS_KEY / AWS_REGION
    if env::var("AWS_ACCESS_KEY_ID").is_ok() && env::var("AWS_REGION").is_ok() {
        // Bedrock init is async
        Some(Arc::new(AWSBedrockModel::new().await))
    } else {
        None
    }
}
