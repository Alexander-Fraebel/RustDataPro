use crate::data::OneDecimal;
use crate::data::abstract_key::AbstractKey;
use crate::data::{
    ClientAndSessionInfo, DataCollectionType, KSF_REGEX, Ksf, SessionInfo, TEMP_TIMELINE,
    serialize_one_decimal, timeline::Timeline,
};
use crate::utils::{date_time_string, overwrite_file, rounded_f32};

use anyhow::{Context, Result, anyhow};
use chrono::Local;
use egui::Key;
use indexmap::IndexMap;
use itertools::Itertools;
use rand::SeedableRng;
use rand_distr::Distribution;
use rust_xlsxwriter::*;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn serialize_freq_data<S>(
    map: &IndexMap<AbstractKey, f32>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_map(map.iter().map(|(k, val)| (k, (OneDecimal(*val)))))
}

fn serialize_dura_data<S>(
    map: &IndexMap<AbstractKey, (f32, f32)>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.collect_map(
        map.iter()
            .map(|(k, (count, val))| (k, (OneDecimal(*count), OneDecimal(*val)))),
    )
}

/// Output of a single session. Includes the Client and Session data along with the recorded keypresses and times, and the KSF to translate those.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct SessionSummary {
    // Notes
    pub notes: String,
    // Client information
    pub client_name: String,
    pub client_id: String,
    pub case_manager: String,
    pub primary_therapist: String,
    pub session_number: u32,
    pub days_since_admission: i32,
    pub location: String,
    // Summary information
    #[serde(serialize_with = "serialize_one_decimal")]
    pub total_time: f32,
    #[serde(serialize_with = "serialize_one_decimal")]
    pub active_time: f32,
    #[serde(serialize_with = "serialize_one_decimal")]
    pub pause_time: f32,
    #[serde(serialize_with = "serialize_freq_data")]
    pub frequency_data: IndexMap<AbstractKey, f32>,
    #[serde(serialize_with = "serialize_dura_data")]
    pub duration_data: IndexMap<AbstractKey, (f32, f32)>,
    pub ksf: Ksf,
    // Session information
    pub session_start_time: String,
    pub assessment: String,
    pub condition: String,
    pub therapist: String,
    pub data_collector: String,
    pub data_collection_type: DataCollectionType,
    pub timeline: Timeline,
}

impl SessionSummary {
    pub fn save_to_folder(&self, path: PathBuf) -> Result<()> {
        let stem = &self.file_name_stem();
        let mut json_file_name = path.join(&format!("{stem}.json"));
        let mut ex = String::new();
        while json_file_name.exists() {
            ex.push_str("_ex");
            json_file_name.pop();
            json_file_name = json_file_name.join(&format!("{stem}{ex}.json"));
        }
        overwrite_file(Ok(json_file_name.clone()), &self.to_json()?)?;

        // let toml_file_name = path.join(&format!("{stem}{ex}.toml"));
        // overwrite_file(Ok(toml_file_name), &self.to_toml()?)?;

        let mut workbook = self.to_xlsx()?;
        let xlsx_file_name = path.join(&format!("{stem}{ex}.xlsx"));
        workbook.save(xlsx_file_name)?;

        Ok(())
    }

    /// Rebuild a SessionSummary from a temp file.
    pub fn rebuild(text: &str) -> Result<SessionSummary> {
        let mut out = Self::default();

        out.notes = String::from("rebuilt from temp file");

        let mut lines = text.lines();
        out.client_name = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.client_id = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.case_manager = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.primary_therapist = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.session_number = lines.next().ok_or(anyhow!("missing line"))?.parse()?;
        out.days_since_admission = lines.next().ok_or(anyhow!("missing line"))?.parse()?;
        out.location = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.session_start_time = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.assessment = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.condition = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.therapist = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.data_collector = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;
        out.data_collection_type = lines.next().ok_or(anyhow!("missing line"))?.try_into()?;

        out.ksf = Ksf::from_json(
            KSF_REGEX
                .find(text)
                .context("unable to find valid KSF data")?
                .as_str(),
        )?;

        out.timeline = Timeline::from_text(
            TEMP_TIMELINE
                .find(text)
                .context("unable to find a valid Timeline data")?
                .as_str(),
        )?;

        out.frequency_data = out.timeline.calculate_frequency_data(&out.ksf);
        out.duration_data = out.timeline.calculate_duration_data(&out.ksf);

        (out.total_time, out.active_time, out.pause_time) = out.timeline.calculate_durations();

        Ok(out)
    }

