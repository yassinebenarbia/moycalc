use std::collections::HashMap;

use anyhow::anyhow;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct Scores {
    pub range: Option<[f32; 2]>,
    pub scores: HashMap<String, Vec<f32>>,
}

impl Scores {
    fn from_path_json(content: &str) -> anyhow::Result<Self> {
        serde_json::from_str::<Scores>(&content).map_err(|e| anyhow!(e))
    }

    fn from_path_toml(content: &str) -> anyhow::Result<Self> {
        toml::from_str::<Scores>(&content).map_err(|e| anyhow!(e))
    }

    fn from_path_yaml(content: &str) -> anyhow::Result<Self> {
        serde_yaml::from_str::<Scores>(&content).map_err(|e| anyhow!(e))
    }

    pub fn from_path(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_path_toml(&content)
            .or(Self::from_path_json(&content))
            .or(Self::from_path_yaml(&content))
    }
}
