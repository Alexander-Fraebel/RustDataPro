use anyhow::Context;
use egui::Key;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Deserialize, Serialize, Default, Debug, Clone, PartialEq, Eq)]
pub enum DerivedKey {
    #[default]
    None,
    Sum(Vec<Key>),
    Ratio(Key, Key),
    During(Key, Key),
    NotDuring(Key, Key),
}

// impl Serialize for DerivedKey {
//     fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
//     where
//         S: Serializer,
//     {
//         RawValue::from_string(format!("{}", self))
//             .expect("unable to serialize DerivedKey")
//             .serialize(serializer)
//     }
// }

impl Display for DerivedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DerivedKey::None => write!(f, "NONE"),
            DerivedKey::Sum(keys) => {
                write!(f, "{}", keys.iter().map(|k| k.symbol_or_name()).join(" + "))
            }
            DerivedKey::Ratio(key1, key2) => {
                write!(f, "{} / {}", key1.symbol_or_name(), key2.symbol_or_name())
            }
            DerivedKey::During(key1, key2) => {
                write!(
                    f,
                    "{} during {}",
                    key1.symbol_or_name(),
                    key2.symbol_or_name()
                )
            }
            DerivedKey::NotDuring(key1, key2) => {
                write!(
                    f,
                    "{} not during {}",
                    key1.symbol_or_name(),
                    key2.symbol_or_name()
                )
            }
        }
    }
}

impl TryFrom<&str> for DerivedKey {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        if value.contains("+") {
            let terms = value.split("+");
            let mut keys = Vec::new();
            for key in terms {
                keys.push(Key::from_name(key.trim()).context("invalid Key")?);
            }
            return Ok(Self::Sum(keys));
        }
        if value.contains("/") {
            match value.split_once("/") {
                Some((l, r)) => {
                    return Ok(Self::Ratio(
                        Key::from_name(l.trim()).context("invalid Key")?,
                        Key::from_name(r.trim()).context("invalid Key")?,
                    ));
                }
                None => unreachable!("no `/` found in Ratio"),
            }
        }
        if value.contains("not during") {
            match value.split_once("not during") {
                Some((l, r)) => {
                    return Ok(Self::NotDuring(
                        Key::from_name(l.trim()).context("invalid Key")?,
                        Key::from_name(r.trim()).context("invalid Key")?,
                    ));
                }
                None => unreachable!("no `not during` found in NotDuring"),
            }
        }
        if value.contains("during") {
            match value.split_once("during") {
                Some((l, r)) => {
                    return Ok(Self::During(
                        Key::from_name(l.trim()).context("invalid Key")?,
                        Key::from_name(r.trim()).context("invalid Key")?,
                    ));
                }
                None => unreachable!("no `during` found in During"),
            }
        }
        Err(anyhow::anyhow!("Not a valid DerivedKey"))
    }
}
