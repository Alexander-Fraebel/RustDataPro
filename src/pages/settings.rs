use crate::{
    app::DataPro,
    config::path_to_config_file,
    data::{EXAMPLE_CLIENT_ID, SessionSummary},
    quick_error,
    utils::ui_elements::DataProUiElements,
};
use anyhow::Context;
use rand::{SeedableRng, rngs::StdRng, seq::IteratorRandom};
use std::process::Command;

impl DataPro {
    pub fn view_settings(&mut self, ui: &mut egui::Ui) {
        self.pick_root_directory.update(ui.ctx());
        if let Some(pathbuf) = self.pick_root_directory.take_picked() {
            // If we change root directory immedately reset all data files, otherwise we have dirty data selections that refers to things which may not exist
            self.data.clear();
            self.root_directory = pathbuf.clone();
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(10.0);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Text Size");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.config.zoom)
                                .range(0.25..=4.0)
                                .speed(0.1)
                                .fixed_decimals(1),
                        )
                        .lost_focus()
                    {
                        ui.ctx().set_pixels_per_point(self.config.zoom);
                        quick_error!(self.overwrite_config());
                    }
                });
            });
            ui.add_space(10.0);

            ui.group(|ui| {
                ui.label("Clients Directory");
                ui.directory_picker(&mut self.pick_root_directory, &self.root_directory);
                ui.add_space(10.0);

                ui.label("Default Root Directory");
                if ui
                    .text_edit_singleline(&mut self.config.root_dir)
                    .lost_focus()
                {
                    quick_error!(self.overwrite_config());
                }
                ui.add_space(10.0);

                ui.label("Config File is Located At");
                if let Ok(path) = path_to_config_file() {
                    ui.label(path.to_string_lossy());
                    ui.horizontal(|ui| {
                        if ui.button("open in Notepad").clicked() {
                            quick_error!(
                                Command::new("notepad")
                                    .arg(path)
                                    .spawn()
                                    .context("unable to open")
                            );
                        }
                        if ui.button("reload Config").clicked() {
                            self.reload_config(ui);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label("UNABLE TO FIND CONFIG");
                        if ui.button("Create").clicked() {
                            quick_error!(self.overwrite_config());
                        }
                    });
                }
            });
            ui.add_space(10.0);

            ui.group(|ui| {
                ui.label("Tutorial");

                if ui.button("Create Example Client").clicked() {
                    // Create the example client
                    quick_error!(
                        self.new_client_page
                            .create_new_client_folder(&self.root_directory, true)
                    );
                    // Load that client
                    let mut dir = self.root_dir();
                    dir.push(EXAMPLE_CLIENT_ID);
                    self.load_client(&dir);

                    // Seeded random values
                    let seed = 1234567890;
                    let mut rng = StdRng::seed_from_u64(seed);

                    // Create some randomized sessions
                    for _ in 1..8 {
                        SessionSummary::simulate_session(
                            self.path_assessment_dir(),
                            &mut self.data,
                            seed,
                        );
                        self.data.session.chosen_condition = self
                            .data
                            .assessments
                            .get(self.data.chosen_assessment_name())
                            .expect("unable to find assessment")
                            .conditions
                            .iter()
                            .choose(&mut rng)
                            .expect("unable to find condition")
                            .clone();
                    }
                    // Skip a session
                    self.data.increment_current_session();
                    // Create some randomized sessions
                    for _ in 1..35 {
                        SessionSummary::simulate_session(
                            self.path_assessment_dir(),
                            &mut self.data,
                            seed,
                        );
                        self.data.session.chosen_condition = self
                            .data
                            .assessments
                            .get(self.data.chosen_assessment_name())
                            .expect("unable to find assessment")
                            .conditions
                            .iter()
                            .choose(&mut rng)
                            .expect("unable to find condition")
                            .clone();
                    }

                    // Update the files
                    self.save_client()
                        .expect("unable to save client information");

                    // Bring the user to the prep session page
                    self.go_to_prep_session();
                }
            });
            ui.add_space(10.0);
        });
    }
}
