use crate::{
    data::{Ksf, OneDecimal, derived_key::DerivedKey},
    utils::rounded_f32,
};

use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use itertools::Itertools;
use serde::{Deserialize, Serialize, Serializer};
use std::{
    ops::{Deref, DerefMut},
    path::Path,
};

fn serialize_timeline<S>(items: &[(Key, f32)], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_seq(items.iter().map(|(k, v)| (k, OneDecimal(*v))))
}

/// Sequence of keypresses and their relative to the start of session
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Timeline(#[serde(serialize_with = "serialize_timeline")] Vec<(Key, f32)>);

impl Deref for Timeline {
    type Target = Vec<(Key, f32)>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Timeline {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Timeline {
    /// Build a Timeline from a string slice formatted so that each line is formatted as: KEY,TIME
    pub fn from_text(s: &str) -> Result<Timeline> {
        let mut out = Self::default();
        for line in s.lines() {
            let (k, time) = line
                .split_once(",")
                .context("invalid line found when creating Timeline, missing comma")?;

            let key = Key::from_name(k.trim()).context(format!(
                "invalid key name {} found when creating Timeline",
                k.trim(),
            ))?;

            // Remove the previous keypress when Backspace is detected
            // Assume Backspace only appears when valid
            if key == Key::Backspace && !out.is_empty() {
                out.pop();
            }

            out.push((
                key,
                time.trim()
                    .parse()
                    .context("invalid time value found when creating timeline")?,
            ));
        }
        Ok(out)
    }

    /// Marge another Timeline to this one, assuming that it begins immediately after this one ends.
    pub fn merge(&mut self, other: &Timeline) {
        let offset = self.last().unwrap_or(&(Key::Space, 0.0)).1;
        for item in other.iter() {
            self.push((item.0, item.1 + offset));
        }
    }

    pub fn total_time(&self) -> f32 {
        self.iter().map(|(_, t)| *t).last().unwrap_or(0.0)
    }

    /// Calculate how many time a key was pressed and the total time that key was on, assuming it was off at the start of session.
    pub fn key_statistics(&self, key: Key) -> (u32, f32) {
        let mut duration = 0.0;
        let mut count = 0;
        let mut last_click = 0.0;
        let mut key_on = false;
        for (k, time) in self.iter() {
            if *k == key {
                count += 1;
                if key_on {
                    duration += time - last_click;
                    key_on = false;
                } else {
                    key_on = true;
                }
                last_click = *time;
            }
        }
        // Capture the time implied if the key was still on when session ended
        if key_on {
            duration += self.total_time() - last_click;
        }
        (count, rounded_f32(duration))
    }

    /// Summary of the frequency keys in the Ksf.
    pub fn calculate_frequency_data(&self, ksf: &Ksf) -> IndexMap<Key, u32> {
        let mut map = IndexMap::new();
        for key in ksf.freq_keys() {
            map.insert(*key, self.key_statistics(*key).0);
        }
        map
    }

    /// Summary of the duration keys in the Ksf.
    pub fn calculate_duration_data(&self, ksf: &Ksf) -> IndexMap<Key, (u32, f32)> {
        let mut map = IndexMap::new();
        for key in ksf.dura_keys() {
            map.insert(*key, self.key_statistics(*key));
        }
        map
    }

    /// Summary of the all of the derived keys in the Ksf.
    pub fn caclulate_derived_data(&self, ksf: &Ksf) -> IndexMap<String, f32> {
        let mut map = IndexMap::new();
        for (name, key_def) in ksf.derived.iter() {
            map.insert(name.clone(), self.calculate_derived_key(key_def));
        }
        map
    }

    /// Return (Total Time, Active Time, Pause Time) as implied by the Timeline.
    pub fn calculate_durations(&self) -> (f32, f32, f32) {
        let total_time = rounded_f32(self.total_time());
        let pause_time = rounded_f32(self.key_statistics(Key::Space).1);
        let active_time = rounded_f32(total_time - pause_time);

        (total_time, active_time, pause_time)
    }

    /// Calculate information about a derived key. All information is reported as f32 including for Sum, During, and NotDuring keys.
    pub fn calculate_derived_key(&self, key: &DerivedKey) -> f32 {
        match key {
            DerivedKey::None => 0.0,
            DerivedKey::Sum(keys) => {
                let mut sum = 0;
                for k in keys.iter() {
                    sum += self.key_statistics(*k).0;
                }
                sum as f32
            }
            DerivedKey::Ratio(key1, key2) => {
                let numer = self.key_statistics(*key1).0 as f32;
                let denom = self.key_statistics(*key2).0 as f32;
                numer / denom
            }
            DerivedKey::During(key1, key2) => {
                let mut count = 0;
                let mut key_on = false;
                for (k, _) in self.iter() {
                    if k == key2 {
                        if key_on {
                            key_on = false;
                        } else {
                            key_on = true;
                        }
                    } else if k == key1 {
                        if key_on {
                            count += 1;
                        }
                    }
                }
                count as f32
            }
            DerivedKey::NotDuring(key1, key2) => {
                let mut count = 0;
                let mut key_off = true;
                for (k, _) in self.iter() {
                    if k == key2 {
                        if key_off {
                            key_off = false;
                        } else {
                            key_off = true;
                        }
                    } else if k == key1 {
                        if key_off {
                            count += 1;
                        }
                    }
                }
                count as f32
            }
        }
    }

    pub fn single_key(&self, key: Key) -> impl Iterator<Item = f32> {
        self.iter().filter(move |e| e.0 == key).map(|e| e.1)
    }

    pub fn pretty_print(&self) -> String {
        self.iter()
            .map(|(k, t)| format!("{}, {}", k.symbol_or_name(), t))
            .join("\n")
    }

    crate::to_and_from_json!(self, "Timeline");
}

impl FromIterator<(Key, f32)> for Timeline {
    fn from_iter<I: IntoIterator<Item = (Key, f32)>>(iter: I) -> Self {
        Timeline(iter.into_iter().collect())
    }
}
