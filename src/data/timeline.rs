use super::abstract_key::AbstractKey;
use crate::{
    data::{Ksf, OneDecimal},
    utils::rounded_f32,
};
use anyhow::{Context, Result};
use egui::Key;
use indexmap::IndexMap;
use itertools::Itertools;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, SeqAccess, Visitor},
};
use std::{
    fmt::Formatter,
    ops::{Deref, DerefMut},
    path::Path,
};

fn serialize_timeline<S>(items: &[(Key, f32)], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_seq(items.iter().map(|(k, v)| (k, OneDecimal(*v))))
}

fn deserialize_timeline<'de, D>(deserializer: D) -> Result<Vec<(Key, f32)>, D::Error>
where
    D: Deserializer<'de>,
{
    struct VecVisitor;

    impl<'de> Visitor<'de> for VecVisitor {
        type Value = Vec<(Key, f32)>;

        fn expecting(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            f.write_str("a sequence of Key, f32 pairs")
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0));

            while let Some((name, value)) = seq.next_element::<(String, f32)>()? {
                let key = Key::from_name(name.trim())
                    .ok_or_else(|| de::Error::custom(format!("unknown Key name: {name:?}")))?;
                out.push((key, value));
            }

            Ok(out)
        }
    }

    deserializer.deserialize_seq(VecVisitor)
}

