use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::FileFormat;

#[derive(Default, Debug, Deserialize, Serialize)]
pub struct Moys {
    pub moys: HashMap<String, f32>,
    pub all: f32,
}

impl Moys {
    pub fn insert_moy(&mut self, key: String, value: f32) {
        self.moys.insert(key, value);
    }

    pub fn calculate_all(&mut self) {
        self.all = self.moys.iter().fold(0.0 as f32, |acc, x| acc + x.1) / self.moys.len() as f32;
    }

    pub fn save_to_path(&self, path: &str, out_format: &FileFormat) {
        std::fs::write(path, self.to_string(out_format)).unwrap();
    }

    fn to_string(&self, out_format: &FileFormat) -> String {
        match out_format {
            FileFormat::Text => format!("{:?}", self),
            FileFormat::Json => serde_json::to_string_pretty(self).unwrap(),
            FileFormat::Toml => toml::to_string_pretty(self).unwrap(),
            FileFormat::Yaml => serde_yaml::to_string(self).unwrap(),
        }
    }

    pub fn print(&self, out_format: &FileFormat) {
        println!("{}", self.to_string(out_format));
    }
}
