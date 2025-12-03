#[cfg(feature = "ml")]
use ort::{Session, Value, SessionOutputs};
use std::path::Path;

use crate::ml::models::ModelType;

pub struct InferenceEngine {
    #[cfg(feature = "ml")]
    session: Option<Session>,
    model_type: ModelType,
}

impl InferenceEngine {
    #[cfg(feature = "ml")]
    pub fn new<P: AsRef<Path>>(model_path: P, model_type: ModelType) -> Result<Self, Box<dyn std::error::Error>> {
        let session = Session::builder()?
            .with_optimization_level(ort::GraphOptimizationLevel::Level3)?
            .commit_from_file(model_path)?;

        Ok(Self {
            session: Some(session),
            model_type,
        })
    }

    #[cfg(not(feature = "ml"))]
    pub fn new<P: AsRef<Path>>(_model_path: P, model_type: ModelType) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            model_type,
        })
    }

    #[cfg(feature = "ml")]
    pub fn infer(&self, input: &[f32]) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let session = self.session.as_ref()
            .ok_or("Model session not initialized")?;

        // Reshape input based on model requirements
        let input_shape = self.get_input_shape();
        let input_tensor = ndarray::Array::from_shape_vec(input_shape, input.to_vec())?;

        // Run inference
        let outputs: SessionOutputs = session.run(ort::inputs!["input" => Value::from_array(input_tensor)?]?)?;

        // Extract output
        let output = outputs["output"]
            .try_extract_tensor::<f32>()?
            .view()
            .to_owned();

        Ok(output.into_raw_vec())
    }

    #[cfg(not(feature = "ml"))]
    pub fn infer(&self, _input: &[f32]) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        // Return dummy output when ML feature is disabled
        Ok(vec![0.0; 10])
    }

    fn get_input_shape(&self) -> Vec<usize> {
        match self.model_type {
            ModelType::Stillness | ModelType::HeadShake | ModelType::Walking | ModelType::Fall | ModelType::Gesture => {
                // Standard temporal CSI shape: [batch, timesteps, features]
                vec![1, 100, 64] // 100 frames, 64 subcarriers
            }
            ModelType::ReID | ModelType::RGANet => {
                // Spatial feature shape
                vec![1, 256, 64] // 256 spatial features, 64 channels
            }
        }
    }

    pub fn model_type(&self) -> ModelType {
        self.model_type
    }

    pub fn get_output_labels(&self) -> Vec<&str> {
        match self.model_type {
            ModelType::Stillness => vec!["No Activity", "Stillness"],
            ModelType::HeadShake => vec!["No Shake", "Head Shake"],
            ModelType::Walking => vec!["Stationary", "Walking", "Running"],
            ModelType::Fall => vec!["Normal", "Fall Detected"],
            ModelType::Gesture => vec![
                "No Gesture",
                "Wave",
                "Swipe Left",
                "Swipe Right",
                "Push",
                "Pull",
            ],
            ModelType::ReID => vec!["Person A", "Person B", "Person C", "Unknown"],
            ModelType::RGANet => vec!["Standing", "Sitting", "Walking", "Lying"],
        }
    }

    pub fn softmax(logits: &[f32]) -> Vec<f32> {
        let max = logits.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        let exps: Vec<f32> = logits.iter().map(|&x| (x - max).exp()).collect();
        let sum: f32 = exps.iter().sum();
        exps.iter().map(|&x| x / sum).collect()
    }

    pub fn argmax(values: &[f32]) -> usize {
        values.iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(idx, _)| idx)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_softmax() {
        let logits = vec![1.0, 2.0, 3.0];
        let probs = InferenceEngine::softmax(&logits);
        let sum: f32 = probs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_argmax() {
        let values = vec![0.1, 0.8, 0.1];
        assert_eq!(InferenceEngine::argmax(&values), 1);
    }
}
