use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use serde_with::serde_as;
use std::{
    ops::{Deref, DerefMut},
    path::Path,
};

use crate::data::abstract_key::AbstractKey;

/// A single Keyboard Setup File.
/// List of frequency keybinds and duration keybinds.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde_as]
pub struct Ksf {
    #[serde(default)]
    #[serde(rename(serialize = "frequency", deserialize = "frequency"))]
    #[serde_as(as = "Map<DisplayFromStr, _>")]
    pub freq: IndexMap<AbstractKey, String>,
    #[serde(default)]
    #[serde(rename(serialize = "duration", deserialize = "duration"))]
    #[serde_as(as = "Map<DisplayFromStr, _>")]
    pub dura: IndexMap<AbstractKey, String>,
}

impl Ksf {
    /// All frequency (Key, Description) pairs and all duration (Key, Description) pairs.
    pub fn freq_and_dura(
        &self,
    ) -> (
        impl Iterator<Item = (&AbstractKey, &String)>,
        impl Iterator<Item = (&AbstractKey, &String)>,
    ) {
        (self.freq.iter(), self.dura.iter())
    }

    /// Two iterators. The first over frequency keys and the second over duration keys.
    pub fn freq_and_dura_keys(
        &self,
    ) -> (
        impl Iterator<Item = &AbstractKey>,
        impl Iterator<Item = &AbstractKey>,
    ) {
        (
            self.freq.iter().map(|(k, _)| k),
            self.dura.iter().map(|(k, _)| k),
        )
    }

    /// Iterator over frequency keys.
    pub fn freq_keys(&self) -> impl Iterator<Item = &AbstractKey> {
        self.freq.iter().map(|(k, _)| k)
    }

    /// Just the Single keys.
    pub fn single_freq(&self) -> impl Iterator<Item = (&AbstractKey, &String)> {
        self.freq.iter().filter(|(k, _)| k.is_single())
    }

    /// Just the key contained in each Single variant.
    pub fn raw_freq_keys(&self) -> impl Iterator<Item = &Key> {
        self.freq.iter().filter_map(|(k, _)| match k {
            AbstractKey::Single(key) => Some(key),
            _ => None,
        })
    }

    /// Iterator over duration keys.
    pub fn dura_keys(&self) -> impl Iterator<Item = &AbstractKey> {
        self.dura.iter().map(|(k, _)| k)
    }

    /// Just the key contained in each Single variant.
    pub fn raw_dura_keys(&self) -> impl Iterator<Item = &Key> {
        self.dura.iter().filter_map(|(k, _)| match k {
            AbstractKey::Single(key) => Some(key),
            _ => None,
        })
    }

    /// Just the Single keys.
    pub fn single_dura(&self) -> impl Iterator<Item = (&AbstractKey, &String)> {
        self.dura.iter().filter(|(k, _)| k.is_single())
    }

    /// Create a single IndexMap by cloning the contents of the Ksf. Assumes all keys are unique.
    pub fn create_map(&self) -> IndexMap<AbstractKey, String> {
        let mut out = self.freq.clone();
        for (key, desc) in self.dura.iter() {
            out.insert(key.clone(), desc.clone());
        }
        out
    }

    /// Are all keys unique across both frequency and duration?
    pub fn keys_unique(&self) -> bool {
        let (f, d) = self.freq_and_dura_keys();
        f.chain(d).all_unique()
    }

    /// Does the provided key appear in this KSF?
    pub fn contains(&self, key: &AbstractKey) -> bool {
        self.freq_keys().contains(key) || self.dura_keys().contains(key)
    }

    /// Does the provided key appear as a frequency key in this KSF?
    pub fn is_freq(&self, key: &AbstractKey) -> bool {
        self.freq_keys().contains(key)
    }

    /// Does the provided key appear as a duration key in this KSF?
    pub fn is_dura(&self, key: &AbstractKey) -> bool {
        self.dura_keys().contains(key)
    }

