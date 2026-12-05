use std::collections::HashMap;

use egui_macroquad::egui::{self, Response, Ui, Widget};

use crate::models::{BodyConfig, BodyId};

pub struct BodyConfigWidget<'a> {
    pub bodies: &'a mut HashMap<BodyId, BodyConfig>,
    pub body_id: &'a mut BodyId,
}

impl<'a> Widget for BodyConfigWidget<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        let reference_body_options: Vec<(BodyId, String)> = self
            .bodies
            .values()
            .filter(|x| x.id != *self.body_id)
            .map(|body| (body.id, body.name.clone()))
            .collect();

        let selected_reference_body_name = self
            .bodies
            .values()
            .find(|x| Some(x.id) == self.bodies.get(self.body_id).unwrap().reference_body_id)
            .map(|ref_body| ref_body.name.clone())
            .unwrap_or("None".to_string());

        let body = self.bodies.get_mut(self.body_id);

        if let Some(body) = body {
            egui::Frame::NONE
                .fill(egui::Color32::DARK_GRAY)
                .inner_margin(5)
                .corner_radius(5)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut body.name)
                                .desired_width(0.0)
                                .clip_text(false)
                                .background_color(egui::Color32::DARK_GRAY),
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.label("Mass");
                        ui.add(
                            egui::DragValue::new(&mut body.mass)
                                .update_while_editing(false)
                                .speed(1.0),
                        );
                        ui.label("Radius");
                        ui.add(
                            egui::DragValue::new(&mut body.radius)
                                .update_while_editing(false)
                                .speed(1.0),
                        );

                        let current_velocity = body.vel.length();
                        ui.label(&format!("Velocity {}", current_velocity));

                        let current_colour = body.colour;
                        let mut selected_rgb =
                            [current_colour.r, current_colour.g, current_colour.b];
                        ui.label("Colour");
                        ui.color_edit_button_rgb(&mut selected_rgb);

                        body.colour.r = selected_rgb[0];
                        body.colour.g = selected_rgb[1];
                        body.colour.b = selected_rgb[2];

                        egui::ComboBox::from_id_salt((
                            "reference_body_selector",
                            self.body_id.clone(),
                        ))
                        .selected_text(selected_reference_body_name)
                        .show_ui(ui, |ui: &mut Ui| {
                            ui.selectable_value(
                                &mut body.reference_body_id,
                                None::<BodyId>,
                                "None",
                            );

                            for (body_option) in reference_body_options.iter() {
                                ui.selectable_value(
                                    &mut body.reference_body_id,
                                    Some(body_option.0),
                                    body_option.1.clone(),
                                );
                            }
                        });
                    })
                })
                .response
        } else {
            return ui.label("No body found");
        }
    }
}
