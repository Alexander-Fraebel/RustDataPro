use anyhow::Context;
use egui::Key;
use itertools::Itertools;
use serde::{Deserialize, Serialize, Serializer};
use std::{fmt::Display, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "String")]
pub enum AbstractKey {
    Single(Key),
    Sum(Vec<Key>),
    During(Key, Key),
    NotDuring(Key, Key),
    // Backspace,
    // Start,
    // End,
    // Pause,
}

impl Display for AbstractKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbstractKey::Single(key) => write!(f, "{}", key.symbol_or_name()),
            AbstractKey::Sum(keys) => {
                write!(f, "{}", keys.iter().map(|k| k.symbol_or_name()).join("+"))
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
            } // AbstractKey::Backspace => write!(f, "BS"),
              // AbstractKey::Start => write!(f, "ST"),
              // AbstractKey::End => write!(f, "ET"),
              // AbstractKey::Pause => write!(f, "PT"),
        }
    }
}

impl AbstractKey {
    pub fn is_single(&self) -> bool {
        match self {
            Self::Single(_) => true,
            //| Self::Backspace | Self::Start | Self::End | Self::Pause => true,
            AbstractKey::Sum(_) | AbstractKey::During(_, _) | AbstractKey::NotDuring(_, _) => false,
        }
    }
}

fn key_parse_error(variant: &str, value: &str) -> String {
    format!(
        "unable to make a `{}` key from the text `{}` it may contain an error",
        variant, value
    )
}

impl FromStr for AbstractKey {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("+") {
            let terms = s.split("+");
            let mut keys = Vec::new();
            for key in terms {
                keys.push(Key::from_name(key.trim()).context(key_parse_error("Sum", s))?);
            }
            return Ok(Self::Sum(keys));
        } else if s.contains("not during") {
            match s.split_once("not during") {
                Some((l, r)) => {
                    return Ok(Self::NotDuring(
                        Key::from_name(l.trim()).context(key_parse_error("NotDuring", s))?,
                        Key::from_name(r.trim()).context(key_parse_error("NotDuring", s))?,
                    ));
                }
                None => unreachable!("no `not during` found in NotDuring"),
            }
        } else if s.contains("during") {
            match s.split_once("during") {
                Some((l, r)) => {
                    return Ok(Self::During(
                        Key::from_name(l.trim()).context(key_parse_error("During", s))?,
                        Key::from_name(r.trim()).context(key_parse_error("During", s))?,
                    ));
                }
                None => unreachable!("no `during` found in During"),
            }
        } else {
            Ok(Self::Single(
                Key::from_name(s.trim()).context(key_parse_error("Single", s))?,
            ))
        }
    }
}

impl TryFrom<&str> for AbstractKey {
    type Error = anyhow::Error;
    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        AbstractKey::from_str(value.as_ref())
    }
}

impl TryFrom<String> for AbstractKey {
    type Error = anyhow::Error;
    fn try_from(value: String) -> std::prelude::v1::Result<Self, Self::Error> {
        AbstractKey::from_str(value.as_ref())
    }
}

impl Serialize for AbstractKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&format!("{}", self))
    }
}
