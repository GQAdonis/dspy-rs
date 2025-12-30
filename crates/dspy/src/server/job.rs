use crate::error::Result;
use crate::evaluations::Dataset;
use crate::modules::Module;
use crate::optimizers::Teleprompter;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Running(String),
    Completed,
    Failed(String),
}

/// A job that runs an optimizer on a student module.
pub struct OptimizationJob<M: Module + Clone + 'static> {
    pub id: String,
    pub status: Arc<Mutex<JobStatus>>,
    optimizer: Arc<dyn Teleprompter<M>>,
    student: M,
    trainset: Dataset,
}

impl<M: Module + Clone + Send + Sync> OptimizationJob<M> {
    pub fn new(
        id: String,
        optimizer: Arc<dyn Teleprompter<M>>,
        student: M,
        trainset: Dataset,
    ) -> Self {
        Self {
            id,
            status: Arc::new(Mutex::new(JobStatus::Pending)),
            optimizer,
            student,
            trainset,
        }
    }

    /// Runs the optimization job.
    /// Returns a channel to receive the optimized module when done (or error).
    pub fn run(&self) -> mpsc::Receiver<Result<M>> {
        let (tx, rx) = mpsc::channel(1);
        let optimizer = self.optimizer.clone();
        let student = self.student.clone();
        let trainset = self.trainset.clone(); // Dataset needs to be Clone! (Vec is Clone)
        // Dataset struct is: pub struct Dataset { pub examples: Vec<Example> }
        // We need to derive Clone for Dataset in `evaluations/mod.rs`.

        let status = self.status.clone();

        tokio::spawn(async move {
            {
                let mut lock = status.lock().unwrap();
                *lock = JobStatus::Running("Starting optimization...".into());
            }

            match optimizer.compile(student, &trainset).await {
                Ok(optimized_module) => {
                    {
                        let mut lock = status.lock().unwrap();
                        *lock = JobStatus::Completed;
                    }
                    let _ = tx.send(Ok(optimized_module)).await;
                }
                Err(e) => {
                    {
                        let mut lock = status.lock().unwrap();
                        *lock = JobStatus::Failed(e.to_string());
                    }
                    let _ = tx.send(Err(e)).await;
                }
            }
        });

        rx
    }

    pub fn get_status(&self) -> JobStatus {
        self.status.lock().unwrap().clone()
    }
}
