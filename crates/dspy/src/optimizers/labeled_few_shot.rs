use crate::evaluations::Dataset;
use crate::modules::Predict;
use rand::seq::SliceRandom;
use rand::thread_rng;

pub struct LabeledFewShot {
    pub k: usize,
}

impl LabeledFewShot {
    pub fn new(k: usize) -> Self {
        Self { k }
    }

    pub async fn compile(&self, mut student: Predict, dataset: &Dataset) -> Predict {
        let mut rng = thread_rng();
        let mut examples = dataset.examples.clone();
        examples.shuffle(&mut rng);

        let demos = examples.into_iter().take(self.k).collect();
        student.demos = demos;
        student
    }
}
