use anyhow::Context;
use egui::Key;
use itertools::Itertools;
use serde::{Deserialize, Serialize, Serializer};
use std::{fmt::Display, str::FromStr};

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

fn key_parse_error(variant: &str, value: &str) -> String {
    format!(
        "unable to make a `{}` key from the text `{}` it may contain an error",
        variant, value
    )
}

pub fn parse_and_validate_key(s: &str, variant: &str) -> anyhow::Result<Key> {
    let trimmed = s.trim();
    let k = Key::from_name(trimmed).context(key_parse_error(variant, trimmed))?;
    if !ALLOWED_KSF_KEYS.contains(&k) {
        Err(anyhow::anyhow!(
            "`{}` is not an allowed Key, only letters and numbers are allowed",
            trimmed
        ))
    } else {
        Ok(k)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "String")]
pub enum AbstractKey {
    Single(Key),
    Sum(Vec<Key>),
    During(Key, Key),
    NotDuring(Key, Key),
    Ratio(Key, Key),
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
            }
            AbstractKey::Ratio(key1, key2) => {
                write!(f, "{} / {}", key1.symbol_or_name(), key2.symbol_or_name())
            }
        }
    }
}

impl AbstractKey {
    pub fn is_single(&self) -> bool {
        match self {
            Self::Single(_) => true,
            _ => false,
        }
    }

    pub fn is_derived(&self) -> bool {
        !self.is_single()
    }
}

impl FromStr for AbstractKey {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("+") {
            let terms = s.split("+");
            let mut keys = Vec::new();
            for key in terms {
                keys.push(parse_and_validate_key(key, "Sum")?);
            }
            return Ok(Self::Sum(keys));
        } else {
            match s.split_once("not during") {
                Some((l, r)) => {
                    return Ok(Self::NotDuring(
                        parse_and_validate_key(l, "NotDuring")?,
                        parse_and_validate_key(r, "NotDuring")?,
                    ));
                }
                None => match s.split_once("during") {
                    Some((l, r)) => {
                        return Ok(Self::During(
                            parse_and_validate_key(l, "During")?,
                            parse_and_validate_key(r, "During")?,
                        ));
                    }
                    None => match s.split_once("/") {
                        Some((l, r)) => {
                            return Ok(Self::Ratio(
                                parse_and_validate_key(l, "Ratio")?,
                                parse_and_validate_key(r, "Ratio")?,
                            ));
                        }
                        None => Ok(Self::Single(parse_and_validate_key(s, "Single")?)),
                    },
                },
            }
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
