use std::path::{Path, PathBuf};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelType {
    Stillness,
    HeadShake,
    Walking,
    Fall,
    Gesture,
    ReID,
    RGANet,
}

impl ModelType {
    pub fn name(&self) -> &str {
        match self {
            ModelType::Stillness => "stillness",
            ModelType::HeadShake => "headshake",
            ModelType::Walking => "walking",
            ModelType::Fall => "fall",
            ModelType::Gesture => "gesture",
            ModelType::ReID => "reid",
            ModelType::RGANet => "rga_net",
        }
    }

    pub fn filename(&self) -> String {
        format!("{}.onnx", self.name())
    }

    pub fn description(&self) -> &str {
        match self {
            ModelType::Stillness => "Detect stationary human presence",
            ModelType::HeadShake => "Detect head shaking motion",
            ModelType::Walking => "Detect walking patterns",
            ModelType::Fall => "Detect fall events",
            ModelType::Gesture => "Recognize hand gestures",
            ModelType::ReID => "Person re-identification",
            ModelType::RGANet => "Relation-aware global attention network",
        }
    }

    pub fn all() -> Vec<ModelType> {
        vec![
            ModelType::Stillness,
            ModelType::HeadShake,
            ModelType::Walking,
            ModelType::Fall,
            ModelType::Gesture,
            ModelType::ReID,
            ModelType::RGANet,
        ]
    }
}

pub struct ModelManager {
    models_dir: PathBuf,
    loaded_models: HashMap<ModelType, PathBuf>,
}

impl ModelManager {
    pub fn new<P: AsRef<Path>>(models_dir: P) -> Self {
        Self {
            models_dir: models_dir.as_ref().to_path_buf(),
            loaded_models: HashMap::new(),
        }
    }

    pub fn scan_models(&mut self) -> Result<Vec<ModelType>, std::io::Error> {
        let mut found_models = Vec::new();

        for model_type in ModelType::all() {
            let model_path = self.models_dir.join(model_type.filename());
            if model_path.exists() {
                self.loaded_models.insert(model_type, model_path);
                found_models.push(model_type);
            }
        }

        Ok(found_models)
    }

    pub fn get_model_path(&self, model_type: ModelType) -> Option<&Path> {
        self.loaded_models.get(&model_type).map(|p| p.as_path())
    }

    pub fn is_loaded(&self, model_type: ModelType) -> bool {
        self.loaded_models.contains_key(&model_type)
    }

    pub fn available_models(&self) -> Vec<ModelType> {
        self.loaded_models.keys().copied().collect()
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_type_names() {
        assert_eq!(ModelType::Stillness.name(), "stillness");
        assert_eq!(ModelType::Fall.filename(), "fall.onnx");
    }

    #[test]
    fn test_model_manager() {
        let manager = ModelManager::new("models");
        assert_eq!(manager.models_dir(), Path::new("models"));
    }
}
