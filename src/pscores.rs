use std::collections::HashMap;

use anyhow::anyhow;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub enum PScoreType {
    Normal {
        mean: f32,
        stddev: f32,
        range: Option<[f32; 2]>,
    },
    Beta {
        alpha: f32,
        beta: f32,
        range: Option<[f32; 2]>,
    },
}

#[derive(Deserialize, Serialize)]
pub struct PScores {
    pub range: Option<[f32; 2]>,
    pub scores: HashMap<String, Vec<PScoreType>>,
}

impl PScores {
    fn from_path_json(content: &str) -> anyhow::Result<Self> {
        serde_json::from_str::<PScores>(&content).map_err(|e| anyhow!(e))
    }

    fn from_path_toml(content: &str) -> anyhow::Result<Self> {
        toml::from_str::<PScores>(&content).map_err(|e| anyhow!(e))
    }

    fn from_path_yaml(content: &str) -> anyhow::Result<Self> {
        serde_yaml::from_str::<PScores>(&content).map_err(|e| anyhow!(e))
    }

    pub fn from_path(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_path_toml(&content)
            .or(Self::from_path_json(&content))
            .or(Self::from_path_yaml(&content))
    }
}

#[test]
fn do_things() {
    let mut map = HashMap::new();
    map.insert(
        "A".to_string(),
        vec![PScoreType::Beta {
            alpha: 20.0,
            beta: 30.0,
            range: None,
        }],
    );
    map.insert(
        "B".to_string(),
        vec![
            PScoreType::Normal {
                mean: 3.0,
                stddev: 1.0,
                range: None,
            },
            PScoreType::Normal {
                mean: 3.0,
                stddev: 1.0,
                range: None,
            },
        ],
    );

    map.insert(
        "C".to_string(),
        vec![PScoreType::Normal {
            mean: 3.0,
            stddev: 1.0,
            range: Some([10.5, 12.5]),
        }],
    );

    let pscores = PScores {
        range: Some([10.0, 20.0]),
        scores: map,
    };
    let s = toml::to_string_pretty(&pscores).unwrap();
    println!("{s}");
}