    /// Merge any number of SessionSummary files. Total time, active time, pause time, frequency data, duration data, and timeline are merged.
    /// Everything else is copied from the first file.
    pub fn merge(results: &[SessionSummary]) -> Result<SessionSummary> {
        let mut out = Self::default();
        if results.is_empty() {
            return Err(anyhow::anyhow!("no files to merge"));
        }

        // Cloned from the first result and all MUST to match for all files
        out.client_name = results[0].client_name.clone();
        out.client_id = results[0].client_id.clone();
        out.data_collection_type = results[0].data_collection_type;
        out.session_number = results[0].session_number;
        out.ksf = results[0].ksf.clone();
        out.assessment = results[0].assessment.clone();
        out.condition = results[0].condition.clone();

        // Cloned from first results but DONT need to match for all files
        out.session_start_time = results[0].session_start_time.clone();
        out.days_since_admission = results[0].days_since_admission;

        // Merge from the files DONT need to match for all files
        out.case_manager = results
            .iter()
            .map(|s| &s.case_manager)
            .unique()
            .join(" and ");
        out.primary_therapist = results
            .iter()
            .map(|s| &s.primary_therapist)
            .unique()
            .join(" and ");
        out.data_collector = results
            .iter()
            .map(|s| &s.data_collector)
            .unique()
            .join(" and ");
        out.location = results.iter().map(|s| &s.location).unique().join(" and ");
        out.therapist = results.iter().map(|s| &s.therapist).unique().join(" and ");

        for result in results.iter() {
            if result.client_id != out.client_id
                || result.client_name != out.client_name
                || result.ksf != out.ksf
                || result.assessment != out.assessment
                || result.condition != out.condition
                || result.data_collection_type != out.data_collection_type
            {
                return Err(anyhow::anyhow!(
                    "when merging files all of the following must be the same: client_name, client_id, assessment, condition, ksf, and data_collection_type"
                ));
            }

            out.timeline.merge(&result.timeline);

            out.total_time += result.total_time;
            out.active_time += result.active_time;
            out.pause_time += result.pause_time;

            for (key, count) in result.frequency_data.iter() {
                out.frequency_data
                    .entry(key.clone())
                    .and_modify(|n| *n += count)
                    .or_insert(*count);
            }
            for (key, (count, time)) in result.duration_data.iter() {
                out.duration_data
                    .entry(key.clone())
                    .and_modify(|(c, t)| {
                        *c += count;
                        *t += time;
                    })
                    .or_insert((*count, *time));
            }
        }
        out.notes = format!(
            "Merged from sessions: {}",
            results.iter().map(|s| s.session_number).join(", ")
        );
        Ok(out)
    }

    /// Is this file the complement of another file? Do they have the same Ksf, Client ID, Session Number, Assessment, and Condition?
    pub fn complement_of(&self, other: &Self) -> Result<()> {
        let mut err = Vec::new();
        if self.ksf != other.ksf {
            err.push("KSFs do not match");
        }
        if self.client_id != other.client_id {
            err.push("Client IDs do not match");
        }
        if self.session_number != other.session_number {
            err.push("Session Numbers do not match");
        }
        if self.assessment != other.assessment {
            err.push("Assessments do not match");
        }
        if self.condition != other.condition {
            err.push("Conditions do not match");
        }
        if other.data_collection_type == self.data_collection_type {
            err.push("Both files have the same data collection type.");
        }

        if err.is_empty() {
            Ok(())
        } else {
            Err(anyhow!(err.join("\n")))
        }
    }

    pub fn is_primary(&self) -> bool {
        self.data_collection_type == DataCollectionType::Primary
    }

    pub fn is_reliability(&self) -> bool {
        self.data_collection_type == DataCollectionType::Reliability
    }

    pub fn file_name_stem(&self) -> String {
        format!(
            "{}-{}-{}-S{:>03}-{}", // three digit aligned session number is sufficient for six sessions every working day for about seven months
            self.assessment
                .chars()
                .filter(|c| !c.is_whitespace()) // remove whitespace from file name
                .take(5) // maximum length for better alignment
                .collect::<String>(),
            self.condition
                .chars()
                .filter(|c| !c.is_whitespace()) // remove whitespace from file name
                .take(5) // maximum length for better alignment
                .collect::<String>(),
            self.client_id,
            self.session_number,
            self.data_collection_type.abbrev(),
        )
    }

    pub fn xlsx_file_name(&self) -> String {
        format!("{}.xlsx", self.file_name_stem())
    }

    pub fn json_file_name(&self) -> String {
        format!("{}.json", self.file_name_stem())
    }

    pub fn merged_xlsx_file_name(&self) -> String {
        format!("{}_MERGED.xlsx", self.file_name_stem())
    }

