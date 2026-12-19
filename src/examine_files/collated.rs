use crate::{
    app::DataPro,
    data::{abstract_key::AbstractKey, Ksf, SessionSummary},
    quick_error,
    utils::{ui_elements::DataProUiElements, windows_error_dialog},
};
use anyhow::{anyhow, Context, Result};
use egui::{Key, RichText, Ui};
use egui_file_dialog::FileDialog;
use indexmap::IndexMap;
use itertools::Itertools;
use rust_xlsxwriter::{
    chart::{
        Chart, ChartBorder, ChartFormat, ChartLegendPosition, ChartLine, ChartMarker,
        ChartMarkerType, ChartSolidFill,
    },
    utility::column_number_to_name,
    workbook::Workbook,
    worksheet::Worksheet,
    Color, Format, FormatAlign, Formula,
};
use std::path::PathBuf;

// Pastel color palette
// const RED_ACCENT: Color = Color::RGB(0xF6C1C1);
const ORANGE_ACCENT: Color = Color::RGB(0xFFE2BE);
// const YELLOW_ACCENT: Color = Color::RGB(0xFFFDE2);
// const GREEN_ACCENT: Color = Color::RGB(0xE9F6D7);
const BLUE_ACCENT: Color = Color::RGB(0xC9E9EE);
// const PURPLE_ACCENT: Color = Color::RGB(0xD2CCF4);

const SECTION_ROW: u32 = 0;
const KEY_SYMBOL_ROW: u32 = 1;
const HEADING_NAME_ROW: u32 = 2;
const FIRST_DATA_ROW: u32 = 3;

fn info_heading(
    worksheet: &mut Worksheet,
    col: &mut u16,
    name: &str,
    format: &Format,
) -> Result<()> {
    worksheet.write_with_format(HEADING_NAME_ROW, *col, name, format)?;
    worksheet.set_column_format(*col, &Format::new().set_align(FormatAlign::Center))?;
    worksheet.set_column_width_pixels(*col, 70)?;
    *col += 1;
    Ok(())
}

fn data_heading(
    worksheet: &mut Worksheet,
    col: u16,
    key_desc: &str,
    key_symbol: &str,
    name_format: &Format,
    symbol_format: &Format,
    width: u32,
    num_format: &'static str,
) -> Result<()> {
    worksheet.write_with_format(KEY_SYMBOL_ROW, col, key_symbol, &symbol_format)?;
    worksheet.write_with_format(HEADING_NAME_ROW, col, key_desc, &name_format)?;
    worksheet.set_column_format(
        col,
        &Format::new()
            .set_num_format(num_format)
            .set_align(FormatAlign::Center),
    )?;
    worksheet.set_column_width_pixels(col, width)?;
    Ok(())
}

#[derive(Default)]
pub struct CollatePage {
    pub data: Vec<(SessionSummary, PathBuf)>,
    pub ksf: Option<Ksf>,
    // pub keys_selector: IndexMap<Key, bool>,
    pub select_file_dialog: FileDialog,
    pub select_path: PathBuf,
    pub save_file_dialog: FileDialog,
    pub save_path: PathBuf,
}

impl CollatePage {
    pub fn prepare(&mut self, select_path: PathBuf, save_new_path: PathBuf) {
        *self = Self::default();
        self.select_path = select_path.clone();
        self.select_file_dialog = FileDialog::new()
            .initial_directory(select_path.clone())
            .add_file_filter_extensions("json files", vec!["json"])
            .default_file_filter("json files");
        self.save_path = save_new_path.clone();
        self.save_file_dialog = FileDialog::new()
            .initial_directory(save_new_path.clone())
            .default_file_name("collated.xlsx");
    }

