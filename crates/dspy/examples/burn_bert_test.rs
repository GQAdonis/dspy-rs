#[cfg(feature = "local")]
use burn::tensor::Tensor;
#[cfg(feature = "local")]
use burn_ndarray::NdArray;
#[cfg(feature = "local")]
use dspy::dsp::models::bert::{BertConfig, BertModel};

#[cfg(feature = "local")]
fn main() {
    println!("Checking Burn BERT types...");

    let config = BertConfig {
        hidden_size: 768,
        num_hidden_layers: 2, // Small for fast test
        num_attention_heads: 12,
        intermediate_size: 3072,
        hidden_act: "gelu".to_string(),
        vocab_size: 30522,
        max_position_embeddings: 512,
        type_vocab_size: 2,
        layer_norm_eps: 1e-12,
    };

    let device = Default::default();
    let model: BertModel<NdArray<f32>> = config.init(&device);

    println!("Model initialized successfully: {:?}", model);

    // Create dummy input
    // We need Tensor<B, 2, Int>
    let input_ids = Tensor::<NdArray<f32>, 2, burn::tensor::Int>::zeros([1, 10], &device);
    let mask = Tensor::<NdArray<f32>, 2, burn::tensor::Int>::ones([1, 10], &device);

    let output = model.forward(input_ids, mask);
    println!("Output shape: {:?}", output.dims());
}

#[cfg(not(feature = "local"))]
fn main() {
    println!("Please run with --features local");
}