/// Sequence of keypresses and their relative to the start of session
/// The timeline contains actual raw Keys from egui not AbstractKeys.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Timeline(
    #[serde(
        serialize_with = "serialize_timeline",
        deserialize_with = "deserialize_timeline"
    )]
    Vec<(Key, f32)>,
);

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
                .context("invalid line found when reading Timeline, missing comma")?;

            let key = Key::from_name(k.trim()).context(format!(
                "invalid key name `{}` found when reading Timeline",
                k.trim(),
            ))?;

            // Remove the previous keypress when Backspace is detected
            // Assume Backspace only appears when valid
            if key == Key::Backspace && !out.is_empty() {
                out.pop();
            }

            out.push((
                key,
                time.trim().parse().context(format!(
                    "invalid time value `{}` found when reading Timeline",
                    time.trim()
                ))?,
            ));
        }
        Ok(out)
    }

    /// Marge another Timeline to this one, assuming that it begins immediately after this one ends.
    pub fn merge(&mut self, other: &Timeline) {
        let offset = self.last().unwrap_or(&(Key::Space, 0.0)).1;
        for (key, time) in other.iter() {
            self.push((*key, time + offset));
        }
    }

    pub fn total_time(&self) -> f32 {
        self.iter().map(|(_, t)| *t).last().unwrap_or(0.0)
    }

    /// Calculate how many time a key was pressed and the total time that key was on, assuming it was off at the start of session.
    pub fn key_statistics(&self, key: Key) -> (f32, f32) {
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
        (count as f32, rounded_f32(duration))
    }

    /// Assumes that f is a frequency key and d is a duration key. Counts how many times f was clicked while d was on.
    pub fn freq_during_dura(&self, f: &Key, d: &Key) -> f32 {
        let mut count = 0;

        let mut key_on = false;
        for (k, _) in self.iter() {
            if k == d {
                key_on = !key_on;
            }
            if k == f {
                if key_on {
                    count += 1;
                }
            }
        }

        count as f32
    }

    /// Assumes that f is a frequency key and d is a duration key. Counts how many times f was clicked while d was off.
    pub fn freq_not_during_dura(&self, f: &Key, d: &Key) -> f32 {
        let mut count = 0;

        let mut key_off = true;
        for (k, _) in self.iter() {
            if k == d {
                key_off = !key_off;
            }
            if k == f {
                if key_off {
                    count += 1;
                }
            }
        }

        count as f32
    }

    /// Assumes that l and r are both duration keys. Determines how many seconds of overlap there are for l and r.
    /// This is commutative.
    /// This does not allow for pauses.
    /// TODO: Make this allow for pauses
    pub fn dura_overlap(&self, l: &Key, r: &Key) -> f32 {
        let mut duration = 0.0;

        let mut last_started = 0.0;
        let mut l_on = false;
        let mut r_on = false;
        let mut paused = false;
        for (key, t) in self.iter() {
            // Were we overlapping when we got to this key.
            let was_overlapping = l_on && r_on;

            // If the timeline pauses while both keys are on update the overlap time
            if !paused && *key == egui::Key::Space && was_overlapping {
                duration += t - last_started;
                paused = !paused;
                continue;
            }
            // When the timeline UNpauses while both keys are on update the last started time
            if paused && *key == egui::Key::Space && was_overlapping {
                last_started = *t;
                paused = !paused;
                continue;
            }

            if key == l {
                l_on = !l_on;
            }
            if key == r {
                r_on = !r_on;
            }

            // If both keys are newly active save the time this happeneds
            if l_on && r_on && !was_overlapping {
                last_started = *t;
            }

            // If either key is newly off update the time
            if !(l_on ^ r_on) && was_overlapping {
                duration += t - last_started;
            }
        }
        // If both keys are on at the end of session update the time
        if l_on && r_on {
            duration += self.total_time() - last_started
        }

        duration
    }

    /// This is NOT commutative.
    pub fn ratio_of_counts(&self, n: &Key, d: &Key) -> f32 {
        let num = self.key_statistics(*n).0;
        let den = self.key_statistics(*d).0;
        num / den
    }

    /// Time between each key press.
    pub fn inter_response_times(&self, k: &Key) -> Vec<f32> {
        self.single_key_times(k)
            .tuple_windows()
            .map(|(l, r)| r - l)
            .collect()
    }

    /// Mean time between key presses
    pub fn mean_inter_response_times(&self, k: &Key) -> f32 {
        let irs = self.inter_response_times(k);
        irs.iter().sum::<f32>() / (irs.len() as f32)
    }

    /// Summary of the frequency keys in the Ksf.
    pub fn calculate_frequency_data(&self, ksf: &Ksf) -> IndexMap<AbstractKey, f32> {
        let mut map = IndexMap::new();
        for key in ksf.freq_keys() {
            match key {
                AbstractKey::Single(k) => {
                    map.insert(key.clone(), self.key_statistics(*k).0);
                }
                AbstractKey::Sum(items) => {
                    let mut sum = 0.0;
                    for item in items {
                        sum += self.key_statistics(*item).0;
                    }
                    map.insert(key.clone(), sum);
                }
                AbstractKey::During(f, d) => {
                    map.insert(key.clone(), self.freq_during_dura(f, d));
                }
                // AbstractKey::NotDuring(f, d) => {
                //     map.insert(key.clone(), self.freq_not_during_dura(f, d));
                // }
                AbstractKey::Ratio(n, d) => {
                    map.insert(key.clone(), self.ratio_of_counts(n, d));
                }
            }
        }
        map
    }

    /// Summary of the duration keys in the Ksf.
    pub fn calculate_duration_data(&self, ksf: &Ksf) -> IndexMap<AbstractKey, (f32, f32)> {
        let mut map = IndexMap::new();
        for key in ksf.dura_keys() {
            match key {
                AbstractKey::Single(k) => {
                    map.insert(key.clone(), self.key_statistics(*k));
                }
                AbstractKey::Sum(items) => {
                    let mut sum_count = 0.0;
                    let mut sum_time = 0.0;
                    for item in items {
                        let stats = self.key_statistics(*item);
                        sum_count += stats.0;
                        sum_time += stats.1;
                    }
                    map.insert(key.clone(), (sum_count, sum_time));
                }
                AbstractKey::During(l, r) => {
                    map.insert(key.clone(), (-1.0, self.dura_overlap(l, r)));
                }
                // AbstractKey::NotDuring(l, r) => {
                //     map.insert(key.clone(), (-1.0,, self.dura_not_overlap(l, r)));
                // }
                AbstractKey::Ratio(n, d) => {
                    map.insert(key.clone(), (-1.0, self.ratio_of_counts(n, d)));
                }
            }
        }
        map
    }

    /// Return (Total Time, Active Time, Pause Time) as implied by the Timeline.
    pub fn calculate_durations(&self) -> (f32, f32, f32) {
        let total_time = self.total_time();
        let pause_time = self.key_statistics(Key::Space).1;
        let active_time = total_time - pause_time;

        (total_time, active_time, pause_time)
    }

    pub fn single_key_times(&self, key: &Key) -> impl Iterator<Item = f32> {
        self.iter().filter(move |e| e.0 == *key).map(|e| e.1)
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