    pub fn merged_json_file_name(&self) -> String {
        format!("{}_MERGED.json", self.file_name_stem())
    }

    pub fn to_xlsx(&self) -> Result<Workbook> {
        let mut workbook = Workbook::new();

        /////////////////////////
        // Resuable Formatting //
        /////////////////////////
        let percentage = Format::new()
            .set_num_format("0.0%")
            .set_align(FormatAlign::Center);
        let one_decimal = Format::new()
            .set_num_format("0.0")
            .set_align(FormatAlign::Center);
        let bold = Format::new().set_bold();
        let centered = Format::new().set_align(FormatAlign::Center);
        let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();
        let centered_underlined = Format::new()
            .set_align(FormatAlign::Center)
            .set_underline(FormatUnderline::Single);

        ///////////////////////////
        // Information Worksheet //
        ///////////////////////////

        let information = workbook.add_worksheet();
        information.set_name("Information")?;
        information.set_column_width_pixels(column_name_to_number("A"), 90)?;
        information.set_column_width_pixels(column_name_to_number("B"), 50)?;
        information.set_column_width_pixels(column_name_to_number("C"), 20)?;
        information.set_column_width_pixels(column_name_to_number("D"), 90)?;
        information.set_column_width_pixels(column_name_to_number("E"), 90)?;
        information.set_column_width_pixels(column_name_to_number("F"), 20)?;
        information.set_column_width_pixels(column_name_to_number("G"), 90)?;
        information.set_column_width_pixels(column_name_to_number("H"), 90)?;

        ///////////////////////////////
        // Basic Session Information //
        ///////////////////////////////
        let mut row = 1;
        let mut col = 0;
        information.write_with_format(row, col, "Session:", &bold)?;
        information.write(row, col + 1, self.session_number)?;
        row += 1;

        information.write_with_format(row, col, "DOA:", &bold)?;
        information.write(row, col + 1, self.days_since_admission)?;
        // row += 1;

        // information.write_with_format(row, col, "Active Time:", &bold)?;
        // information.write_with_format(row, col + 1, self.active_time, &one_decimal)?;
        // row += 1;

        // information.write_with_format(row, col, "Paused Time:", &bold)?;
        // information.write_with_format(row, col + 1, self.pause_time, &one_decimal)?;
        // row += 1;

        // information.write_with_format(row, col, "Total Time:", &bold)?;
        // information.write_with_format(row, col + 1, self.total_time, &one_decimal)?;

        row = 1;
        col += 3;
        information.write_with_format(row, col, "Assessment:", &bold)?;
        information.write(row, col + 1, &self.assessment)?;
        row += 1;

        information.write_with_format(row, col, "Condition:", &bold)?;
        information.write(row, col + 1, &self.condition)?;
        row += 1;

        information.write_with_format(row, col, "Data Type:", &bold)?;
        information.write(row, col + 1, self.data_collection_type.to_string())?;
        row += 1;

        information.write_with_format(row, col, "Location:", &bold)?;
        information.write(row, col + 1, &self.location)?;

        ///////////////////////
        // Summarize the KSF //
        ///////////////////////
        row = 1;
        col += 3;

        information.write_with_format(row, col, "Key", &centered_underlined)?;
        information.write_with_format(row, col + 1, "Description", &centered_underlined)?;
        row += 1;
        for (key, desc) in self.ksf.freq.iter() {
            match key {
                AbstractKey::Single(k) => {
                    information.write_with_format(row, col, k.symbol_or_name(), &centered_bold)?;
                    information.write(row, col + 1, desc)?;
                }
                _ => {
                    information.write_with_format(row, col, desc, &centered_bold)?;
                    information.write(row, col + 1, key.to_string())?;
                }
            }
            row += 1;
        }
        for (key, desc) in self.ksf.dura.iter() {
            match key {
                AbstractKey::Single(k) => {
                    information.write_with_format(row, col, k.symbol_or_name(), &centered_bold)?;
                    information.write(row, col + 1, desc)?;
                }
                _ => {
                    information.write_with_format(row, col, desc, &centered_bold)?;
                    information.write(row, col + 1, key.to_string())?;
                }
            }
            row += 1;
        }
        // for (name, key_def) in self.ksf.derived.iter() {
        //     information.write_with_format(row, col, name, &centered_bold)?;
        //     information.write(row, col + 1, key_def.to_string())?;
        //     row += 1;
        // }

        ////////////////////////////
        // Data Summary Worksheet //
        ////////////////////////////
        let summary = workbook.add_worksheet();
        summary.set_name("Data Summary")?;

        ///////////////
        // Frequency //
        ///////////////
        let frow = 1;
        summary.write_with_format(frow, 1, "Frequency Data", &bold)?;
        summary.write_with_format(frow + 2, 1, "Count", &bold)?;
        summary.write_with_format(frow + 3, 1, "RPM", &bold)?;
        let mut col = 2;
        let mins_active = self.active_time / 60.0;
        for (key, count) in self.frequency_data.iter().filter(|k| k.0.is_single()) {
            summary.write_with_format(frow + 1, col, key.to_string(), &centered_bold)?;
            summary.write_with_format(frow + 2, col, *count, &centered)?;
            summary.write_with_format(frow + 3, col, *count / mins_active, &one_decimal)?;
            col += 1;
        }
        // for (name, count) in self.derived_data.iter() {
        //     summary.write_with_format(frow + 1, col, name, &centered_bold)?;
        //     summary.write_with_format(frow + 2, col, *count, &centered)?;
        //     summary.write_with_format(
        //         frow + 3,
        //         col,
        //         (*count as f32) / mins_active,
        //         &one_decimal,
        //     )?;
        //     col += 1;
        // }

        //////////////
        // Duration //
        //////////////
        let d_row = 6;
        summary.write_with_format(d_row, 1, "Duration Data", &bold)?;
        summary.write_with_format(d_row + 2, 1, "Duration", &bold)?;
        summary.write_with_format(d_row + 3, 1, "Bouts", &bold)?;
        summary.write_with_format(d_row + 4, 1, "% of AT", &bold)?;

        let mut col = 2;
        let at = self.active_time;

        for (key, (count, duration)) in self.duration_data.iter().filter(|k| k.0.is_single()) {
            summary.write_with_format(d_row + 1, col, key.to_string(), &centered_bold)?;
            summary.write_with_format(d_row + 2, col, *duration, &one_decimal)?;
            summary.write_with_format(d_row + 3, col, *count, &centered)?;
            summary.write_with_format(d_row + 4, col, duration / at, &percentage)?;
            col += 1;
        }

        summary.write_with_format(d_row + 1, col, "AT", &centered_bold)?;
        summary.write_with_format(d_row + 2, col, at, &one_decimal)?;
        summary.write_with_format(d_row + 3, col, 1, &centered)?;
        summary.write_with_format(d_row + 4, col, 1.0, &percentage)?;

        Ok(workbook)
    }

