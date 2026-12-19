use anyhow::Context;
use egui::Key;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use std::fmt::Display;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AbstractKey {
    Single(Key),
    Sum(Vec<Key>),
    During(Key, Key),
    NotDuring(Key, Key),
}

impl Display for AbstractKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbstractKey::Single(key) => write!(f, "{}", key.symbol_or_name()),
            AbstractKey::Sum(keys) => {
                write!(f, "{}", keys.iter().map(|k| k.symbol_or_name()).join(" + "))
            }
            AbstractKey::During(key1, key2) => {
                write!(
                    f,
                    "{} during {}",
                    key1.symbol_or_name(),
                    key2.symbol_or_name()
                )
            }
            AbstractKey::NotDuring(key1, key2) => {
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

impl AbstractKey {
    pub fn is_single(&self) -> bool {
        match self {
            AbstractKey::Single(_) => true,
            _ => false,
        }
    }
}

impl TryFrom<&str> for AbstractKey {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        if value.contains("+") {
            let terms = value.split("+");
            let mut keys = Vec::new();
            for key in terms {
                keys.push(
                    Key::from_name(key.trim()).context("invalid Key while making Sum variant")?,
                );
            }
            return Ok(Self::Sum(keys));
        } else if value.contains("not during") {
            match value.split_once("not during") {
                Some((l, r)) => {
                    return Ok(Self::NotDuring(
                        Key::from_name(l.trim())
                            .context("invalid Key while making NotDuring variant")?,
                        Key::from_name(r.trim())
                            .context("invalid Key while making NotDuring variant")?,
                    ));
                }
                None => unreachable!("no `not during` found in NotDuring"),
            }
        } else if value.contains("during") {
            match value.split_once("during") {
                Some((l, r)) => {
                    return Ok(Self::During(
                        Key::from_name(l.trim())
                            .context("invalid Key while making During variant")?,
                        Key::from_name(r.trim())
                            .context("invalid Key while making During variant")?,
                    ));
                }
                None => unreachable!("no `during` found in During"),
            }
        } else {
            Ok(Self::Single(
                Key::from_name(value.trim()).context("invalid Key while making Single variant")?,
            ))
        }
    }
}
