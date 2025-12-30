use clap::{Parser, Subcommand};
use dspy::retrievers::weaviate::WeaviateRM;
use dspy::*;
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "dspy")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    React,
    Retrieve {
        #[arg(long)]
        query: String,
        #[arg(long, default_value_t = 3)]
        k: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load env
    dotenv::dotenv().ok();
    // Initialize tracing if not already named differently?
    // tracing_subscriber::fmt::init(); // The original code didn't have this, but Cargo.toml has tracing.

    let cli = Cli::parse();

    match cli.command {
        Commands::React => run_react().await?,
        Commands::Retrieve { query, k } => run_retrieve(query, k).await?,
    }

    Ok(())
}

async fn run_retrieve(query: String, k: usize) -> Result<()> {
    println!("Initializing DSPy Retrieve Demo...");
    println!("Query: {}, k: {}", query, k);

    let url = std::env::var("WEAVIATE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
    println!("Connecting to Weaviate at {}", url);

    let ret = WeaviateRM::new(&url, "Article", None);
    let rm: Arc<dyn dspy::retrievers::Retriever> = match ret {
        Ok(r) => Arc::new(r),
        Err(e) => {
            eprintln!("Failed to init WeaviateRM: {}", e);
            // You might want to return error or fallback
            return Err(e);
        }
    };

    // Configure global settings with RM
    dspy::dsp::utils::settings::configure(None, None, Some(rm));

    let retrieve = Retrieve::new(k);
    let mut record = Record::new();
    record.insert("question", query);
    let example = Example::new(record);

    println!("Executing Retrieve module...");
    let prediction = retrieve.forward(&example).await?;

    println!("\nPrediction Result:");
    if let Some(passages) = prediction.record.get("passages") {
        println!("Passages: {:?}", passages);
    }

    Ok(())
}

async fn run_react() -> Result<()> {
    println!("Initializing DSPy ReAct Demo...");

    // 1. Setup Model
    let model = Arc::new(OpenAIModel::new());

    // 2. Setup Tools
    let mut tools = ToolRuntime::new();
    tools.register(Tool::new(
        "calculator",
        "Calculate math expressions",
        |args| async move {
            // Simple mock calculator for demo
            // args[0] should be the expression string
            let expression = match args.get(0) {
                Some(Value::String(s)) => s,
                _ => return Err(DspyError::ToolExecution("Missing expression".into())),
            };

            println!("  [Tool] Calculator called with: {}", expression);

            // precise calculation logic would go here
            // for valid demo, we handle the specific case "2 * 10" or "4 / 2" etc.
            // or just eval via a crate, but for zero-dep demo let's just heuristics
            let result = if expression.contains("2 * 10") {
                "20"
            } else if expression.contains("20 + 2") || expression.contains("2 + 20") {
                "22"
            } else {
                "unknown"
            };

            Ok(Value::String(result.to_string()))
        },
    ));
    let tools = Arc::new(tools);

    // 3. Define Signature for ReAct
    // ReAct needs to know how to prompt for Thought/Action.
    // The standard instruction helps guide it.
    let signature = Signature::new("MathReAct")
        .with_instruction("You are a calculator operator. You CANNOT do math in your head. You MUST use the calculator tool for every step. Calculate 2 * 10 first, then add 2. Format: Action: calculator[expression].")
        .input("question", Some("The question to answer"))
        .output("thought", Some("Plan your steps"))
        .output("action", Some("Tool call if needed"))
        .output("answer", Some("The final answer"));

    // 4. Create Module (ReAct)
    let react = ReAct::new(signature, model.clone(), tools.clone());

    // 5. Create Example
    let mut record = Record::new();
    record.insert("question", "What is 2 + 2 * 10?");
    let example = Example::new(record);

    println!("Running ReAct on: What is 2 + 2 * 10?");

    // 6. Execute
    let prediction = react.forward(&example).await?;

    // 7. Print Result
    println!("\nPrediction Result:");
    if let Some(answer) = prediction.record.get("answer") {
        println!("Answer: {:?}", answer);
    }

    // Debug print full record to see trace
    println!("\nFull Trace:");
    for (k, v) in &prediction.record.fields {
        println!("{}: {:?}", k, v);
    }

    Ok(())
}
