use crate::{
    app::DataPro, data::SessionSummary, quick_error, utils::{ui_elements::DataProUiElements, windows_error_dialog},
};

use anyhow::Context;
use egui_file_dialog::FileDialog;
use std::path::PathBuf;

const WIDE_COL_WIDTH: f32 = 90.0;
const NARROW_COL_WIDTH: f32 = 30.0;
const ROW_HEIGHT: f32 = 20.0;

#[derive(Default)]
pub struct VisualizeFile {
    pub file_dialog: FileDialog,
    pub select_path: PathBuf,
    pub summary: Option<SessionSummary>,
    pub changes_made: bool,
}

impl VisualizeFile {
    pub fn prepare(&mut self, select_path: PathBuf) {
        // Reset
        *self = Self::default();

        // Load the path information
        self.file_dialog = FileDialog::new().initial_directory(select_path.clone());
        self.select_path = select_path.clone();
        self.file_dialog = FileDialog::new()
            .initial_directory(select_path.clone())
            .add_file_filter_extensions("json files", vec!["json"])
            .default_file_filter("json files");
    }
}

impl DataPro {
    pub fn view_visualizer_page(&mut self, ui: &mut egui::Ui) {
        self.visualizer.file_dialog.update(ui.ctx());
        if let Some(pathbuf) = self.visualizer.file_dialog.take_picked() {
            match SessionSummary::from_json_file(&pathbuf) {
                Ok(summary) => self.visualizer.summary = Some(summary),
                Err(e) => {
                    windows_error_dialog(e);
                    self.visualizer.summary = None
                }
            }
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("View a File For");
            self.client_picker(ui);
            ui.add_space(15.0);

            ui.label("View the raw data from a RustDataPro JSON file. These files can also be opened in Notepad or in a JSON reader.");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.large_button("Select File").clicked() {
                    self.visualizer.file_dialog.pick_file();
                };
                ui.add_enabled_ui(self.visualizer.summary.is_some(), |ui| {
                    if ui.large_button("Create Excel Summary").clicked() {
                        if let Some(summary) = &self.visualizer.summary {
                            match summary.to_xlsx() {
                                Ok(mut xlsx) => {
                                    let name = format!("{}.xlsx",summary.file_name_stem());
                                    let mut path = self.visualizer.select_path.clone();
                                    path.pop();
                                    path.push(name);
                                    quick_error!(xlsx.save(path).context("unable to save xlsx file"));
                                },
                                Err(e) => windows_error_dialog(e),
                            };
                        } else {
                            windows_error_dialog(anyhow::anyhow!("no file selected"));
                        }
                    };
                });

            });

            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .id_salt("summary_scroller")
                .max_width(500.0)
                .show(ui, |ui| {
                    ui.label("                                                                                                                        ");
                    if let Some(summary) = &self.visualizer.summary {
                        ui.collapsing("Client", |ui| {
                            egui::Grid::new("client_grid")
                                .min_col_width(WIDE_COL_WIDTH)
                                .min_row_height(ROW_HEIGHT)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label("ID");
                                    ui.monospace(&summary.client_id);
                                    ui.end_row();

                                    ui.label("Name");
                                    ui.monospace(&summary.client_name);
                                    ui.end_row();
                                });
                        }); 
                        
                        ui.collapsing("Staff", |ui| {
                            egui::Grid::new("staff_grid")
                                .min_col_width(WIDE_COL_WIDTH)
                                .min_row_height(ROW_HEIGHT)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label("Case Manager");
                                    ui.monospace(&summary.case_manager);
                                    ui.end_row();

                                    ui.label("Primary\n  Therapist");
                                    ui.monospace(&summary.primary_therapist);
                                    ui.end_row();

                                    ui.label("Session\n  Therapist");
                                    ui.monospace(&summary.therapist);
                                    ui.end_row();
                                    
                                    ui.label("Data Collector");
                                    ui.monospace(&summary.data_collector);
                                    ui.end_row();
                                });
                        });

                        ui.collapsing("Notes", |ui| {
                            ui.monospace(&summary.notes);
                        }); 

                        ui.collapsing("Session", |ui| {
                            egui::Grid::new("session_grid")
                                .min_col_width(WIDE_COL_WIDTH)
                                .min_row_height(ROW_HEIGHT)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label("Start Time");
                                    ui.monospace(&summary.session_start_time);
                                    ui.end_row();

                                    ui.label("DOA");
                                    ui.monospace(&summary.days_since_admission.to_string());
                                    ui.end_row();

                                    ui.label("Number");
                                    ui.monospace(&summary.session_number.to_string());
                                    ui.end_row();

                                    ui.label("Assessment");
                                    ui.monospace(&summary.assessment);
                                    ui.end_row();

                                    ui.label("Condition");
                                    ui.monospace(&summary.condition);
                                    ui.end_row();
                                    
                                    ui.label("Data Type");
                                    ui.monospace(&summary.data_collection_type.to_string());
                                    ui.end_row();

                                    ui.label("Location");
                                    ui.monospace(&summary.location);
                                    ui.end_row();

                                    ui.label("Total Time");
                                    ui.monospace(format!("{:.1}",summary.total_time));
                                    ui.end_row();

                                    ui.label("Active Time");
                                    ui.monospace(format!("{:.1}",summary.active_time));
                                    ui.end_row();

                                    ui.label("Paused Time");
                                    ui.monospace(format!("{:.1}",summary.pause_time));
                                    ui.end_row();
                                });
                        });                       

                        ui.collapsing("Data Summary", |ui| {
                            ui.heading("Frequency");
                            egui::Grid::new("freq_grid")
                                .min_col_width(NARROW_COL_WIDTH)
                                .min_row_height(ROW_HEIGHT)                                            
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.strong("Key");
                                    ui.strong("Count");
                                    ui.end_row();
                                    for (k,c) in summary.frequency_data.iter() {
                                        ui.monospace(k.to_string());
                                        ui.monospace(c.to_string());
                                        ui.end_row();
                                    }                                            
                            });
                            ui.heading("Duration");
                            egui::Grid::new("dura_grid")
                                .min_col_width(NARROW_COL_WIDTH)
                                .min_row_height(ROW_HEIGHT)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.strong("Key");
                                    ui.strong("Bouts");
                                    ui.strong("Duration");
                                    ui.end_row();
                                    for (k, (c,d)) in summary.duration_data.iter() {
                                        ui.monospace(k.to_string());
                                        ui.monospace(c.to_string());
                                        ui.monospace(format!("{:.1}",d));
                                        ui.end_row();
                                    }
                            });

                        });

                        ui.collapsing("KSF", |ui| {
                            ui.monospace(&summary.ksf.pretty_print_all());
                        }); 

                        ui.collapsing("Timeline", |ui| {
                            egui::Grid::new("timeline_grid")
                                .min_col_width(NARROW_COL_WIDTH)
                                .min_row_height(5.0)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.strong("Key");
                                    ui.strong("Time");
                                    ui.end_row();
                                    for (k,t) in summary.timeline.iter() {
                                        ui.monospace(k.symbol_or_name());
                                        ui.monospace(format!("{:.1}",t));
                                        ui.end_row();
                                    }                                            
                            });
                        }); 

                        ui.add_space(32.0);
                    } else {
                        ui.heading("No File Selected");
                    } 
                                    
                });

            ui.add_space(32.0);
        });
    }
}
