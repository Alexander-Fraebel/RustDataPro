use crate::data::{DataCollectionType, Ksf, SessionSummary};
use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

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
    /// Divide all values by a constant. Used for normalizing data.
    pub fn divide(&mut self, n: f32) {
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

    /// Divide all values by a constant. Used for normalizing data.
    pub fn divide(&mut self, n: f32) {
        for v in self.interval.values_mut() {
            v.divide(n);
        }
        for v in self.total_duration.values_mut() {
            *v /= n;
        }
        for v in self.total_count.values_mut() {
            *v /= n;
        }
    }

    crate::to_and_from_json!(self, "IoaData");
}

#[derive(Default)]
pub struct IoaDataMap(
    BTreeMap<
        u32,
        (
            Option<(SessionSummary, PathBuf)>,
            Option<(SessionSummary, PathBuf)>,
            IoaData,
        ),
    >,
);

impl Deref for IoaDataMap {
    type Target = BTreeMap<
        u32,
        (
            Option<(SessionSummary, PathBuf)>,
            Option<(SessionSummary, PathBuf)>,
            IoaData,
        ),
    >;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for IoaDataMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl IoaDataMap {
    pub fn insert_summary(&mut self, results: SessionSummary, buf: PathBuf) -> Result<()> {
        match results.data_collection_type {
            DataCollectionType::Primary => {
                self.entry(results.session_number)
                    .and_modify(|e| e.0 = Some((results.clone(), buf.clone())))
                    .or_insert((
                        Some((results.clone(), buf.clone())),
                        None,
                        IoaData::default(),
                    ));
            }
            DataCollectionType::Reliability => {
                self.entry(results.session_number)
                    .and_modify(|e| e.1 = Some((results.clone(), buf.clone())))
                    .or_insert((
                        None,
                        Some((results.clone(), buf.clone())),
                        IoaData::default(),
                    ));
            }
        }
        Ok(())
    }

    pub fn iter_summaries(
        &self,
    ) -> impl Iterator<Item = (&u32, Option<SessionSummary>, Option<SessionSummary>)> {
        self.iter()
            .map(|(n, (p, r, _))| (n, p.clone().map(|x| x.0), r.clone().map(|x| x.0)))
    }

    pub fn iter_paths(&self) -> impl Iterator<Item = (&u32, Option<PathBuf>, Option<PathBuf>)> {
        self.iter()
            .map(|(n, (p, r, _))| (n, p.clone().map(|x| x.1), r.clone().map(|x| x.1)))
    }

    pub fn iter_ioa_data(&self) -> impl Iterator<Item = (&u32, &IoaData)> {
        self.iter().map(|(n, (_, _, d))| (n, d))
    }

    /// How many primary files are included?
    pub fn num_primary_files(&self) -> usize {
        let mut ctr = 0;
        for (_, (p, _r, _)) in self.iter() {
            if p.is_some() {
                ctr += 1;
            }
        }
        ctr
    }

    /// How many reli files are included?
    pub fn num_reli_files(&self) -> usize {
        let mut ctr = 0;
        for (_, (_p, r, _)) in self.iter() {
            if r.is_some() {
                ctr += 1;
            }
        }
        ctr
    }

    /// How many primary files have a matched reli file?
    pub fn num_primary_reli_pairs(&self) -> usize {
        let mut ctr = 0;
        for (_, (p, r, _)) in self.iter() {
            if p.is_some() && r.is_some() {
                ctr += 1;
            }
        }
        ctr
    }
}
