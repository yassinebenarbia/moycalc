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

#[allow(unused)]
mod test {
    use std::collections::HashMap;

    use crate::{
        material::{MaterialProperties, Materials},
        pscores::PScoreType,
        scores::Scores,
    };

    #[test]
    fn test_pscore() {
        let mut map = HashMap::new();
        map.insert(
            "Algorithms".to_string(),
            vec![PScoreType::Beta {
                alpha: 20.0,
                beta: 30.0,
                range: None,
            }],
        );
        map.insert(
            "Probablity".to_string(),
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
            "Graph".to_string(),
            vec![PScoreType::Normal {
                mean: 3.0,
                stddev: 1.0,
                range: Some([10.5, 12.5]),
            }],
        );

        let pscores = PScores {
            range: Some([1.0, 20.0]),
            scores: map,
        };
        let s = serde_yaml::to_string(&pscores).unwrap();
        println!("{s}");
    }

    #[test]
    fn test_score() {
        let mut map = HashMap::new();
        map.insert("Algorithms".to_string(), vec![10.0, 14.0]);
        map.insert("Probablity".to_string(), vec![14.0, 16.0]);
        map.insert("Graph".to_string(), vec![12.0, 14.0]);

        let scores = Scores {
            range: Some([1.0, 20.0]),
            scores: map,
        };
        let s = serde_json::to_string_pretty(&scores).unwrap();
        println!("{s}");
    }

    #[test]
    fn test_material() {
        let mut map = HashMap::new();
        map.insert(
            "Algorithms".to_string(),
            MaterialProperties {
                coef: 1.0,
                units: vec![0.2, 0.8],
            },
        );
        map.insert(
            "Probablity".to_string(),
            MaterialProperties {
                coef: 1.0,
                units: vec![0.2, 0.8],
            },
        );
        map.insert(
            "Graph".to_string(),
            MaterialProperties {
                coef: 1.0,
                units: vec![0.2, 0.8],
            },
        );

        let materials = Materials { materials: map };
        let s = serde_yaml::to_string(&materials).unwrap();
        println!("{s}");
    }
}
