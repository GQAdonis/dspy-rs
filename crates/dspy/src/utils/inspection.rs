// In Rust, LM history is not always stored on the LM struct like in Python.
// It's often passed around or managed by the client.
// However, OpenAIModel implementation might likely have a history field if we want to "inspect" it
// Or we pass the history (Vec<Message>) to inspect.

/// Inspect the history of messages for a request
pub fn inspect_history(messages: &[crate::models::Message]) {
    println!("\n=== History Inspection ===");
    for msg in messages {
        println!("[{}]", msg.role.to_uppercase());
        println!("{}", msg.content);
        println!("--------------------------");
    }
    println!("==========================\n");
}
