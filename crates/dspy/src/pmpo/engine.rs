use super::phases::{
    p1_intent::{IntentInput, Phase1Intent},
    p2_context::Phase2Context,
    p3_domain::Phase3Domain,
    p4_strategy::Phase4Strategy,
    p5_operation::Phase5Operation,
    p6_evaluation::Phase6Evaluation,
    p7_presentation::Phase7Presentation,
};
use crate::pmpo::sper::SperLoop;
use crate::primitives::{Chunk, FinishReason};
use async_stream::try_stream;
use futures::Stream;

/// PMPO Engine: Orchestrates the 7 phases of the agent lifecycle.
/// 1. Intent (User Intent -> Normalized Spec)
/// 2. Context (Spec -> RAG/Context)
/// 3. Domain (Context -> Domain Models/Tags)
/// 4. Strategy (Domain + Spec -> Steps)
/// 5. Operation (Steps -> Execution)
/// 6. Evaluation (Execution Result -> Score/Critique)
/// 7. Presentation (Result + Critique -> Final Response)
#[derive(Clone)]
pub struct PmpoEngine {
    p1: Phase1Intent,
    p2: Phase2Context,
    p3: Phase3Domain,
    p4: Phase4Strategy,
    p5: Phase5Operation,
    p6: Phase6Evaluation,
    p7: Phase7Presentation,
}

impl PmpoEngine {
    pub fn new() -> Self {
        Self {
            p1: Phase1Intent,
            p2: Phase2Context,
            p3: Phase3Domain,
            p4: Phase4Strategy,
            p5: Phase5Operation,
            p6: Phase6Evaluation,
            p7: Phase7Presentation,
        }
    }

    pub async fn process(&self, user_request: &str) -> crate::error::Result<String> {
        // 1. Intent
        let intent_res = self
            .p1
            .run(IntentInput {
                raw_request: user_request.to_string(),
            })
            .await?;

        // 2. Context
        let context_res = self.p2.run(intent_res.output).await?;

        // 3. Domain
        let domain_res = self.p3.run(context_res.output).await?;

        // 4. Strategy
        let strategy_res = self.p4.run(domain_res.output).await?;

        // 5. Operation
        let operation_res = self.p5.run(strategy_res.output).await?;

        // 6. Evaluation
        let evaluation_res = self.p6.run(operation_res.output).await?;

        // 7. Presentation
        let presentation_res = self.p7.run(evaluation_res.output).await?;

        Ok(presentation_res.output.final_text)
    }

    pub fn process_stream(
        self,
        user_request: String,
    ) -> impl Stream<Item = crate::error::Result<Chunk>> {
        try_stream! {
            // 1. Intent
            yield Chunk::Status {
                phase: "Intent".to_string(),
                message: "Analyzing intent...".to_string(),
                state: None
            };
            let intent_res = self.p1.run(IntentInput {
                raw_request: user_request.clone(),
            }).await?;

            // 2. Context
            yield Chunk::Status {
                phase: "Context".to_string(),
                message: "Retrieving context...".to_string(),
                state: None
            };
            let context_res = self.p2.run(intent_res.output).await?;

            // 3. Domain
            yield Chunk::Status {
                phase: "Domain".to_string(),
                message: "Identifying domain models...".to_string(),
                state: None
            };
            let domain_res = self.p3.run(context_res.output).await?;

            // 4. Strategy
            yield Chunk::Status {
                phase: "Strategy".to_string(),
                message: "Generating strategy...".to_string(),
                state: None
            };
            let strategy_res = self.p4.run(domain_res.output).await?;

            // 5. Operation
            yield Chunk::Status {
                phase: "Operation".to_string(),
                message: "Executing operations...".to_string(),
                state: None
            };
            let operation_res = self.p5.run(strategy_res.output).await?;

            // 6. Evaluation
            yield Chunk::Status {
                phase: "Evaluation".to_string(),
                message: "Evaluating results...".to_string(),
                state: None
            };
            let evaluation_res = self.p6.run(operation_res.output).await?;

            // 7. Presentation
            yield Chunk::Status {
                phase: "Presentation".to_string(),
                message: "Finalizing response...".to_string(),
                state: None
            };
            let presentation_res = self.p7.run(evaluation_res.output).await?;

            yield Chunk::Content(presentation_res.output.final_text);
            yield Chunk::Finish(FinishReason::Stop);
        }
    }
}
