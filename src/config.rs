use crate::{
    // data::{AssessmentsData, KsfsData},
    utils::{overwrite_file, windows_error_dialog},
};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

pub const CLIENT_DATA_FILE_NAME: &'static str = "client_data.json";
pub const ASSESSMENTS_FILE_NAME: &'static str = "assessments.json";
pub const KSF_FILE_NAME: &'static str = "ksf_data.json";
pub const CONFIG_FILE_NAME: &'static str = "config.json";
pub const SESSION_DATA_FOLDER_NAME: &'static str = "Session Records";
pub const IOA_DATA_FOLDER_NAME: &'static str = "IOA Data";
pub const DATE_FORMAT: &'static str = "%m/%d/%Y";
pub const ALT_DATE_FORMAT: &'static str = "%m-%d-%Y";

pub fn try_parse_date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s, DATE_FORMAT)
        .or_else(|_| NaiveDate::parse_from_str(s, ALT_DATE_FORMAT))
        .context("unable to parse date")
}

pub fn path_to_config_file() -> Result<PathBuf> {
    Ok(std::env::current_dir()
        .context("error accessing current directory")?
        .join(CONFIG_FILE_NAME))
}

fn hardcoded_zoom() -> f32 {
    1.0
}

fn hardcoded_root_dir() -> String {
    String::from("C:\\DataProClients")
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    #[serde(default = "hardcoded_zoom")]
    pub zoom: f32,
    #[serde(default = "hardcoded_root_dir")]
    pub root_dir: String,
    #[serde(default)]
    pub last_therapist: String,
    #[serde(default)]
    pub last_data_collector: String,
    // #[serde(default)]
    // pub suffler_state: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            zoom: hardcoded_zoom(),
            root_dir: hardcoded_root_dir(),
            last_therapist: String::default(),
            last_data_collector: String::default(),
            // suffler_state: String::default(),
        }
    }
}

impl Config {
    /// Search the directory the program is in for a config file and try to load it
    pub fn try_from_current_dir() -> Result<Self> {
        if let Ok(path_buf) = std::env::current_dir() {
            let path_to_config = path_buf.join(CONFIG_FILE_NAME);
            if File::open(&path_to_config).is_err() {
                windows_error_dialog(anyhow::anyhow!(
                    "unable to read {}\na default config file will be created at {}",
                    CONFIG_FILE_NAME,
                    path_to_config.to_string_lossy()
                ));
                overwrite_file(Ok(path_to_config.clone()), &Self::default().to_json()?)?;
                return Ok(Self::default());
            }
            Config::from_json_file(&path_to_config)
        } else {
            Err(anyhow::anyhow!(
                "current directory could not be accessed while looking for {}",
                CONFIG_FILE_NAME
            ))
        }
    }

    crate::to_and_from_json!(self, "Config");
}
