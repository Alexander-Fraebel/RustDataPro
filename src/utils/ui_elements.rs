use egui::{Color32, Response, RichText, Ui};
use egui_file_dialog::FileDialog;
use std::path::PathBuf;

use crate::data::Ksf;

macro_rules! simple_custom_button {
    ($ui:expr, $text:ident, $fill:expr) => {
        $ui.add_sized(
            DEFAULT_LARGE_BUTTOM_DIMS,
            egui::Button::new(egui::RichText::new($text).color(egui::Color32::BLACK)).fill($fill),
        )
    };
}

pub const DEFAULT_LARGE_BUTTOM_DIMS: (f32, f32) = (110.0, 40.0);
pub trait DataProUiElements {
    fn monostrong(&mut self, text: &'static str) -> Response;
    fn large_button(&mut self, text: &'static str) -> Response;
    fn large_green_button(&mut self, text: &'static str) -> Response;
    fn large_red_button(&mut self, text: &'static str) -> Response;
    fn large_blue_button(&mut self, text: &'static str) -> Response;
    fn lock_unlock_button(&mut self, condition: &mut bool) -> Response;
    fn directory_picker(&mut self, file_dialog: &mut FileDialog, directory_name: &PathBuf);
    fn file_picker(&mut self, file_dialog: &mut FileDialog, directory_name: &PathBuf);
    fn ksf_display(&mut self, ksf: Option<&Ksf>);
}

impl DataProUiElements for Ui {
    fn monostrong(&mut self, text: &'static str) -> Response {
        self.label(RichText::new(text).strong().monospace())
    }

    fn large_button(&mut self, text: &'static str) -> Response {
        self.add_sized(
            DEFAULT_LARGE_BUTTOM_DIMS,
            egui::Button::new(RichText::new(text)),
        )
    }

    fn large_green_button(&mut self, text: &'static str) -> Response {
        simple_custom_button!(self, text, Color32::LIGHT_GREEN)
    }

    fn large_red_button(&mut self, text: &'static str) -> Response {
        simple_custom_button!(self, text, Color32::LIGHT_RED)
    }

    fn large_blue_button(&mut self, text: &'static str) -> Response {
        simple_custom_button!(self, text, Color32::LIGHT_BLUE)
    }

    /// Small button that shows an unlocked icon when condition is true and a locked icon when condition is false. Toggles condition on click.
    fn lock_unlock_button(&mut self, condition: &mut bool) -> Response {
        let icon = if *condition { "🔓" } else { "🔒" };
        let buttom = egui::Button::new(icon).small();
        let widget = self.add(buttom);
        if widget.clicked() {
            *condition = !*condition;
        };
        widget
    }

    fn directory_picker(&mut self, file_dialog: &mut FileDialog, directory_name: &PathBuf) {
        if self
            .add(
                egui::Button::new(egui::RichText::new(directory_name.to_string_lossy())).truncate(),
            )
            .on_hover_text(directory_name.to_string_lossy())
            .clicked()
        {
            file_dialog.pick_directory();
        }
    }

    fn file_picker(&mut self, file_dialog: &mut FileDialog, directory_name: &PathBuf) {
        if self
            .add(
                egui::Button::new(egui::RichText::new(directory_name.to_string_lossy())).truncate(),
            )
            .on_hover_text(directory_name.to_string_lossy())
            .clicked()
        {
            file_dialog.pick_file();
        }
    }

    fn ksf_display(&mut self, ksf: Option<&Ksf>) {
        self.horizontal(|ui| {
            ui.spacing_mut().item_spacing = (0.0, 0.0).into();
            if let Some(ksf) = ksf {
                ui.group(|ui| {
                    ui.vertical(|ui| {
                        ui.monospace(ksf.pretty_print_freq());
                    });
                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);
                    ui.vertical(|ui| {
                        ui.monospace(ksf.pretty_print_dura());
                    });
                    // ui.add_space(5.0);
                    // ui.separator();
                    // ui.add_space(5.0);
                    // ui.vertical(|ui| {
                    //     ui.monospace(ksf.pretty_print_derived());
                    // });
                    ui.add_space(5.0);
                });
            }
        });
    }
}
