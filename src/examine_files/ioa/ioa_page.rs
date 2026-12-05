use crate::{
    app::DataPro,
    data::{DataCollectionType, IoaData, Ksf, SessionSummary},
    examine_files::ioa::{
        calculations::{
            exact_interval_agreement, nonoccurence_interval_agreement,
            occurence_interval_agreement, partial_interval_agreement, ratio_agreement,
            total_interval_agreement,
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
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write},
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct IoaDataMap(
    BTreeMap<
        u32,
        (
            Option<(SessionSummary, PathBuf)>,
            Option<(SessionSummary, PathBuf)>,
        ),
    >,
);

impl Deref for IoaDataMap {
    type Target = BTreeMap<
        u32,
        (
            Option<(SessionSummary, PathBuf)>,
            Option<(SessionSummary, PathBuf)>,
        ),
    >;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for IoaDataMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl IoaDataMap {
    fn insert(&mut self, results: SessionSummary, buf: PathBuf) -> Result<()> {
        match results.data_collection_type {
            DataCollectionType::Primary => {
                self.entry(results.session_number)
                    .and_modify(|e| e.0 = Some((results.clone(), buf.clone())))
                    .or_insert((Some((results.clone(), buf.clone())), None));
            }
            DataCollectionType::Reliability => {
                self.entry(results.session_number)
                    .and_modify(|e| e.1 = Some((results.clone(), buf.clone())))
                    .or_insert((None, Some((results.clone(), buf.clone()))));
            }
        }
        Ok(())
    }

    pub fn iter_summaries(
        &self,
    ) -> impl Iterator<Item = (u32, Option<SessionSummary>, Option<SessionSummary>)> {
        self.iter()
            .map(|(n, (p, r))| (*n, p.clone().map(|x| x.0), r.clone().map(|x| x.0)))
    }

    pub fn num_primary_files(&self) -> usize {
        let mut ctr = 0;
        for i in self.iter() {
            if i.1.0.is_some() {
                ctr += 1;
            }
        }
        ctr
    }

    // pub fn validated(
    //     &self,
    // ) -> Result<Vec<(&(SessionSummary, PathBuf), &(SessionSummary, PathBuf))>> {
    //     if self.is_empty() {
    //         return Err(anyhow::anyhow!("no files have been selected"));
    //     }

    //     let mut out = Vec::new();

    //     for (n, (prim, reli)) in self.0.iter() {
    //         let p = prim
    //             .as_ref()
    //             .context(format!("no primary data for S{n:>03}"))?;
    //         let r = reli
    //             .as_ref()
    //             .context(format!("no reliability data for S{n:>03}"))?;

    //         out.push((p, r));
    //     }

    //     let ksf = &out[0].0.0.ksf;
    //     let client_id = &out[0].0.0.client_id;
    //     for ((p, _), (r, _)) in out.iter() {
    //         if &p.ksf != ksf {
    //             return Err(anyhow::anyhow!(
    //                 "the KSF for the primary file for S{:>03} does not match the KSF for the first file\nall files must have the same KSF",
    //                 p.session_number
    //             ));
    //         }
    //         if &r.ksf != ksf {
    //             return Err(anyhow::anyhow!(
    //                 "the KSF for the reliability file for S{:>03} does not match the KSF for the first file\nall files must have the same KSF",
    //                 r.session_number
    //             ));
    //         }
    //         if &p.client_id != client_id {
    //             return Err(anyhow::anyhow!(
    //                 "the Client ID for the primary file for S{:>03} does not match the Client ID for the first file\nall files must have the same Client ID",
    //                 p.session_number
    //             ));
    //         }
    //         if &r.client_id != client_id {
    //             return Err(anyhow::anyhow!(
    //                 "the Client ID for the reliability file for S{:>03} does not match the Client ID for the first file\nall files must have the same Client ID",
    //                 r.session_number
    //             ));
    //         }
    //     }

    //     Ok(out)
    // }
}

pub struct IoaPage {
    pub ioa_finished: bool,
    pub none_val: f32,
    pub select_file_dialog: FileDialog,
    pub select_path: PathBuf,
    pub save_file_dialog: FileDialog,
    pub save_path: PathBuf,
    pub data: IoaDataMap,
    pub deleted_row: Option<u32>,
}

impl Default for IoaPage {
    fn default() -> Self {
        Self {
            ioa_finished: false,
            none_val: f32::NAN,
            select_file_dialog: FileDialog::new(),
            select_path: PathBuf::default(),
            save_file_dialog: FileDialog::new(),
            save_path: PathBuf::default(),
            data: IoaDataMap::default(),
            deleted_row: None,
        }
    }
}

impl IoaPage {
    pub fn prepare(&mut self, select_path: PathBuf, save_new_path: PathBuf) {
        *self = Self::default();
        self.select_path = select_path.clone();
        self.select_file_dialog = FileDialog::new()
            .initial_directory(select_path.clone())
            .add_file_filter_extensions("json files", vec!["json"])
            .default_file_filter("json files");
        self.save_path = save_new_path.clone();
        self.save_file_dialog = FileDialog::new().initial_directory(save_new_path.clone());
    }

    fn interval_ioa<T>(&self, ioa_data: &mut IoaData, simplified: T) -> Result<()>
    where
        T: Iterator<Item = (u32, Option<SessionSummary>, Option<SessionSummary>)>,
    {
        for (_, prim, reli) in simplified {
            if let Some(p) = prim {
                if let Some(r) = reli {
                    let max_time = if p.total_time >= r.total_time {
                        p.total_time
                    } else {
                        r.total_time
                    };
                    let (freq, dura) = p.ksf.freq_and_dura_keys();
                    for key in freq.chain(dura) {
                        // 10 Second Interval-by-Interval IOA
                        let i10 = exact_interval_agreement(
                            max_time,
                            10.0,
                            *key,
                            &p.timeline,
                            &r.timeline,
                        )
                        .unwrap_or(self.none_val);
                        ioa_data.interval[key].exact += i10;

                        let i10 = partial_interval_agreement(
                            max_time,
                            10.0,
                            *key,
                            &p.timeline,
                            &r.timeline,
                        )
                        .unwrap_or(self.none_val);
                        ioa_data.interval[key].partial += i10;

                        let i10 = total_interval_agreement(
                            max_time,
                            10.0,
                            *key,
                            &p.timeline,
                            &r.timeline,
                        )
                        .unwrap_or(self.none_val);
                        ioa_data.interval[key].total += i10;

                        let i10 = occurence_interval_agreement(
                            max_time,
                            10.0,
                            *key,
                            &p.timeline,
                            &r.timeline,
                        )
                        .unwrap_or(self.none_val);
                        ioa_data.interval[key].occurence += i10;

                        let i10 = nonoccurence_interval_agreement(
                            max_time,
                            10.0,
                            *key,
                            &p.timeline,
                            &r.timeline,
                        )
                        .unwrap_or(self.none_val);
                        ioa_data.interval[key].nonoccurence += i10;
                    }
                }
            }
        }
        Ok(())
    }

    fn frequency_ioa(
        &self,
        ioa_data: &mut IoaData,
        simplified: &Vec<(&(SessionSummary, PathBuf), &(SessionSummary, PathBuf))>,
    ) -> Result<()> {
        for ((p, _), (r, _)) in simplified {
            for (key, _desc) in p.ksf.freq.iter() {
                // Total Count IOA
                let primary_count =
                    *p.frequency_data
                        .get(key)
                        .context("missing primary duration")? as f32; // conversion of u32 to f32 is valid so long as count is below about 16 million, so it is not checked
                let reli_count =
                    *r.frequency_data.get(key).context("missing reli duration")? as f32;
                ioa_data.total_count[key] +=
                    ratio_agreement(primary_count, reli_count).unwrap_or(self.none_val);
            }
        }
        Ok(())
    }

    fn duration_ioa(
        &self,
        ioa_data: &mut IoaData,
        simplified: &Vec<(&(SessionSummary, PathBuf), &(SessionSummary, PathBuf))>,
    ) -> Result<()> {
        for ((p, _), (r, _)) in simplified {
            for (key, _desc) in p.ksf.dura.iter() {
                // Total Duration IOA
                let primary_dur = p
                    .duration_data
                    .get(key)
                    .context("missing primary duration")?
                    .1;
                let reli_dur = r.duration_data.get(key).context("missing reli duration")?.1;
                ioa_data.total_duration[key] +=
                    ratio_agreement(primary_dur, reli_dur).unwrap_or(self.none_val);

                // Total Count IOA (onset and offset of duration keys)
                let primary_count = p
                    .duration_data
                    .get(key)
                    .context("missing primary duration")?
                    .0 as f32;
                let reli_count =
                    r.duration_data.get(key).context("missing reli duration")?.0 as f32;
                ioa_data.total_count[key] +=
                    ratio_agreement(primary_count, reli_count).unwrap_or(self.none_val);
            }
        }
        Ok(())
    }

    pub fn calculate_ioa(&mut self, ioa_directory: &PathBuf) -> Result<()> {
        // Determine the KSF to use based on the history of KSFs presented.
        let mut merged_ksf = Ksf::default();
        for (_, entry, _) in self.data.iter_summaries() {
            if let Some(summary) = entry {
                merged_ksf.merge(&summary.ksf)
            }
        }

        let mut ioa_data = IoaData::from_ksf(&merged_ksf);

        self.interval_ioa(&mut ioa_data, self.data.iter_summaries())?;
        // self.frequency_ioa(&mut ioa_data, &simplified)?;
        // self.duration_ioa(&mut ioa_data, &simplified)?;
        ioa_data.normalize(self.data.num_primary_files() as f32)?;

        let path = Path::new(ioa_directory)
            .join(format!("reliability_{}", time_stamp()))
            .to_string_lossy()
            .to_string();

        save_excel_workbook(&ioa_data, &path, &merged_ksf, &self.data)?;

        let mut writer = BufWriter::new(File::create(&format!("{}.txt", path))?);
        writer.write_all(ioa_data.to_json()?.as_bytes())?;
        writer.flush()?;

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
            self.ioa_page
                .prepare(pathbuf, self.ioa_page.save_path.clone());
        }

        self.ioa_page.save_file_dialog.update(ui.ctx());
        if let Some(pathbuf) = self.ioa_page.save_file_dialog.take_picked() {
            self.ioa_page
                .prepare(self.ioa_page.select_path.clone(), pathbuf);
        }
        if let Some(bufs) = self.ioa_page.select_file_dialog.take_picked_multiple() {
            self.ioa_page.prepare(
                self.path_to_session_records_dir(),
                self.path_to_ioa_data_dir(),
            );
            // Simultaneously parse and filter the input files.
            for buf in bufs {
                match SessionSummary::from_json_file(buf.as_path()) {
                    Ok(results) => {
                        crate::quick_error!(self.ioa_page.data.insert(results, buf))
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
                    self.ioa_page.data.entry(i).or_insert((None, None));
                }
            }
        }

        if let Some(idx) = self.ioa_page.deleted_row {
            self.ioa_page.data.remove(&idx);
            self.ioa_page.deleted_row = None;
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Calculate IOA for");
            self.client_picker(ui);
            ui.add_space(15.0);

            ui.horizontal(|ui| {
                if ui.large_button("Select Data").clicked() {
                    self.ioa_page.select_file_dialog.pick_multiple();
                }
                ui.add_space(5.0);
                if ui.large_green_button("Calculate IOA").clicked() {
                    self.save_new_ioa_data()
                        .unwrap_or_else(|e| windows_error_dialog(e))
                }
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
                                for (idx, (p, r)) in self.ioa_page.data.0.iter() {
                                    match (p, r) {
                                        (None, None) => {
                                            ui.monospace(red_text("---Missing---"));
                                            ui.monospace("");
                                            ui.monospace(red_text("---Missing---"));
                                            ui.monospace("");
                                        }
                                        (None, Some((_, path))) => {
                                            ui.monospace(red_text("---No Primary File---"));
                                            ui.monospace("");
                                            ui.monospace(quick_file_name(&path));
                                            ui.monospace("");
                                        }
                                        (Some((_, path)), None) => {
                                            ui.monospace(quick_file_name(&path));
                                            ui.monospace("");
                                            ui.monospace("---No Reliability File---");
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
