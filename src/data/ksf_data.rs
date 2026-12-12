use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use std::{
    ops::{Deref, DerefMut},
    path::Path,
};

use crate::data::derived_key::DerivedKey;

/// KSFs can use only Alphanumeric keys
pub const ALLOWED_KSF_KEYS: [Key; 36] = [
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
    Key::A,
    Key::B,
    Key::C,
    Key::D,
    Key::E,
    Key::F,
    Key::G,
    Key::H,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::M,
    Key::N,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::V,
    Key::W,
    Key::X,
    Key::Y,
    Key::Z,
];

/// A single Keyboard Setup File.
/// List of frequency keybinds and duration keybinds.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Ksf {
    #[serde(default)]
    #[serde(rename(serialize = "frequency", deserialize = "frequency"))]
    pub freq: IndexMap<Key, String>,
    #[serde(default)]
    #[serde(rename(serialize = "duration", deserialize = "duration"))]
    pub dura: IndexMap<Key, String>,
    #[serde(default)]
    pub derived: IndexMap<String, DerivedKey>, // name and description
}

impl Ksf {
    /// All frequency (Key, Description) pairs and all duration (Key, Description) pairs.
    pub fn freq_and_dura(
        &self,
    ) -> (
        impl Iterator<Item = (&Key, &String)>,
        impl Iterator<Item = (&Key, &String)>,
    ) {
        (self.freq.iter(), self.dura.iter())
    }

    /// Two iterators. The first over frequency keys and the second over duration keys.
    pub fn freq_and_dura_keys(&self) -> (impl Iterator<Item = &Key>, impl Iterator<Item = &Key>) {
        (
            self.freq.iter().map(|(k, _)| k),
            self.dura.iter().map(|(k, _)| k),
        )
    }

    /// Iterator over frequency keys.
    pub fn freq_keys(&self) -> impl Iterator<Item = &Key> {
        self.freq.iter().map(|(k, _)| k)
    }

    /// Iterator over duration keys.
    pub fn dura_keys(&self) -> impl Iterator<Item = &Key> {
        self.dura.iter().map(|(k, _)| k)
    }

    /// Iterator over derived keys.
    pub fn derived_keys(&self) -> impl Iterator<Item = &String> {
        self.derived.iter().map(|(k, _)| k)
    }

    /// Create a single IndexMap by cloning the contents of the Ksf. Assumes all keys are unique.
    pub fn create_map(&self) -> IndexMap<Key, String> {
        let mut out = self.freq.clone();
        for (key, desc) in self.dura.iter() {
            out.insert(*key, desc.clone());
        }
        out
    }

    /// Are all keys unique across both frequency and duration?
    pub fn keys_unique(&self) -> bool {
        let (f, d) = self.freq_and_dura_keys();
        f.chain(d).all_unique()
    }

    /// Does the provided key appear in this KSF?
    pub fn contains(&self, key: &Key) -> bool {
        self.freq_keys().contains(key) || self.dura_keys().contains(key)
    }

    /// Does the provided key appear as a frequency key in this KSF?
    pub fn is_freq(&self, key: &Key) -> bool {
        self.freq_keys().contains(key)
    }

    /// Does the provided key appear as a duration key in this KSF?
    pub fn is_dura(&self, key: &Key) -> bool {
        self.dura_keys().contains(key)
    }

    pub fn pretty_print_freq(&self) -> String {
        let mut out = String::new();
        out.push_str("Frequency\n");
        out.push_str(
            &self
                .freq
                .iter()
                .map(|(k, d)| format!("  {}, {d}", k.symbol_or_name()))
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
                .map(|(k, d)| format!("  {}, {d}", k.symbol_or_name()))
                .join("\n"),
        );
        out
    }

    pub fn pretty_print_derived(&self) -> String {
        let mut out = String::new();
        out.push_str("Derived\n");
        out.push_str(
            &self
                .derived
                .iter()
                .map(|(n, d)| format!("  {n} = {d}"))
                .join("\n"),
        );
        out
    }

    pub fn pretty_print_all(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.pretty_print_freq());
        out.push('\n');
        out.push_str(&self.pretty_print_dura());
        out.push('\n');
        out.push_str(&self.pretty_print_derived());
        out
    }

    // Merge a Ksf with another. This overwrites the descriptions of the current Ksf and adds any new keys.
    pub fn merge(&mut self, other: &Self) {
        for (key, desc) in &other.freq {
            self.freq
                .entry(*key)
                .and_modify(|s| *s = desc.clone())
                .or_insert(desc.clone());
        }
        for (key, desc) in &other.dura {
            self.dura
                .entry(*key)
                .and_modify(|s| *s = desc.clone())
                .or_insert(desc.clone());
        }
        for (name, desc) in &other.derived {
            self.derived
                .entry(name.clone())
                .and_modify(|s| *s = desc.clone())
                .or_insert(desc.clone());
        }
    }

    pub fn example() -> Ksf {
        serde_json::from_str(&super::expand_num_names(
            r#"{
                "frequency": {
                    "A": "Aggression",
                    "D": "Disruption",
                    "S": "SIB",
                    "I": "Instruction",
                    "C": "Cooperation",
                    "M": "Mand",
                    "L": "Elope",
                    "V": "Neg Voc",
                    "Z": "Inapp Voc",
                    "F": "Ind FCR",
                    "G": "Prompt FCR",
                    "H": "Inacc FCR"
                },
                "duration": {
                    "K": "Toy Engage",
                    "4": "Sr+",
                    "5": "Sdelta",
                    "J": "Stereotypy"
                },
                "derived": {
                    "CDB": {
                        "Sum": [
                            "A",
                            "D",
                            "S"
                        ]
                    },
                    "CoopRate": {
                        "Ratio": ["C", "I"]
                    },
                    "AggEOA": {
                        "During": ["A", "4"]
                    }
                }
            }"#,
        ))
        .unwrap()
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
        data.insert(String::from("Example"), Ksf::example());
        data
    }

    crate::to_and_from_json!(self, "KsfsData");
}