    pub fn pretty_print_freq(&self) -> String {
        let mut out = String::new();
        out.push_str("Frequency\n");
        out.push_str(
            &self
                .freq
                .iter()
                .map(|(k, d)| format!("  {} = {d}", k))
                .join("\n"),
        );
        out
    }

    pub fn pretty_print_dura(&self) -> String {
        let mut out = String::new();
        out.push_str("Duration\n");
        out.push_str(
            &self
                .dura
                .iter()
                .map(|(k, d)| format!("  {} = {d}", k))
                .join("\n"),
        );
        out
    }

    pub fn pretty_print_all(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.pretty_print_freq());
        out.push('\n');
        out.push_str(&self.pretty_print_dura());
        out
    }

    // Merge a Ksf with another. This overwrites the descriptions of the current Ksf and adds any new keys.
    pub fn merge(&mut self, other: &Self) {
        for (key, desc) in &other.freq {
            self.freq
                .entry(key.clone())
                .and_modify(|s| *s = desc.clone())
                .or_insert(desc.clone());
        }
        for (key, desc) in &other.dura {
            self.dura
                .entry(key.clone())
                .and_modify(|s| *s = desc.clone())
                .or_insert(desc.clone());
        }
    }

    pub fn example1() -> Ksf {
        let mut k = Ksf::default();
        for (def, name) in [
            ("A", "Aggression"),
            ("D", "Disruption"),
            ("S", "Self Injury"),
            ("M", "Mand"),
            ("L", "LoudVoc"),
            ("A+D+S", "CDB"),
            ("S during K", "PlaySIB"),
            ("S not during K", "NonPlaySIB"),
        ] {
            k.freq
                .insert(AbstractKey::try_from(def).unwrap(), String::from(name));
        }

        for (def, name) in [
            ("K", "Toy Engage"),
            ("4", "Sr+"),
            ("5", "Sdelta"),
            ("J", "Stereotypy"),
            ("J during K", "PlayStere"),
            ("J during 5", "WorkStere"),
        ] {
            k.dura
                .insert(AbstractKey::try_from(def).unwrap(), String::from(name));
        }

        k
    }

    pub fn example2() -> Ksf {
        let mut k = Ksf::default();
        for (def, name) in [
            ("Q", "Question Given"),
            ("R", "Relevant Answer"),
            ("I", "Irrelevant Answer"),
            ("N", "No Response"),
            ("L", "LoudVoc"),
            ("S", "Swearing"),
            ("M", "Mand"),
            ("R+I", "Total Responses"),
            ("L+S", "InappVoc"),
            ("M during 1", "Work Mands"),
            ("M not during 1", "NonWork Mands"),
        ] {
            k.freq
                .insert(AbstractKey::try_from(def).unwrap(), String::from(name));
        }

        for (def, name) in [("1", "Work"), ("2", "Break"), ("3", "Play")] {
            k.dura
                .insert(AbstractKey::try_from(def).unwrap(), String::from(name));
        }

        k
    }

    crate::to_and_from_json!(self, "Ksf");
}

/// A map of KSFs indexed by name. The order of the map is stable.
#[derive(Serialize, Deserialize, Default, Debug)]
pub struct KsfsData(pub IndexMap<String, Ksf>);

impl Deref for KsfsData {
    type Target = IndexMap<String, Ksf>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for KsfsData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl KsfsData {
    // Return an error with the name of the first KSF that does not have all unique keys
    pub fn all_keys_unique(&self) -> Result<()> {
        for (name, ksf) in self.iter() {
            if !ksf.keys_unique() {
                return Err(anyhow::anyhow!(
                    "the KSF named `{name}` uses the same key more than once"
                ));
            }
        }
        Ok(())
    }

    pub fn example() -> KsfsData {
        let mut data = KsfsData::default();
        data.insert(String::from("SevereBx"), Ksf::example1());
        data.insert(String::from("SkillAcc"), Ksf::example2());
        data
    }

    crate::to_and_from_json!(self, "KsfsData");
}
