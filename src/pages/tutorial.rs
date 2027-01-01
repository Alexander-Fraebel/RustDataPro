use crate::{
    app::DataPro,
    data::{DataCollectionType, EXAMPLE_CLIENT_ID, SessionSummary, TEST_CLIENT_ID},
    quick_error,
};
use rand::{SeedableRng, rngs::StdRng, seq::IteratorRandom};

macro_rules! random_condition {
    ($csi: expr, $rng: expr) => {
        $csi.session.chosen_condition = $csi
            .assessments
            .get($csi.chosen_assessment_name())
            .expect("unable to find assessment")
            .conditions
            .iter()
            .choose($rng)
            .expect("unable to find condition")
            .clone();
    };
}

impl DataPro {
    pub fn view_tutorial_page(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(10.0);
            ui.group(|ui| {
                if ui.button("Create Example Client").clicked() {
                    // Create the example client
                    quick_error!(
                        self.new_client_page
                            .create_example_client_folder(&self.root_directory, EXAMPLE_CLIENT_ID)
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
                        random_condition!(self.data, &mut rng);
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
                        random_condition!(self.data, &mut rng);
                    }

                    // Update the files
                    self.save_client()
                        .expect("unable to save client information");

                    // Bring the user to the prep session page
                    // self.go_to_prep_session();
                }

                if ui.button("Run Test").clicked() {
                    // Create the test client
                    quick_error!(
                        self.new_client_page
                            .create_example_client_folder(&self.root_directory, TEST_CLIENT_ID)
                    );
                    // Load that client
                    let mut dir = self.root_dir();
                    dir.push(TEST_CLIENT_ID);
                    self.load_client(&dir);

                    // Seeded random values
                    let seed = 1234567890;
                    let mut rng = StdRng::seed_from_u64(seed);

                    // Create a bunch of ordinary sessions
                    for _ in 1..4 {
                        SessionSummary::simulate_session(
                            self.path_assessment_dir(),
                            &mut self.data,
                            seed,
                        );
                        random_condition!(self.data, &mut rng);
                    }

                    // Skip a session
                    self.data.increment_current_session();

                    // Create a reli session without a primary
                    let solo_reli = SessionSummary::simulate_session_data(
                        &self.data,
                        seed,
                        DataCollectionType::Reliability,
                    );
                    quick_error!(solo_reli.save_to_folder(self.path_assessment_dir()));
                    self.data.increment_current_session();

                    // Session without matching conditions
                    let x = SessionSummary::simulate_session_data(
                        &self.data,
                        seed,
                        DataCollectionType::Primary,
                    );
                    quick_error!(x.save_to_folder(self.path_assessment_dir()));
                    random_condition!(self.data, &mut rng);
                    let x = SessionSummary::simulate_session_data(
                        &self.data,
                        seed,
                        DataCollectionType::Reliability,
                    );
                    quick_error!(x.save_to_folder(self.path_assessment_dir()));
                    self.data.increment_current_session();

                    // Session without matching ksfs or matching conditions
                    let x = SessionSummary::simulate_session_data(
                        &self.data,
                        seed,
                        DataCollectionType::Primary,
                    );
                    quick_error!(x.save_to_folder(self.path_assessment_dir()));
                    self.data.session.chosen_ksf_name =
                        self.data.ksfs.iter().last().unwrap().0.clone();
                    random_condition!(self.data, &mut rng);
                    let x = SessionSummary::simulate_session_data(
                        &self.data,
                        seed,
                        DataCollectionType::Reliability,
                    );
                    quick_error!(x.save_to_folder(self.path_assessment_dir()));
                    self.data.increment_current_session();
                    self.data.session.chosen_ksf_name =
                        self.data.ksfs.iter().next().unwrap().0.clone();
                }
            });

            ui.collapsing("KSF Files", |ui| ui.label("<<<TODO>>>"));
            ui.add_space(10.0);
            ui.collapsing("Assessment Files", |ui| ui.label("<<<TODO>>>"));
            ui.add_space(10.0);
            ui.collapsing("IOA Calculations", |ui| ui.label("<<<TODO>>>"));
            ui.add_space(10.0);
            ui.collapsing("Crash Recovery", |ui| ui.label("<<<TODO>>>"));
            ui.add_space(10.0);
        });
    }
}