    pub fn collate_data(&mut self) -> Result<Workbook> {
        if self.data.is_empty() {
            return Err(anyhow!("no files selected"));
        }

        if self.ksf.is_none() {
            return Err(anyhow!("no KSF determined"));
        }

        if !self.data.iter().map(|(a, _)| &a.assessment).all_equal() {
            return Err(anyhow!(
                "all sessions must be for the same kind of assessment"
            ));
        }

        let first_item = self.data[0].0.clone();

        let ksf = &first_item.ksf;
        let key_descriptions = ksf.create_map();
        let mut key_columns: IndexMap<String, u16> = IndexMap::new();
        let normalized_offset = (ksf.freq.len() + ksf.dura.len() + 3) as u16;

        // Cell formatting to use
        let centered = Format::new().set_align(FormatAlign::Center);
        let centered_bold = centered.clone().set_bold();
        let color_f = centered_bold.clone().set_background_color(ORANGE_ACCENT);
        let color_d = centered_bold.clone().set_background_color(BLUE_ACCENT);
        let fully_centered_bold = centered_bold.clone().set_align(FormatAlign::VerticalCenter);
        let name_format = fully_centered_bold.clone().set_rotation(90);
        let name_format_f = name_format.clone().set_background_color(ORANGE_ACCENT);
        let name_format_d = name_format.clone().set_background_color(BLUE_ACCENT);

        // Create workbook and worksheet
        let mut workbook = Workbook::default();
        let data_page = workbook.add_worksheet();
        data_page.set_name("Data")?;
        data_page.set_tab_color(Color::Red);
        data_page.merge_range(
            0,
            0,
            1,
            2,
            &format!("Assessment: {}", first_item.assessment),
            &fully_centered_bold,
        )?;

        // Use and change these in order to maintain alignment as we go
        let mut col = 0;
        let mut row = FIRST_DATA_ROW;

        let last_data_row = (self.data.len() as u32 + FIRST_DATA_ROW) - 1;

        // Create the general information columns. Freeze the DOA and Session number panes along with the top rows.
        info_heading(data_page, &mut col, "DOA", &centered_bold)?;
        info_heading(data_page, &mut col, "Session", &centered_bold)?;
        info_heading(data_page, &mut col, "Condition", &centered_bold)?;
        data_page.set_freeze_panes(HEADING_NAME_ROW + 1, col)?;

        // Create the headings for the freq and dura keys
        let start_freq = col;
        for key in ksf.freq_keys() {
            match key {
                AbstractKey::Single(k) => {
                    data_heading(
                        data_page,
                        col,
                        key_descriptions
                            .get(key)
                            .expect("frequency key not found while creating heading"),
                        k.symbol_or_name(),
                        &name_format_f,
                        &color_f,
                        30,
                        "0",
                    )?;
                }
                AbstractKey::Sum(items) => todo!(),
                AbstractKey::During(key, key1) => todo!(),
                AbstractKey::NotDuring(key, key1) => todo!(),
            }
            key_columns.insert(key.to_string(), col);
            col += 1;
        }
        data_page.merge_range(
            SECTION_ROW,
            start_freq,
            SECTION_ROW,
            col - 1,
            "Frequency",
            &color_f,
        )?;
        let start_dura = col;
        for key in ksf.dura_keys() {
            match key {
                AbstractKey::Single(k) => {
                    data_heading(
                        data_page,
                        col,
                        key_descriptions
                            .get(key)
                            .expect("frequency key not found while creating heading"),
                        k.symbol_or_name(),
                        &name_format_f,
                        &color_f,
                        30,
                        "0",
                    )?;
                }
                _ => {
                                data_heading(
                data_page,
                col,
                "",
                key_descriptions
                            .get(key)
                            .expect("frequency key not found while creating heading"),
                &name_format_d,
                &color_d,
                50,
                "0.0",
            )?;
                }
            }
            key_columns.insert(key.to_string(), col);
            col += 1;
        }
        // Include Active Time headings
        for time in ["(Seconds)", "(Minutes)", "(Hours)"] {
            data_heading(
                data_page,
                col,
                time,
                "AT",
                &name_format_d,
                &color_d,
                50,
                "0.0",
            )?;
            key_columns.insert(time.to_string(), col);
            col += 1;
        }
        data_page.merge_range(
            SECTION_ROW,
            start_dura,
            SECTION_ROW,
            col - 1,
            "Duration",
            &color_d,
        )?;

        // Headings for the rate information
        let start_rate = col;
        let (freq, dura) = ksf.freq_and_dura_keys();
        for key in freq {
            data_heading(
                data_page,
                col,
                key_descriptions.get(key).unwrap(),
                "",
                &name_format_f,
                &color_f,
                40,
                "0.0",
            )?;
            col += 1;
        }
        data_page.merge_range(
            SECTION_ROW,
            start_rate,
            SECTION_ROW,
            col - 1,
            "Rate (Per Minute)",
            &color_f,
        )?;
        let start_pct_at = col;
        // Heading for Percent data
        for key in dura {
            data_heading(
                data_page,
                col,
                key_descriptions.get(key).unwrap(),
                "",
                &name_format_d,
                &color_d,
                50,
                "0.0%",
            )?;
            col += 1;
        }
        data_page.merge_range(
            SECTION_ROW,
            start_pct_at,
            SECTION_ROW,
            col - 1,
            "Percent of Session",
            &color_d,
        )?;

        // Populate the basic data
        for (result, buf) in self.data.iter() {
            col = 0;
            data_page.write(row, col, result.days_since_admission as f32)?;
            col += 1;
            data_page.write(row, col, result.session_number)?;
            col += 1;
            data_page.write(row, col, &result.condition)?;
            col += 1;

            let (freq, dura) = self.ksf.as_ref().unwrap().freq_and_dura_keys();
            for key in freq {
                if key_columns.contains_key(&key.to_string()) {
                    if !result.ksf.freq.iter().map(|(k, _)| k).contains(key) {
                        return Err(anyhow!(
                            "the frequency key {} is not in the KSF for file {}",
                            key,
                            buf.as_os_str().to_string_lossy()
                        ));
                    } else {
                        let count = *result.frequency_data.get(key).unwrap() as f32;
                        data_page.write(row, col, count)?;
                        col += 1;
                    }
                }
            }
            for key in dura {
                if key_columns.contains_key(&key.to_string()) {
                    if !result.ksf.dura.iter().map(|(k, _)| k).contains(key) {
                        return Err(anyhow!(
                            "the duration key {} is not in the KSF for file {}",
                            key,
                            buf.as_os_str().to_string_lossy()
                        ));
                    } else {
                        let time = result.duration_data.get(key).unwrap().1;
                        data_page.write(row, col, time)?;
                        col += 1;
                    }
                }
            }
            // Active time in seconds
            let at = result.active_time;
            data_page.write(row, col, at)?;
            col += 1;
            // Formula for AT in minutes. This makes extending manually much easier.
            data_page.write(
                row,
                col,
                Formula::new(format!(
                    "={}{}/60",
                    column_number_to_name(
                        *key_columns
                            .get("(Seconds)")
                            .expect("no (Seconds) key in key_columns")
                    ),
                    row + 1 // have to add one because excel numbers start at 1
                )),
            )?;
            col += 1;
            // Formula for AT in hours.
            data_page.write(
                row,
                col,
                Formula::new(format!(
                    "={}{}/3600",
                    column_number_to_name(
                        *key_columns
                            .get("(Seconds)")
                            .expect("no (Seconds) key in key_columns")
                    ),
                    row + 1 // have to add one because excel numbers start at 1
                )),
            )?;
            col += 1;

            // Populate the rate information
            let (freq, dura) = self.ksf.as_ref().unwrap().freq_and_dura_keys();
            for key in freq {
                if key_columns.contains_key(&key.to_string()) {
                    if !result.ksf.freq.iter().map(|(k, _)| k).contains(key) {
                        return Err(anyhow!(
                            "the frequency key {} is not in the KSF for file {}",
                            key,
                            buf.as_os_str().to_string_lossy()
                        ));
                    } else {
                        let rpm = Formula::new(format!(
                            "={}{}/{}{}",
                            column_number_to_name(*key_columns.get(&key.to_string()).unwrap()),
                            row + 1, // have to add one because excel numbers start at 1
                            column_number_to_name(
                                *key_columns
                                    .get("(Minutes)")
                                    .expect("no (Minutes) key in key_columns")
                            ),
                            row + 1
                        ));
                        data_page.write(row, col, rpm)?;
                        col += 1;
                    }
                }
            }
            for key in dura {
                if key_columns.contains_key(&key.to_string()) {
                    if !result.ksf.dura.iter().map(|(k, _)| k).contains(key) {
                        return Err(anyhow!(
                            "the duration key {} is not in the KSF for file {}",
                            key,
                            buf.as_os_str().to_string_lossy()
                        ));
                    } else {
                        let ratio = Formula::new(format!(
                            "={}{}/{}{}",
                            column_number_to_name(*key_columns.get(&key.to_string()).unwrap()),
                            row + 1, // have to add one because excel numbers start at 1
                            column_number_to_name(
                                *key_columns
                                    .get("(Seconds)")
                                    .expect("no (Seconds) key in key_columns")
                            ),
                            row + 1
                        ));
                        data_page.write(row, col, ratio)?;
                        col += 1;
                    }
                }
            }
            row += 1;
        }

        // if self.keys_selector.iter().filter(|(_, b)| **b).count() != 0 {
        //     let marker_types = [
        //         ChartMarkerType::Circle,
        //         ChartMarkerType::Square,
        //         ChartMarkerType::Triangle,
        //     ];
        //     let fill_colors = ["#FFFFFF", "#000000", "#808080"];
        //     let border_colors = ["#000000", "#000000", "#000000"];
        //     let marker_size = [7, 7, 8];

        //     let f_graph_keys: Vec<(&str, &String)> = self
        //         .keys_selector
        //         .iter()
        //         .filter(|(k, b)| **b && ksf.is_freq(k))
        //         .map(|(k, _)| {
        //             (
        //                 k.symbol_or_name(),
        //                 key_descriptions
        //                     .get(k)
        //                     .expect("key description missing while creating frequency graph"),
        //             )
        //         })
        //         .collect();

        //     // Frequency graph
        //     if !f_graph_keys.is_empty() {
        //         let fchart = workbook.add_chartsheet();
        //         fchart.set_name("Freq Graph")?;
        //         fchart.set_tab_color(ORANGE_ACCENT);

        //         let mut flines = Chart::new_line();
        //         flines
        //             .y_axis()
        //             .set_name("Rate (Per Minute)")
        //             .set_major_gridlines(false);
        //         flines.x_axis().set_name("Session Number");
        //         flines
        //             .legend()
        //             .set_overlay(true)
        //             .set_position(ChartLegendPosition::TopRight);
        //         for (i, (selected_key, desc)) in f_graph_keys.into_iter().enumerate() {
        //             if let Some(col) = key_columns.get(selected_key) {
        //                 let offset_col = col + normalized_offset;
        //                 flines
        //                     .add_series()
        //                     .set_name(desc)
        //                     .set_categories(("Data", FIRST_DATA_ROW, 1, 10000, 1))
        //                     .set_values((
        //                         "Data",
        //                         FIRST_DATA_ROW,
        //                         offset_col,
        //                         last_data_row,
        //                         offset_col,
        //                     ))
        //                     .set_format(
        //                         ChartFormat::new().set_line(
        //                             &ChartLine::new().set_color("#000000").set_width(1.5),
        //                         ),
        //                     )
        //                     .set_marker(
        //                         ChartMarker::new()
        //                             .set_type(marker_types[i % 3])
        //                             .set_size(marker_size[i % 3])
        //                             .set_format(
        //                                 ChartFormat::new()
        //                                     .set_solid_fill(
        //                                         ChartSolidFill::new()
        //                                             .set_color(fill_colors[(i / 3) % 3]),
        //                                     )
        //                                     .set_border(
        //                                         ChartBorder::new()
        //                                             .set_color(border_colors[(i / 3) % 3]),
        //                                     ),
        //                             ),
        //                     );
        //             }
        //         }
        //         flines.title().set_name("Frequency");
        //         fchart.insert_chart(0, 0, &flines)?;
        //     }

        //     let d_graph_keys: Vec<(&str, &String)> = self
        //         .keys_selector
        //         .iter()
        //         .filter(|(k, b)| **b && ksf.is_dura(k))
        //         .map(|(k, _)| {
        //             (
        //                 k.symbol_or_name(),
        //                 key_descriptions
        //                     .get(k)
        //                     .expect("key description missing while creating duration graph"),
        //             )
        //         })
        //         .collect();

        //     // Duration graph
        //     if !d_graph_keys.is_empty() {
        //         let dchart = workbook.add_chartsheet();
        //         dchart.set_name("Dura Graph")?;
        //         dchart.set_tab_color(BLUE_ACCENT);

        //         let mut dlines = Chart::new_line();
        //         dlines
        //             .y_axis()
        //             .set_min(0.0)
        //             .set_max(1.0)
        //             .set_num_format("0%")
        //             .set_name("Percent of Session")
        //             .set_major_gridlines(false);
        //         dlines.x_axis().set_name("Session Number");
        //         dlines
        //             .legend()
        //             .set_overlay(true)
        //             .set_position(ChartLegendPosition::TopRight);
        //         for (i, (selected_key, desc)) in d_graph_keys.into_iter().enumerate() {
        //             if let Some(col) = key_columns.get(selected_key) {
        //                 let offset_col = col + normalized_offset;
        //                 dlines
        //                     .add_series()
        //                     .set_name(desc)
        //                     .set_categories(("Data", FIRST_DATA_ROW, 1, 10000, 1))
        //                     .set_values((
        //                         "Data",
        //                         FIRST_DATA_ROW,
        //                         offset_col,
        //                         last_data_row,
        //                         offset_col,
        //                     ))
        //                     .set_format(
        //                         ChartFormat::new().set_line(
        //                             &ChartLine::new().set_color("#000000").set_width(1.5),
        //                         ),
        //                     )
        //                     .set_marker(
        //                         ChartMarker::new()
        //                             .set_type(marker_types[i % 3])
        //                             .set_size(marker_size[i % 3])
        //                             .set_format(
        //                                 ChartFormat::new()
        //                                     .set_solid_fill(
        //                                         ChartSolidFill::new()
        //                                             .set_color(fill_colors[(i / 3) % 3]),
        //                                     )
        //                                     .set_border(
        //                                         ChartBorder::new()
        //                                             .set_color(border_colors[(i / 3) % 3]),
        //                                     ),
        //                             ),
        //                     );
        //             }
        //         }
        //         dlines.title().set_name("Duration");
        //         dchart.insert_chart(0, 0, &dlines)?;
        //     }
        // }

        Ok(workbook)
    }

