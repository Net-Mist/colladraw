use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ColladrawType {
    Image,
    RgbImage,
    RgbaImage,
    GrayscaleImage,
    Text,
    Audio,
    Video,
    BinaryMaskImage,
    DepthMap,
    Integer,
    Real,
    Mesh,
    TexturedMesh,
    RgbImageList,
    RgbaImageList,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServingModel {
    pub name: String,
    pub inputs: HashMap<String, ColladrawType>,
    pub output_type: ColladrawType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerStatus {
    pub url: String,
    pub healthy: bool,
    pub models: Vec<ServingModel>,
}

impl RunnerStatus {
    pub fn new(url: String) -> Self {
        Self {
            url,
            healthy: false,
            models: Vec::new(),
        }
    }

    pub fn serve_model(&self, model_name: &str) -> bool {
        self.models.iter().any(|model| model.name == model_name)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UploadResult {
    pub filename: String,
    pub url: String,
}
