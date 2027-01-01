use anyhow::{Context, Result};
use chrono::{Datelike, Days, Local};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::config::try_parse_date;

pub const EXAMPLE_CLIENT_ID: &'static str = "E0123456789";
pub const TEST_CLIENT_ID: &'static str = "Test_Client";

/// Client information that persists between sessions.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ClientInfo {
    pub name: String,
    pub id: String,
    pub case_manager: String,
    pub primary_therapist: String,
    pub date_of_admission: String,
    pub location: String,
    pub ksfs_path: String,
    pub assessments_path: String,
}

impl ClientInfo {
    /// Number of days since admission.
    pub fn days_since_admission(&self) -> Result<i32> {
        let x = try_parse_date(&self.date_of_admission)?.num_days_from_ce();
        Ok(Local::now().date_naive().num_days_from_ce() - x)
    }

    // Remove all leading and trailing spaces from String fields.
    pub fn trim_all_fields(&mut self) {
        self.name = self.name.trim().to_owned();
        self.id = self.id.trim().to_owned();
        self.case_manager = self.case_manager.trim().to_owned();
        self.primary_therapist = self.primary_therapist.trim().to_owned();
        self.date_of_admission = self.date_of_admission.trim().to_owned();
        self.location = self.location.trim().to_owned();
    }

    pub fn mandatory_creation_fields_set(&self) -> bool {
        !self.id.is_empty() && !self.date_of_admission.is_empty()
    }

    pub fn example() -> Self {
        Self {
            name: String::from("Example Client"),
            id: String::from(EXAMPLE_CLIENT_ID),
            case_manager: String::from("Manager Name"),
            primary_therapist: String::from("BCBA Name"),
            date_of_admission: Local::now()
                .date_naive()
                .checked_sub_days(Days::new(30))
                .unwrap()
                .format(crate::config::DATE_FORMAT)
                .to_string(),
            location: String::from("Room Number"),
            ksfs_path: String::new(),
            assessments_path: String::new(),
        }
    }

    crate::to_and_from_json!(self, "ClientInfo");
}