    pub fn file_dialog_controls(&mut self, ui: &mut Ui) {
        self.select_file_dialog.update(ui.ctx());
        self.save_file_dialog.update(ui.ctx());

        if let Some(pathbuf) = self.select_file_dialog.take_picked() {
            self.prepare(pathbuf, self.save_path.clone());
        }

        if let Some(pathbuf) = self.save_file_dialog.take_picked() {
            match self.collate_data() {
                Ok(mut wkbk) => {
                    quick_error!(wkbk
                        .save(pathbuf)
                        .context("error saving collated data file"))
                }
                Err(e) => windows_error_dialog(e),
            }
        }

        if let Some(pathbufs) = self.select_file_dialog.take_picked_multiple() {
            // Clear everything
            self.ksf = None;
            self.data.clear();
            // self.keys_selector.clear();

            // Load the selected files if possible
            for buf in pathbufs {
                match SessionSummary::from_json_file(buf.as_path()) {
                    Ok(data) => self.data.push((data, buf)),
                    Err(e) => windows_error_dialog(e),
                }
            }

            // If at least one file was loaded then set up everything the page needs.
            if let Some(first_item) = self.data.first() {
                // let ksf = &first_item.0.ksf;
                // for key in ksf.freq_keys() {
                //     self.keys_selector.insert(*key, false);
                // }
                // for key in ksf.dura_keys() {
                //     self.keys_selector.insert(*key, false);
                // }

                self.ksf = Some(first_item.0.ksf.clone());

                let assessment = &first_item.0.assessment;
                self.save_file_dialog = FileDialog::new()
                    .initial_directory(self.save_path.clone())
                    .default_file_name(&format!("{}_collated.xlsx", assessment));
            }
        }
    }
}

