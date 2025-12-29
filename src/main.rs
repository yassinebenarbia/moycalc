use clap::{self, Parser, Subcommand, ValueEnum, command};
use material::Materials;
use rand_distr::{Beta, Distribution, Normal};
use serde::Deserialize;

use crate::{moy::Moys, pscores::PScores, scores::Scores};

mod material;
mod moy;
mod pscores;
mod scores;

fn check_range(range: Option<[f32; 2]>, input: &Vec<f32>) -> bool {
    for input in input.iter() {
        if !in_range(range, input) {
            return false;
        }
    }
    return true;
}

// Checks if `input` is in specified `range`
// Returns true if input is in range or range is `None`
// otherwise false
fn in_range(range: Option<[f32; 2]>, input: &f32) -> bool {
    range.map_or(true, |range| {
        range[0] < range[1] && *input > range[0] && *input < range[1]
    })
}

#[derive(Deserialize)]
enum Calculator {
    Predict {
        materias: Materials,
        scores: PScores,
        out_format: FileFormat,
        out_file: Option<String>,
    },
    Calculate {
        materias: Materials,
        scores: Scores,
        out_format: FileFormat,
        out_file: Option<String>,
    },
}

impl Calculator {
    fn run(&self) {
        match self {
            Calculator::Calculate { .. } => self.calculate(),
            Calculator::Predict { .. } => self.predict(),
        }
    }

    fn predict(&self) {
        if let Calculator::Predict {
            materias,
            scores,
            out_format,
            out_file,
        } = self
        {
            let mut moy = 0.0;
            let mut moys = Moys::default();
            for (material, property) in materias.materials.iter() {
                let material_len = property.units.iter().len() as f32;
                if let Some(material_scores) = scores.scores.get(material) {
                    let scores_len = material_scores.iter().len() as f32;
                    if scores_len.ne(&material_len) {
                        eprintln!("{}: Units and scores are not equal in size", material);
                        eprintln!("Skipping...");
                        continue;
                    }
                    for distributions in material_scores.iter() {
                        let sample = match distributions {
                            pscores::PScoreType::Normal {
                                mean,
                                stddev,
                                range,
                            } => {
                                let normal = Normal::new(*mean, *stddev).unwrap();
                                let mut sample = normal.sample(&mut rand::rng());
                                // won't apply first range if inner range is defined
                                if let Some(range) = scores.range
                                    && scores.range.is_none()
                                {
                                    sample = sample.clamp(range[0], range[1]);
                                }
                                // guarded by first if let expression
                                if let Some(range) = range {
                                    sample = sample.clamp(range[0], range[1]);
                                };
                                sample
                            }
                            pscores::PScoreType::Beta { alpha, beta, range } => {
                                let beta = Beta::new(*alpha, *beta).unwrap();
                                let mut sample = beta.sample(&mut rand::rng());
                                // won't apply first range if inner range is defined
                                if let Some(range) = scores.range
                                    && scores.range.is_none()
                                {
                                    sample = sample.clamp(range[0], range[1]);
                                }
                                // guarded by first if let expression
                                if let Some(range) = range {
                                    sample = sample.clamp(range[0], range[1]);
                                };
                                sample
                            }
                        };
                        moy += property.coef * sample;
                    }
                }
                moy /= material_len;
                moys.insert_moy(material.clone(), moy);
                moy = 0.0;
            }
            moys.calculate_all();
            match &out_file {
                Some(path) => moys.save_to_path(path, &out_format),
                None => moys.print(&out_format),
            }
        }
    }

    fn calculate(&self) {
        if let Calculator::Calculate {
            materias,
            scores,
            out_format,
            out_file,
        } = self
        {
            let mut moy = 0.0;
            let mut moys = Moys::default();
            for (material, property) in materias.materials.iter() {
                let material_len = property.units.iter().len() as f32;
                if let Some(material_scores) = scores.scores.get(material) {
                    let scores_len = material_scores.iter().len() as f32;
                    if scores_len.ne(&material_len) {
                        eprintln!("{}: Units and scores are not equal in size", material);
                        eprintln!("Skipping...");
                        continue;
                    }
                    if !check_range(scores.range, material_scores) {
                        eprintln!("{}: Value is not in specified range", material);
                        eprintln!("Skipping...");
                        continue;
                    }
                    for score in material_scores.iter() {
                        moy += property.coef * score;
                    }
                }
                moy /= material_len;
                moys.insert_moy(material.clone(), moy);
                moy = 0.0;
            }
            moys.calculate_all();
            match &out_file {
                Some(path) => moys.save_to_path(path, &out_format),
                None => moys.print(&out_format),
            }
        }
    }

    fn from_cli(cli: Cli) -> anyhow::Result<Self> {
        Ok(match cli.mode {
            CliMode::Calculate {
                materials,
                scores,
                out_format,
                out_file,
            } => Self::Calculate {
                materias: Materials::from_path(&materials)?,
                scores: Scores::from_path(&scores)?,
                out_format,
                out_file,
            },
            CliMode::Predict {
                materials,
                scores,
                out_format: output,
                out_file,
            } => Self::Predict {
                materias: Materials::from_path(&materials)?,
                scores: PScores::from_path(&scores)?,
                out_format: output,
                out_file,
            },
        })
    }
}

#[derive(Deserialize, Debug, Clone, ValueEnum, PartialEq, Eq)]
enum FileFormat {
    Text,
    Json,
    Toml,
    Yaml,
}

#[derive(Deserialize, Debug, Clone, ValueEnum, PartialEq, Eq)]
enum SimplifiedMods {
    Calculate,
    Predict,
}

#[derive(Deserialize, Debug, Clone, Subcommand)]
enum CliMode {
    /// Calculate final score using concrete estimate of your scores
    #[command(arg_required_else_help = true)]
    Calculate {
        /// Path to file containing the studied materials. You can pass Toml, Yaml or Json file
        #[arg(long, required = true)]
        materials: String,
        /// Path to file  containing scores. You can pass Toml, Yaml or Json file
        #[arg(long, required = true)]
        scores: String,
        /// Specified output format (optional)
        #[arg(long, required = false, value_enum, default_value_t = FileFormat::Json)]
        out_format: FileFormat,
        /// Specified output file (optional)
        #[arg(long, required = false)]
        out_file: Option<String>,
    },
    /// Estimate final score using prbablistic description of your scores
    #[command(arg_required_else_help = true)]
    Predict {
        /// Path to file containing the studied materials. You can pass Toml, Yaml or Json file
        #[arg(long, required = true)]
        materials: String,
        /// Path to file  containing estimated scores. You can pass Toml, Yaml or Json file
        #[arg(long, required = true)]
        scores: String,
        /// Specified output format (optional)
        #[arg(long, required = false, value_enum, default_value_t = FileFormat::Json)]
        out_format: FileFormat,
        /// Specified output file (optional)
        #[arg(long, required = false)]
        out_file: Option<String>,
    },
}

#[derive(Debug, Parser)]
#[command(name = "calc")]
#[command(about = "Calculate your final score", long_about = None)]
struct Cli {
    #[command(subcommand)]
    mode: CliMode,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    Calculator::from_cli(cli)?.run();
    Ok(())
}
