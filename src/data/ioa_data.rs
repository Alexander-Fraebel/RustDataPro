use crate::data::{DataCollectionType, Ksf, SessionSummary, abstract_key::AbstractKey};
use anyhow::Result;
use egui::Key;
use indexmap::IndexMap;
use std::{
    collections::BTreeMap,
    ops::{Add, Deref, DerefMut, DivAssign},
    path::PathBuf,
};

/// Values for each kind of IOA for a single key.
#[derive(Clone, Default)]
pub struct IoaValues {
    pub exact: f32,
    pub partial: f32,
    pub total: f32,
    pub occurrence: f32,
    pub nonoccurrence: f32,
    pub total_duration: f32,
    pub total_count: f32,
    pub overlap_durations: f32,
}

impl Add for IoaValues {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            exact: self.exact + rhs.exact,
            partial: self.partial + rhs.partial,
            total: self.total + rhs.total,
            occurrence: self.occurrence + rhs.occurrence,
            nonoccurrence: self.nonoccurrence + rhs.nonoccurrence,
            total_duration: self.total_duration + rhs.total_duration,
            total_count: self.total_count + rhs.total_count,
            overlap_durations: self.overlap_durations + rhs.overlap_durations,
        }
    }
}

impl DivAssign<f32> for IoaValues {
    fn div_assign(&mut self, rhs: f32) {
        self.exact /= rhs;
        self.partial /= rhs;
        self.total /= rhs;
        self.occurrence /= rhs;
        self.nonoccurrence /= rhs;
        self.total_duration /= rhs;
        self.total_count /= rhs;
        self.overlap_durations /= rhs;
    }
}

/// Summary of IOA data.
#[derive(Clone, Default)]
pub struct IoaData(IndexMap<AbstractKey, IoaValues>);

impl Deref for IoaData {
    type Target = IndexMap<AbstractKey, IoaValues>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for IoaData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl IoaData {
    /// Create a blank IoaData with fields for each Key in the Ksf
    pub fn from_ksf(ksf: &Ksf) -> Self {
        let mut ioa = IoaData::default();
        let (f, d) = ksf.freq_and_dura_keys();
        for k in f {
            // Total duration is meaningless for frequency keys but we need this for alignment when writing
            ioa.insert(k.clone(), IoaValues::default());
            ioa.entry(k.clone())
                .and_modify(|e| e.total_duration = f32::NAN);
        }
        for k in d {
            ioa.insert(k.clone(), IoaValues::default());
        }
        ioa
    }

    /// Divide all values by a constant. Used for normalizing data.
    pub fn divide(&mut self, n: f32) {
        for v in self.values_mut() {
            *v /= n;
        }
    }

    pub fn iter_raw(&self) -> impl Iterator<Item = (&Key, &IoaValues)> {
        self.iter().filter_map(|(k, v)| match k {
            AbstractKey::Single(key) => Some((key, v)),
            _ => None,
        })
    }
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

    pub fn iter_paired_summaries(
        &mut self,
    ) -> impl Iterator<Item = (SessionSummary, SessionSummary, &mut IoaData)> {
        self.iter_mut()
            .filter(|(_, (p, r, _))| p.is_some() && r.is_some())
            .map(|(_, (p, r, d))| (p.clone().unwrap().0, r.clone().unwrap().0, d))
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
