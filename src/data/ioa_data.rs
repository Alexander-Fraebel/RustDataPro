use crate::data::Ksf;
use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The interval IOA for a single key.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct IntervalIoaData {
    pub exact: f32,
    pub partial: f32,
    pub total: f32,
    pub occurrence: f32,
    pub nonoccurrence: f32,
}

impl IntervalIoaData {
    pub fn normalize(&mut self, n: f32) {
        self.exact /= n;
        self.partial /= n;
        self.total /= n;
        self.occurrence /= n;
        self.nonoccurrence /= n;
    }
}

/// Summary of IOA data.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct IoaData {
    pub interval: IndexMap<Key, IntervalIoaData>,
    pub total_duration: IndexMap<Key, f32>,
    pub total_count: IndexMap<Key, f32>,
    #[serde(skip_serializing)]
    #[serde(skip_deserializing)]
    pub normalized: bool,
}

impl IoaData {
    /// Create a blank IoaData with fields for each Key in the Ksf
    pub fn from_ksf(ksf: &Ksf) -> Self {
        let mut ioa = IoaData::default();
        let (f, d) = ksf.freq_and_dura_keys();
        for k in f {
            // Total duration is meaningless for frequency keys but we need this for alignment when writing
            ioa.total_duration.insert(*k, f32::NAN);
            ioa.interval.insert(*k, IntervalIoaData::default());
            ioa.total_count.insert(*k, 0.0);
        }
        for k in d {
            ioa.total_duration.insert(*k, 0.0);
            ioa.interval.insert(*k, IntervalIoaData::default());
            ioa.total_count.insert(*k, 0.0);
        }
        ioa
    }

    /// Normalize the values. Returns an error if called more than once.
    pub fn normalize(&mut self, n: f32) -> Result<()> {
        if !self.normalized {
            for v in self.interval.values_mut() {
                v.normalize(n);
            }
            for v in self.total_duration.values_mut() {
                *v /= n;
            }
            for v in self.total_count.values_mut() {
                *v /= n;
            }
            self.normalized = true;
            Ok(())
        } else {
            Err(anyhow::anyhow!(
                "attempted to normalize IoaData after it was already normalized"
            ))
        }
    }

    crate::to_and_from_json!(self, "IoaDat");
}
