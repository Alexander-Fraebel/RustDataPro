use anyhow::{Context, Result};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use std::{
    ops::{Deref, DerefMut},
    path::Path,
};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Assessment {
    pub session: u32,
    pub preferred_ksf: String,
    pub conditions: IndexSet<String>,
}

impl Default for Assessment {
    fn default() -> Self {
        Self {
            session: 1,
            preferred_ksf: String::new(),
            conditions: IndexSet::default(),
        }
    }
}

impl Assessment {
    pub fn first_condition(&self) -> Option<&String> {
        self.conditions.first()
    }

    pub fn example1() -> Self {
        Self {
            session: 1,
            preferred_ksf: String::new(),
            conditions: ["Alone", "Tangible", "Demand", "Attention", "Toy Play"]
                .into_iter()
                .map(|c| c.to_string())
                .collect(),
        }
    }

    pub fn example2() -> Self {
        Self {
            session: 1,
            preferred_ksf: String::new(),
            conditions: ["DRO", "DRA"].into_iter().map(|c| c.to_string()).collect(),
        }
    }

    crate::to_and_from_json!(self, "Assessment");
}

/// A list of assessments names paired with a list of their conditions.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct AssessmentsData(IndexMap<String, Assessment>);

impl Deref for AssessmentsData {
    type Target = IndexMap<String, Assessment>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for AssessmentsData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl AssessmentsData {
    crate::to_and_from_json!(self, "AssessmentsData");

    pub fn example() -> Self {
        let mut map = IndexMap::new();
        map.insert("FA".into(), Assessment::example1());
        map.insert("SIB Treatment".into(), Assessment::example2());
        Self(map)
    }
}
