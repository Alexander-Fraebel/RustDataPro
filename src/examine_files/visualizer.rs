use crate::{
    app::DataPro,
    data::SessionSummary,
    utils::{ui_elements::DataProUiElements, windows_error_dialog},
};

use egui_file_dialog::FileDialog;
use std::path::PathBuf;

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

            ui.label("View the data from a RustDataPro JSON file. These files can also be opened in Notepad.");
            ui.add_space(8.0);

            if ui.large_button("Select File").clicked() {
                self.visualizer.file_dialog.pick_file();
            }
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                            .id_salt("summary_scroller")
                            .max_width(500.0)
                            .show(ui, |ui| {
                                ui.label("                                                            ");
                                if let Some(summary) = &self.visualizer.summary {
                                    ui.collapsing("Client", |ui| {
                                        egui::Grid::new("client_grid")
                                            .min_col_width(120.0)
                                            .min_row_height(20.0)
                                            .show(ui, |ui| {
                                                ui.label("Client ID:");
                                                ui.monospace(&summary.client_id);
                                                ui.end_row();

                                                ui.label("Client Name:");
                                                ui.monospace(&summary.client_name);
                                                ui.end_row();
                                            });
                                    }); 
                                    
                                    ui.collapsing("Staff", |ui| {
                                        egui::Grid::new("staff_grid")
                                            .min_col_width(120.0)
                                            .min_row_height(20.0)
                                            .show(ui, |ui| {
                                                ui.label("Case Manager:");
                                                ui.monospace(&summary.case_manager);
                                                ui.end_row();

                                                ui.label("Primary Therapist:");
                                                ui.monospace(&summary.primary_therapist);
                                                ui.end_row();

                                                ui.label("Therapist");
                                                ui.monospace(&summary.therapist);
                                                ui.end_row();
                                                
                                                ui.label("Data Collector");
                                                ui.monospace(&summary.data_collector);
                                                ui.end_row();
                                            });
                                    });

                                    ui.collapsing("Session", |ui| {
                                        egui::Grid::new("staff_grid")
                                            .min_col_width(120.0)
                                            .min_row_height(20.0)
                                            .show(ui, |ui| {
                                                ui.label("Start Time:");
                                                ui.monospace(&summary.session_start_time);
                                                ui.end_row();

                                                ui.label("Assessment:");
                                                ui.monospace(&summary.assessment);
                                                ui.end_row();

                                                ui.label("Condition:");
                                                ui.monospace(&summary.condition);
                                                ui.end_row();
                                            });
                                    });                       

                                    ui.collapsing("KSF", |ui| {
                                        ui.monospace(&summary.ksf.pretty_print());
                                    }); 

                                    ui.collapsing("Notes", |ui| {
                                        ui.monospace(&summary.notes);
                                    }); 

                                    ui.collapsing("Timeline", |ui| {
                                        ui.monospace(&summary.timeline.pretty_print());
                                    }); 

                                    ui.collapsing("Data", |ui| {
                                        egui::Grid::new("freq_dura_grid")
                                            .min_col_width(50.0)
                                            .min_row_height(20.0)
                                            .show(ui, |ui| {
                                                ui.monospace("Key");
                                                ui.monospace("Count");
                                                ui.monospace("Duration");
                                                ui.end_row();
                                                for (k,c) in summary.frequency_data.iter() {
                                                    ui.monospace(k.symbol_or_name());
                                                    ui.monospace(c.to_string());
                                                    ui.end_row();
                                                }
                                                for (k, (c,d)) in summary.duration_data.iter() {
                                                    ui.monospace(k.symbol_or_name());
                                                    ui.monospace(c.to_string());
                                                    ui.monospace(d.to_string());
                                                    ui.end_row();
                                                }


                                            });

                                    }); 

                                    ui.add_space(32.0);
                                } else {
                                    ui.monospace("No File Selected");
                                } 
                                    
                });

            ui.add_space(32.0);
        });
    }
}
