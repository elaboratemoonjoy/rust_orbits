use std::ops::RangeInclusive;

use egui_macroquad::egui::{self, Response, Ui, Widget};

use crate::models::BodyConfig;

pub struct BodyConfigWidget<'a> {
    pub bodies: &'a mut Vec<BodyConfig>,
    pub body_id: &'a mut u64,
}

impl<'a> Widget for BodyConfigWidget<'a> {
    fn ui(self, ui: &mut Ui) -> Response {
        let reference_body_options: Vec<String> = self
            .bodies
            .iter()
            .filter(|x| x.id != *self.body_id)
            .map(|body| body.name.clone())
            .collect();

        let body_index = self
            .bodies
            .iter()
            .position(|x| x.id == *self.body_id)
            .unwrap();

        let selected_reference_body_name = self
            .bodies
            .iter()
            .find(|x| Some(x.id) == self.bodies[body_index].reference_body_id)
            .map(|ref_body| ref_body.name.clone())
            .unwrap_or("None".to_string());

        let body = &mut self.bodies[body_index];

        egui::Frame::NONE
            .fill(egui::Color32::DARK_GRAY)
            .inner_margin(5)
            .corner_radius(5)
            .show(ui, |ui| {
                ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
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

                    let mut current_velocity = body.vel.length();
                    ui.label("Velocity");
                    ui.add(
                        egui::DragValue::new(&mut current_velocity)
                            .update_while_editing(false)
                            .speed(1.0)
                            .range(RangeInclusive::new(0, i32::MAX)),
                    );
                    if current_velocity != body.vel.length() {
                        body.vel = body.vel.normalize() * current_velocity;
                    }

                    let current_colour = body.colour;
                    let mut selected_rgb = [current_colour.r, current_colour.g, current_colour.b];
                    ui.label("Colour");
                    ui.color_edit_button_rgb(&mut selected_rgb);

                    body.colour.r = selected_rgb[0];
                    body.colour.g = selected_rgb[1];
                    body.colour.b = selected_rgb[2];

                    egui::ComboBox::from_id_salt(("reference_body_selector", self.body_id.clone()))
                        .selected_text(selected_reference_body_name)
                        .show_ui(ui, |ui: &mut Ui| {
                            ui.selectable_value(&mut body.reference_body_id, None::<u64>, "None");

                            for (index, body_option) in reference_body_options.iter().enumerate() {
                                ui.selectable_value(
                                    &mut body.reference_body_id,
                                    Some(index as u64),
                                    body_option,
                                );
                            }
                        });
                })
            })
            .response
    }
}
