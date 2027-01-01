use crate::{
    app::DataPro,
    config::{
        ASSESSMENTS_FILE_NAME, CLIENT_DATA_FILE_NAME, DATE_FORMAT, IOA_DATA_FOLDER_NAME,
        KSF_FILE_NAME, SESSION_DATA_FOLDER_NAME,
    },
    data::{AssessmentsData, ClientInfo, KsfsData},
    quick_error,
    utils::{text_colors::warning_text, ui_elements::DataProUiElements},
};
use anyhow::Result;
use chrono::Local;
use egui::{Color32, RichText};
use rand::RngExt;
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

pub struct CreateClient {
    client: ClientInfo,
    pub created: bool,
}

impl Default for CreateClient {
    fn default() -> Self {
        Self {
            client: ClientInfo::default(),
            created: false,
        }
    }
}

impl CreateClient {
    pub fn reset(&mut self) {
        *self = Self::default()
    }

    pub fn create_example_client_folder(
        &mut self,
        root_directory: &PathBuf,
        client_id: &str,
    ) -> Result<()> {
        let ksf = KsfsData::example();
        let assessments = AssessmentsData::example();
        let mut client = ClientInfo::example();
        client.id = client_id.to_string();

        let client_path = Path::new(root_directory).join(client.id.to_string());

        // Delete the client folder for the example in case it has already been created
        // Avoids a confusing error during the tutorial
        if let Ok(b) = std::fs::exists(&client_path) {
            if b {
                std::fs::remove_dir_all(&client_path)?;
            }
        }

        // Create a new directory for the client inside the root
        std::fs::create_dir(&client_path)?;

        // Create the Session Data folder
        std::fs::create_dir(Path::new(&client_path.join(SESSION_DATA_FOLDER_NAME)))?;

        // Create the IOA folder
        std::fs::create_dir(Path::new(&client_path.join(IOA_DATA_FOLDER_NAME)))?;

        // Create the client file inside the new directory
        let mut writer = File::create_new(Path::new(&client_path.join(CLIENT_DATA_FILE_NAME)))?;
        writer.write_all(client.to_json()?.as_bytes())?;
        writer.flush()?;

        // Create a default assessments file (blank for real client, populated for example)
        let mut writer = File::create_new(Path::new(&client_path.join(ASSESSMENTS_FILE_NAME)))?;
        writer.write_all(assessments.to_json()?.as_bytes())?;
        writer.flush()?;

        // Populate the Session Data folder
        for (name, _) in assessments.iter() {
            std::fs::create_dir(&client_path.join(SESSION_DATA_FOLDER_NAME).join(name))?;
        }

        // Create a template KSFs file
        let mut writer = File::create_new(Path::new(&client_path.join(KSF_FILE_NAME)))?;
        writer.write_all(ksf.to_json()?.as_bytes())?;
        writer.flush()?;

        Ok(())
    }

    pub fn create_new_client_folder(&mut self, root_directory: &PathBuf) -> Result<()> {
        let ksf = KsfsData::default();
        let assessments = AssessmentsData::default();
        let client = &self.client;

        let client_path = Path::new(root_directory).join(client.id.to_string());

        // Create a new directory for the client inside the root
        std::fs::create_dir(&client_path)?;

        // Create the Session Data folder
        std::fs::create_dir(Path::new(&client_path.join(SESSION_DATA_FOLDER_NAME)))?;

        // Create the IOA folder
        std::fs::create_dir(Path::new(&client_path.join(IOA_DATA_FOLDER_NAME)))?;

        // Create the client file inside the new directory
        let mut writer = File::create_new(Path::new(&client_path.join(CLIENT_DATA_FILE_NAME)))?;
        writer.write_all(client.to_json()?.as_bytes())?;
        writer.flush()?;

        // Create a default assessments file (blank for real client, populated for example)
        let mut writer = File::create_new(Path::new(&client_path.join(ASSESSMENTS_FILE_NAME)))?;
        writer.write_all(assessments.to_json()?.as_bytes())?;
        writer.flush()?;

        // Populate the Session Data folder
        for (name, _) in assessments.iter() {
            std::fs::create_dir(&client_path.join(SESSION_DATA_FOLDER_NAME).join(name))?;
        }

        // Create a template KSFs file
        let mut writer = File::create_new(Path::new(&client_path.join(KSF_FILE_NAME)))?;
        writer.write_all(ksf.to_json()?.as_bytes())?;
        writer.flush()?;

        Ok(())
    }
}

impl DataPro {
    pub fn view_create_client(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Create a New Client");
            ui.add_space(10.0);
            egui::Grid::new("client_and_session_info_grid")
                .min_col_width(150.0)
                .spacing((10.0, 10.0))
                .show(ui, |ui| {
                    ui.label("Client ID");
                    if ui
                        .text_edit_singleline(&mut self.new_client_page.client.id)
                        .changed()
                    {
                        self.new_client_page.created = false;
                    };
                    if cfg!(debug_assertions) {
                        if ui.button(warning_text("random", ui)).clicked() {
                            self.new_client_page.client.id = format!(
                                "{:0<10}",
                                self.rng.random_range(1000000000_i64..=9999999999)
                            );
                            self.new_client_page.created = false;
                        }
                    }
                    ui.end_row();

                    // ui.label("Client Name");
                    // if ui
                    //     .text_edit_singleline(&mut self.new_client_page.client.name)
                    //     .changed()
                    // {
                    //     self.new_client_page.created = false;
                    // }
                    // ui.end_row();

                    ui.label("Case Manager");
                    if ui
                        .text_edit_singleline(&mut self.new_client_page.client.case_manager)
                        .changed()
                    {
                        self.new_client_page.created = false;
                    }
                    ui.end_row();

                    ui.label("Primary Therapist");
                    if ui
                        .text_edit_singleline(&mut self.new_client_page.client.primary_therapist)
                        .changed()
                    {
                        self.new_client_page.created = false;
                    }
                    ui.end_row();

                    ui.label("Date of Admission\n(MM/DD/YYYY)");
                    if ui
                        .text_edit_singleline(&mut self.new_client_page.client.date_of_admission)
                        .changed()
                    {
                        self.new_client_page.created = false;
                    }
                    if ui.button("today").clicked() {
                        self.new_client_page.client.date_of_admission =
                            Local::now().date_naive().format(DATE_FORMAT).to_string();
                        self.new_client_page.created = false;
                    }
                    ui.end_row();

                    ui.label("Location");
                    if ui
                        .text_edit_singleline(&mut self.new_client_page.client.location)
                        .changed()
                    {
                        self.new_client_page.created = false;
                    }
                    ui.end_row();
                });

            ui.add_enabled_ui(
                self.new_client_page.client.mandatory_creation_fields_set(),
                |ui| {
                    if ui
                        .large_green_button("SAVE")
                        .on_disabled_hover_text("Client ID and Date of Admission are required")
                        .clicked()
                    {
                        self.new_client_page.client.trim_all_fields();
                        quick_error!(
                            self.new_client_page
                                .create_new_client_folder(&self.root_directory)
                        );
                        self.new_client_page.created = true;
                    }
                },
            );
            ui.add_space(15.0);

            if self.new_client_page.created {
                ui.monospace(
                    RichText::new("New Client Created!")
                        .heading()
                        .color(Color32::GREEN),
                );
            }
        });
    }
}