    crate::to_and_from_json!(self, "SessionSummary");

    pub fn simulate_session_results(
        path: std::path::PathBuf,
        data: &ClientAndSessionInfo,
        session_number: u32,
        include_reli: bool,
        seed: u64,
    ) {
        use rand::{RngExt, make_rng, rngs::StdRng, seq::IndexedRandom};

        let client = &data.client;

        let mut session_data = SessionInfo::default();
        session_data.chosen_assessment = data.chosen_assessment_name().clone();
        session_data.chosen_condition = data.chosen_condition_name().clone();
        session_data.data_collection_type = crate::data::DataCollectionType::Primary;
        session_data.chosen_ksf_name = data.chosen_ksf_name().clone();
        session_data.therapist = String::from("THERAPIST");
        session_data.data_collector = String::from("DATA COLLECTOR");
        session_data.max_active_time = data.session.max_active_time;
        session_data.max_total_time = data.session.max_total_time;

        let ksf = data.chosen_ksf().unwrap();

        // Fixed seed for consitency across trials
        let mut seeded_rng: StdRng = StdRng::seed_from_u64(seed);
        // System seeded so all trials are different
        let mut rng1: StdRng = make_rng();
        let mut rng2: StdRng = make_rng();

        let mut fkeys = Vec::new();
        let mut f_rates = Vec::new();
        let (freq, dura) = ksf.freq_and_dura_keys();
        for key in freq {
            match key {
                AbstractKey::Single(k) => {
                    f_rates.push((*k, seeded_rng.random::<f32>()));
                    fkeys.push(*k);
                }
                _ => continue,
            }
        }
        // let mut duration: IndexMap<Key, (u32, f32)> = IndexMap::new();
        let mut dkeys = Vec::new();
        let mut d_rates = Vec::new();
        let mut d_keys_used = HashMap::new();
        for key in dura {
            match key {
                AbstractKey::Single(k) => {
                    d_rates.push((*k, seeded_rng.random::<f32>()));
                    dkeys.push(*k);
                }
                _ => continue,
            }
        }

        // Reciprocal of the average time between keypresses
        let lambda: f32 = 1.0 / ((rng1.random::<f32>() + 1.0) * 2.0);
        let mut key_press_rng: StdRng = make_rng();
        let mut next_press = rand_distr::Exp::new(lambda)
            .unwrap()
            .sample_iter(&mut key_press_rng);

        let mut timeline = Timeline::default();
        let mut session_time = 0.0;
        let max_session_time = 1000.0;
        timeline.push((Key::Tab, rounded_f32(session_time)));
        for _ in 0..270 {
            let gap = next_press.next().unwrap();
            if session_time + gap > max_session_time {
                break;
            }
            session_time = session_time + gap;

            let t = rounded_f32(session_time);
            if rng1.random_bool(0.7) {
                let k = f_rates.choose_weighted(&mut rng1, |item| item.1).unwrap().0;
                timeline.push((k, t));
            } else {
                let k = d_rates.choose_weighted(&mut rng1, |item| item.1).unwrap().0;
                timeline.push((k, t));
                if d_keys_used.remove(&k).is_none() {
                    d_keys_used.insert(k, t);
                }
                // Invert the rate at which the key appears so that high probability keys don't contantly go on and off
                d_rates.iter_mut().for_each(|(key, r)| {
                    if *key == k {
                        *r = 1.0 - *r;
                    }
                });
            };
        }

        timeline.push((Key::Escape, rounded_f32(session_time)));

        let prim = SessionSummary {
            session_start_time: date_time_string(&Local::now()),
            total_time: rounded_f32(session_time),
            pause_time: 0.0,
            active_time: rounded_f32(session_time),
            frequency_data: timeline.calculate_frequency_data(&ksf),
            duration_data: timeline.calculate_duration_data(&ksf),
            timeline: timeline.clone(),
            ksf: ksf.clone(),
            client_name: client.name.clone(),
            client_id: client.id.clone(),
            case_manager: client.case_manager.clone(),
            primary_therapist: client.primary_therapist.clone(),
            session_number: session_number,
            days_since_admission: client.days_since_admission().unwrap_or(-99999),
            location: client.location.clone(),
            notes: String::from("SIMULATED"),
            assessment: session_data.chosen_assessment.clone(),
            condition: session_data.chosen_condition.clone(),
            therapist: session_data.therapist.clone(),
            data_collector: session_data.data_collector.clone(),
            data_collection_type: session_data.data_collection_type.clone(),
        };

        prim.save_to_folder(path.clone())
            .expect("error saving simulated data");

        // Create reli data that is slightly different
        // Arbitrary 35% reli is created to simulate inconsistency
        if include_reli && rng1.random_bool(0.35) {
            session_data.data_collection_type = crate::data::DataCollectionType::Reliability;

            let mut error_val = rand_distr::Normal::new(0.0, 1.0)
                .unwrap()
                .sample_iter(&mut rng1);

            // Jitter the timing for the keypresses
            let max_time = timeline.total_time();
            for (_k, t) in timeline.iter_mut().skip(1) {
                *t += error_val.next().unwrap();
                if *t < 0.0 {
                    *t = 0.0;
                }
                if *t > max_time {
                    *t = max_time;
                }
            }

            // Introduce burst omissions that cover several seconds
            let mut lo = 7.0;
            loop {
                let step = 7.0 + (error_val.next().unwrap() * 2.0);
                let hi = lo + step;
                if hi >= timeline.total_time() {
                    break;
                }
                if rng2.random_bool(0.1) {
                    timeline = timeline
                        .iter()
                        .cloned()
                        .filter(|t| t.1 < lo || t.1 > hi)
                        .collect();
                }
                lo += step;
            }

            let reli = SessionSummary {
                session_start_time: date_time_string(&Local::now()),
                total_time: session_time,
                pause_time: 0.0,
                active_time: session_time,
                frequency_data: timeline.calculate_frequency_data(&ksf),
                duration_data: timeline.calculate_duration_data(&ksf),
                timeline: timeline.clone(),
                ksf: ksf.clone(),
                client_name: client.name.clone(),
                client_id: client.id.clone(),
                case_manager: client.case_manager.clone(),
                primary_therapist: client.primary_therapist.clone(),
                session_number: session_number,
                days_since_admission: client.days_since_admission().unwrap_or(i32::MIN),
                location: client.location.clone(),
                assessment: session_data.chosen_assessment.clone(),
                condition: session_data.chosen_condition.clone(),
                therapist: session_data.therapist.clone(),
                data_collector: session_data.data_collector.clone(),
                data_collection_type: session_data.data_collection_type.clone(),
                notes: String::from("SIMULATED"),
            };

            reli.save_to_folder(path)
                .expect("error saving simulated data");
        }
    }
}
