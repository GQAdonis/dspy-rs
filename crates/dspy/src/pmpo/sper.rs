use crate::error::Result;
use async_trait::async_trait;
use std::fmt::Debug;

/// Result of a SPER loop execution.
#[derive(Debug, Clone)]
pub struct SperResult<Output> {
    pub output: Output,
    pub iterations: usize,
    pub success: bool,
}

/// The Spec-Plan-Execute-Reflect (SPER) Loop Interface.
/// Each Phase in PMPO implements this trait.
#[async_trait]
pub trait SperLoop<Input, Output>: Send + Sync
where
    Input: Send + Sync + Debug + Clone + 'static,
    Output: Send + Sync + Debug + Clone + 'static,
{
    /// 1. Spec: Normalize and validate the input specification.
    async fn spec(&self, input: Input) -> Result<Input> {
        Ok(input)
    }

    /// 2. Plan: Generate a plan or strategy for execution.
    /// Returns an intermediate "Plan" type, which we abstract as Input for Execute or internal state.
    /// For this generic trait, we assume Plan modifies internal state or returns Context.
    async fn plan(&self, _input: &Input) -> Result<String> {
        Ok("default_plan".to_string())
    }

    /// 3. Execute: Perform the core action.
    async fn execute(&self, input: &Input, plan: &str) -> Result<Output>;

    /// 4. Reflect: Evaluate the output. Returns Ok(Output) if good, Err if needs retry/refinement.
    async fn reflect(&self, _input: &Input, _output: &Output) -> Result<()> {
        Ok(())
    }

    /// Run the full loop with retries/refinement
    async fn run(&self, input: Input) -> Result<SperResult<Output>> {
        let spec = self.spec(input).await?;
        let plan = self.plan(&spec).await?;

        let mut attempts = 0;
        let max_attempts = 3; // configuration

        loop {
            attempts += 1;
            let output = self.execute(&spec, &plan).await?;

            match self.reflect(&spec, &output).await {
                Ok(_) => {
                    return Ok(SperResult {
                        output,
                        iterations: attempts,
                        success: true,
                    });
                }
                Err(e) => {
                    if attempts >= max_attempts {
                        // Return last output with failure status or Error?
                        // PMPO usually wants to fail hard or fallback.
                        return Err(e);
                    }
                    // Refine plan?
                    // In a real impl, we would use the error to update the plan.
                }
            }
        }
    }
}
