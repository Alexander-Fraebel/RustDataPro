use crate::{
    app::DataPro,
    data::{IoaData, IoaDataMap, Ksf, SessionSummary, abstract_key::AbstractKey},
    examine_files::ioa::{
        calculations::{
            exact_interval_agreement, nonoccurrence_interval_agreement,
            occurrence_interval_agreement, overlap_of_durations, partial_interval_agreement,
            ratio_agreement, total_interval_agreement,
        },
        excel_output::save_excel_workbook,
        quick_file_name,
    },
    utils::{
        are_you_sure_dialog, text_colors::red_text, time_stamp, ui_elements::DataProUiElements,
        windows_error_dialog,
    },
};
use anyhow::{Context, Result};
use egui::{Color32, RichText, Ui};
use egui_file_dialog::FileDialog;
use std::path::{Path, PathBuf};

pub struct IoaPage {
    pub ioa_finished: bool,
    pub interval_size: f32,
    pub none_val: f32,
    pub select_file_dialog: FileDialog,
    pub select_path: PathBuf,
    pub data: IoaDataMap,
    pub deleted_row: Option<u32>,
    pub assessment: String,
}

impl Default for IoaPage {
    fn default() -> Self {
        Self {
            ioa_finished: false,
            interval_size: 60.0,
            none_val: 1.0,
            select_file_dialog: FileDialog::new(),
            select_path: PathBuf::default(),
            data: IoaDataMap::default(),
            deleted_row: None,
            assessment: String::new(),
        }
    }
}

impl IoaPage {
    pub fn prepare(&mut self, select_path: PathBuf) {
        *self = Self::default();
        self.select_path = select_path.clone();
        self.select_file_dialog = FileDialog::new()
            .initial_directory(select_path.clone())
            .add_file_filter_extensions("json files", vec!["json"])
            .default_file_filter("json files");
    }

    fn interval_ioa(&mut self, sum_data: &mut IoaData) -> Result<()> {
        for (p, r, data) in self.data.iter_paired_summaries() {
            let max_time = if p.total_time >= r.total_time {
                p.total_time
            } else {
                r.total_time
            };
            let (freq, dura) = p.ksf.freq_and_dura_keys();
            for key in freq
                .filter_map(|k| match k {
                    AbstractKey::Single(key) => Some(key),
                    _ => None,
                })
                .chain(dura.filter_map(|k| match k {
                    AbstractKey::Single(key) => Some(key),
                    _ => None,
                }))
            {
                // 10 Second Interval-by-Interval IOA
                let i = exact_interval_agreement(
                    max_time,
                    self.interval_size,
                    key,
                    &p.timeline,
                    &r.timeline,
                )
                .unwrap_or(self.none_val);
                sum_data[&AbstractKey::Single(*key)].exact += i;
                data.entry(AbstractKey::Single(*key)).or_default().exact = i;

                let i = partial_interval_agreement(
                    max_time,
                    self.interval_size,
                    key,
                    &p.timeline,
                    &r.timeline,
                )
                .unwrap_or(self.none_val);
                sum_data[&AbstractKey::Single(*key)].partial += i;
                data.entry(AbstractKey::Single(*key)).or_default().partial = i;

                let i = total_interval_agreement(
                    max_time,
                    self.interval_size,
                    key,
                    &p.timeline,
                    &r.timeline,
                )
                .unwrap_or(self.none_val);
                sum_data[&AbstractKey::Single(*key)].total += i;
                data.entry(AbstractKey::Single(*key)).or_default().total = i;

                let i = occurrence_interval_agreement(
                    max_time,
                    self.interval_size,
                    key,
                    &p.timeline,
                    &r.timeline,
                )
                .unwrap_or(self.none_val);
                sum_data[&AbstractKey::Single(*key)].occurrence += i;
                data.entry(AbstractKey::Single(*key))
                    .or_default()
                    .occurrence = i;

                let i = nonoccurrence_interval_agreement(
                    max_time,
                    self.interval_size,
                    key,
                    &p.timeline,
                    &r.timeline,
                )
                .unwrap_or(self.none_val);
                sum_data[&AbstractKey::Single(*key)].nonoccurrence += i;
                data.entry(AbstractKey::Single(*key))
                    .or_default()
                    .nonoccurrence = i;
            }
        }
        Ok(())
    }