impl DataPro {
    pub fn view_collate_page(&mut self, ui: &mut Ui) {
        self.collate.file_dialog_controls(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Collate Files For");
            self.client_picker(ui);
            ui.add_space(15.0);

            ui.label(
                "Gather the data from multiple files into a single nicely formated Excel document. Values that have been selected will also be graphed.",
            );
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.client_loaded(), |ui| {
                    if ui.large_button("Select Files").clicked() {
                        self.collate.select_file_dialog.pick_multiple();
                    }                
                    ui.add_space(5.0);
                    if ui.large_button("Remove Reli").clicked() {
                        self.collate.data = self.collate.data.iter().filter(|(d,_)| d.is_primary() ).cloned().collect();
                    }
                    ui.add_space(5.0);
                    if ui.large_green_button("Collate Files").clicked() {
                        self.collate.save_file_dialog.save_file();
                    }    
                });


            });
            ui.add_space(5.0);

            ui.horizontal(|ui| {
                // ui.vertical(|ui| {
                //     ui.monospace("KSF");
                //     ui.group(|ui| {
                //         ui.horizontal(|ui| {
                //             ui.add_space(5.0);
                //             if let Some(ksf) = &self.collate.ksf {
                //                 let (freq, dura) = ksf.freq_and_dura();
                //                 ui.vertical(|ui| {
                //                     ui.strong("Frequency Keys");
                //                     ui.add_space(2.0);
                //                     for (key, desc) in freq {
                //                         if let Some(b) = self.collate.keys_selector.get_mut(key) {
                //                             ui.checkbox(
                //                                 b,
                //                                 RichText::from(format!(
                //                                     " {} {}",
                //                                     key.symbol_or_name(),
                //                                     desc
                //                                 ))
                //                                 .monospace(),
                //                             );
                //                         }
                //                     }
                //                 });
                //                 ui.add_space(10.0);
                //                 ui.separator();
                //                 ui.add_space(10.0);
                //                 ui.vertical(|ui| {
                //                     ui.strong("Duration Keys");
                //                     ui.add_space(2.0);
                //                     for (key, desc) in dura {
                //                         if let Some(b) = self.collate.keys_selector.get_mut(key) {
                //                             ui.checkbox(
                //                                 b,
                //                                 RichText::from(format!(
                //                                     " {} {}",
                //                                     key.symbol_or_name(),
                //                                     desc
                //                                 ))
                //                                 .monospace(),
                //                             );
                //                         }
                //                     }
                //                 });                                                    
                //                 ui.add_space(10.0);            
                //                 ui.separator();
                //                 ui.add_space(10.0);
                //                 ui.vertical(|ui| {
                //                     ui.strong("Derived Keys");
                //                     ui.add_space(2.0);
                //                     for (name, key_def) in ksf.derived.iter() {
                //                             ui.checkbox(
                //                                 &mut false,
                //                                 RichText::from(format!(
                //                                     " {} = {} IN PROGRESS",
                //                                    name,
                //                                 key_def
                //                                 ))
                //                                 .monospace(),
                //                             );
                                        
                //                     }
                //                 });
                //             } else {
                //                 ui.vertical(|ui| {
                //                     ui.strong("Frequency Keys");
                //                     ui.add_space(50.0);
                //                 });
                //                 ui.add_space(10.0);
                //                 ui.separator();
                //                 ui.add_space(10.0);
                //                 ui.vertical(|ui| {
                //                     ui.strong("Duration Keys");
                //                     ui.add_space(50.0);
                //                 });
                //             }
                //             ui.add_space(5.0);
                //         });
                //     });
                // });

                ui.ksf_display(self.collate.ksf.as_ref());

                ui.vertical(|ui| {
                    ui.monospace("Files");
                    ui.group(|ui| {
                        egui::ScrollArea::both()
                            .id_salt("scroller")
                            .max_width(300.0)
                            .show(ui, |ui| {
                                if self.collate.data.is_empty() {
                                    for _ in 0..4 {
                                        ui.monospace("                              ");
                                    }
                                } else {
                                    for (_, file_name) in self.collate.data.iter() {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(
                                                    file_name
                                                        .file_name()
                                                        .unwrap()
                                                        .to_string_lossy(),
                                                )
                                                .monospace(),
                                            )
                                            .extend(),
                                        );
                                    }
                                }
                            });
                    });
                })
            });

            ui.add_space(8.0);
        });
    }
}
