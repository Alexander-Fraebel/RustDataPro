pub mod assessment_data;
pub mod client_and_session_data;
pub mod client_info;
pub mod ioa_data;
pub mod ksf_data;
pub mod session_info;
pub mod session_summary;
pub mod timeline;

pub use assessment_data::*;
pub use client_and_session_data::*;
pub use client_info::*;
pub use ioa_data::*;
pub use ksf_data::*;
pub use session_info::*;
pub use session_summary::*;
pub use timeline::*;

use regex::Regex;
use serde::{Serialize, Serializer};
use serde_json::value::RawValue;
use std::cell::LazyCell;

/// A regex that matches a KSF
pub const KSF_REGEX: LazyCell<Regex> = LazyCell::new(|| {
    Regex::new(r#"\{\n *"frequency": *\[\n( *.+\n)+ *\],\n *"duration": *\[\n( *.+\n)+ *\]\n}"#)
        .unwrap()
});

/// A regex that matches a Timeline from a temp file
pub const TEMP_TIMELINE: LazyCell<Regex> =
    LazyCell::new(|| Regex::new(r#"([a-zA-Z0-9\.]+, *[a-zA-Z0-9\.]+\n)+"#).unwrap());

const LEAF_PAIR_FIND: LazyCell<Regex> =
    LazyCell::new(|| Regex::new(r#"\[\n\s+(.+),\n\s+(.+)\n\s+\]"#).unwrap());
const LEAF_PAIR_REPLACE: &'static str = r#"[$1, $2]"#;

const NUM_NAME_FIND: LazyCell<Regex> =
    LazyCell::new(|| Regex::new(r#""Num([0123456789])""#).unwrap());
const NUM_NAME_REPLACE: &'static str = r#""$1""#;

/// Renames Egui number key names to just the number (which is easier to read and more obvious to write) and makes the representation more compact.
pub fn compact_json_leaves(text: &str) -> String {
    let t = LEAF_PAIR_FIND.replace_all(&text, LEAF_PAIR_REPLACE);
    let t = NUM_NAME_FIND.replace_all(&t, NUM_NAME_REPLACE);
    t.to_string()
}

const NUM_FIND: LazyCell<Regex> = LazyCell::new(|| Regex::new(r#""([0123456789])""#).unwrap());
const NUM_REPLACE: &'static str = r#""Num$1""#;

/// Rename numbers to number key names that Egui will recognize
pub fn expand_num_names(text: &str) -> String {
    NUM_FIND.replace_all(&text, NUM_REPLACE).to_string()
}

struct OneDecimal(f32);

impl Serialize for OneDecimal {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_one_decimal(&self.0, serializer)
    }
}

fn serialize_one_decimal<S>(val: &f32, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if !val.is_finite() {
        panic!("cannot serialize NaN or Infinity")
    }

    RawValue::from_string(format!("{:.1}", val))
        .expect("cannot serialize NaN or Infinity")
        .serialize(serializer)
}

#[macro_export]
macro_rules! to_and_from_json {
    ($self:expr, $context:literal) => {
        pub fn from_json_file(file_path: &Path) -> Result<Self> {
            Self::from_json(&std::fs::read_to_string(file_path)?)
        }

        pub fn from_json(json: &str) -> Result<Self> {
            serde_json::from_str(&crate::data::expand_num_names(json))
                .context(format!("unable to build {} from json", $context))
        }

        pub fn to_json(&self) -> Result<String> {
            Ok(crate::data::compact_json_leaves(
                &serde_json::to_string_pretty(&self)
                    .context(format!("unable to convert {} to json", $context))?,
            ))
        }

        // pub fn from_toml_file(file_path: &Path) -> Result<Self> {
        //     Self::from_toml(&std::fs::read_to_string(file_path)?)
        // }

        // pub fn from_toml(toml: &str) -> Result<Self> {
        //     toml::from_str(&crate::data::expand_num_names(toml))
        //         .context(format!("unable to build {} from toml", $context))
        // }

        // pub fn to_toml(&self) -> Result<String> {
        //     let t: toml::Value = serde_json::from_str(&self.to_json()?)?;
        //     Ok(toml::to_string_pretty(&t)
        //         .context(format!("unable to convert {} to toml", $context))?)
        // }
    };
}