    fn frequency_ioa(&mut self, ioa_data: &mut IoaData) -> Result<()> {
        for (p, r, data) in self.data.iter_paired_summaries() {
            for (key, _desc) in p.ksf.freq.iter().filter(|(k, _)| k.is_single()) {
                // Total Count IOA
                let primary_count = *p
                    .frequency_data
                    .get(key)
                    .context("missing primary duration")?;
                let reli_count = *r.frequency_data.get(key).context("missing reli duration")?;
                let ratio = ratio_agreement(primary_count, reli_count).unwrap_or(self.none_val);
                ioa_data[key].total_count += ratio;
                data[key].total_count = ratio;

                // Set NAN for the duration
                ioa_data[key].total_duration += f32::NAN;
                data[key].total_duration = f32::NAN;

                // Set NAN for the overlap duration
                ioa_data[key].overlap_durations += f32::NAN;
                data[key].overlap_durations = f32::NAN;
            }
        }
        Ok(())
    }

    fn duration_ioa(&mut self, ioa_data: &mut IoaData) -> Result<()> {
        for (p, r, data) in self.data.iter_paired_summaries() {
            for (key, _desc) in p.ksf.dura.iter().filter(|(k, _)| k.is_single()) {
                // Total Duration IOA
                let primary_dur = p
                    .duration_data
                    .get(key)
                    .context("missing primary duration")?
                    .1;
                let reli_dur = r.duration_data.get(key).context("missing reli duration")?.1;
                let ratio = ratio_agreement(primary_dur, reli_dur).unwrap_or(self.none_val);
                ioa_data[key].total_duration += ratio;
                data[key].total_duration = ratio;

                // Total Count IOA (onset and offset of duration keys)
                let primary_count = p
                    .duration_data
                    .get(key)
                    .context("missing primary duration")?
                    .0;
                let reli_count = r.duration_data.get(key).context("missing reli duration")?.0;
                let ratio = ratio_agreement(primary_count, reli_count).unwrap_or(self.none_val);
                ioa_data[key].total_count += ratio;
                data[key].total_count = ratio;
            }
            for key in p.ksf.dura.iter().filter_map({
                |(k, _)| match k {
                    AbstractKey::Single(k) => Some(k),
                    _ => None,
                }
            }) {
                // Overlap Duration IOA (ideal measure of duration agreement)
                let overlap = overlap_of_durations(key, &p.timeline, &r.timeline);
                ioa_data[&AbstractKey::Single(*key)].overlap_durations += overlap;
                data[&AbstractKey::Single(*key)].overlap_durations = overlap;
            }
        }
        Ok(())
    }

    pub fn calculate_ioa(&mut self, ioa_directory: &PathBuf) -> Result<()> {
        // Determine the KSF to use based on the history of KSFs presented.
        let mut merged_ksf = Ksf::default();
        for (p, _, _) in self.data.iter_paired_summaries() {
            merged_ksf.merge(&p.ksf)
        }

        let mut sum_data = IoaData::from_ksf(&merged_ksf);

        self.interval_ioa(&mut sum_data)?;
        self.frequency_ioa(&mut sum_data)?;
        self.duration_ioa(&mut sum_data)?;
        sum_data.divide(self.data.num_primary_reli_pairs() as f32);

        let path = Path::new(ioa_directory)
            .join(format!("reliability_{}_{}", self.assessment, time_stamp()))
            .to_string_lossy()
            .to_string();

        save_excel_workbook(
            &sum_data,
            &path,
            &merged_ksf,
            &self.data,
            self.interval_size,
        )?;

        Ok(())
    }
}

impl DataPro {
    pub fn save_new_ioa_data(&mut self) -> Result<()> {
        let path = self.path_to_ioa_data_dir();
        let ioa_page = &mut self.ioa_page;
        if !ioa_page.ioa_finished {
            ioa_page.calculate_ioa(&path)?;
            ioa_page.ioa_finished = true;
            Ok(())
        } else {
            Err(anyhow::anyhow!("IoaData already saved"))
        }
    }

    pub fn view_ioa(&mut self, ui: &mut Ui) {
        self.ioa_page.select_file_dialog.update(ui.ctx());
        if let Some(pathbuf) = self.ioa_page.select_file_dialog.take_picked() {
            self.ioa_page.prepare(pathbuf);
        }

        if let Some(bufs) = self.ioa_page.select_file_dialog.take_picked_multiple() {
            self.ioa_page.prepare(self.path_to_session_records_dir());
            // Simultaneously parse and filter the input files.
            for buf in bufs {
                match SessionSummary::from_json_file(buf.as_path()) {
                    Ok(results) => {
                        self.ioa_page.assessment = results.assessment.clone();
                        crate::quick_error!(self.ioa_page.data.insert_summary(results, buf));
                    }
                    Err(e) => windows_error_dialog(e),
                }
            }
            // Detect any gaps in the data and insert them as (None, None)
            // This is needed for aligning information later
            if !self.ioa_page.data.is_empty() {
                let first = *self.ioa_page.data.first_key_value().unwrap().0;
                let last = *self.ioa_page.data.last_key_value().unwrap().0;
                for i in first..last {
                    self.ioa_page
                        .data
                        .entry(i)
                        .or_insert((None, None, IoaData::default()));
                }
            }
        }

        if let Some(idx) = self.ioa_page.deleted_row {
            *self
                .ioa_page
                .data
                .get_mut(&idx)
                .expect("tried to deleted non-existent row") = (None, None, IoaData::default());
            self.ioa_page.deleted_row = None;
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Calculate IOA for");
            self.client_picker(ui);
            ui.add_space(15.0);

            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.client_loaded(), |ui| {
                    if ui.large_button("Select Data").clicked() {
                        self.ioa_page.select_file_dialog.pick_multiple();
                    }
                    ui.add_space(5.0);
                    if ui.large_green_button("Calculate IOA").clicked() {
                        self.save_new_ioa_data()
                            .unwrap_or_else(|e| windows_error_dialog(e))
                    }
                });
            });
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.add_space(5.0);
                ui.label("Interval Size");
                ui.add(
                    egui::DragValue::new(&mut self.ioa_page.interval_size)
                        .speed(1.0)
                        .suffix("  secs")
                        .range(1.0..=600.0),
                )
            });
            ui.add_space(5.0);

            ui.group(|ui| {
                egui::containers::ScrollArea::vertical()
                    .content_margin(15.0)
                    .min_scrolled_height(250.0)
                    .max_height(250.0)
                    .id_salt("prim_info_area")
                    .show(ui, |ui| {
                        egui::Grid::new("compare_prim_and_reli_grid")
                            .min_col_width(40.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new("Primary Files").monospace().underline());
                                ui.label("");
                                ui.label(
                                    RichText::new("Reliability Files").monospace().underline(),
                                );
                                ui.monospace("");
                                ui.end_row();
                                for (idx, (p, r, _)) in self.ioa_page.data.iter() {
                                    match (p, r) {
                                        (None, None) => {
                                            ui.monospace(red_text("---Missing---"));
                                            ui.monospace("");
                                            ui.monospace("---");
                                            ui.monospace("");
                                        }
                                        (None, Some((_, path))) => {
                                            ui.monospace(red_text("---Missing---"));
                                            ui.monospace("");
                                            ui.monospace(quick_file_name(&path));
                                            ui.monospace("");
                                        }
                                        (Some((_, path)), None) => {
                                            ui.monospace(quick_file_name(&path));
                                            ui.monospace("");
                                            ui.monospace("---");
                                            ui.monospace("");
                                        }
                                        (Some((p_res, p_path)), Some((r_res, r_path))) => {
                                            let p_name = quick_file_name(&p_path);
                                            let r_name = quick_file_name(&r_path);

                                            match p_res.complement_of(&r_res) {
                                                Ok(_) => {
                                                    ui.monospace(p_name);
                                                    ui.monospace("");
                                                    ui.monospace(r_name);
                                                    ui.monospace("");
                                                }
                                                Err(e) => {
                                                    ui.monospace(red_text(p_name));
                                                    ui.monospace("");
                                                    ui.monospace(red_text(r_name));
                                                    ui.monospace(e.to_string());
                                                }
                                            }
                                        }
                                    }
                                    if ui.small_button("remove").clicked() {
                                        if are_you_sure_dialog(
                                            "remove both of these files from consideration?",
                                        ) {
                                            self.ioa_page.deleted_row = Some(*idx)
                                        }
                                    };
                                    ui.end_row();
                                }
                            });
                    });
            });
            ui.add_space(20.0);

            if self.ioa_page.ioa_finished {
                ui.monospace(
                    RichText::new("IOA Calculated and Saved!")
                        .heading()
                        .color(Color32::GREEN),
                );
            }
        });
    }
}
