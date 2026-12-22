use std::collections::HashMap;
use std::fs::File;
use std::{env, fs};

use rfd::FileDialog;
use serde_json::json;

use egui_macroquad::egui::{self};
use macroquad::prelude::*;

use crate::models::{BodyConfig, SetupConfig};
use crate::models::{BodyId, SimConfig};
use crate::sat_config::configure_sattelite;
use crate::ui::action_button::action_button;
use crate::ui::body_config_widget::BodyConfigWidget;
use std::io::Write;

const SPACEBLUE: Color = Color::new(0.00, 0.00, 0.05, 1.00);

fn default_bodies() -> HashMap<BodyId, BodyConfig> {
    let mut bodies: HashMap<BodyId, BodyConfig> = HashMap::new();
    let earth = BodyConfig::new(
        None,
        "Earth".to_owned(),
        DVec2 { x: 0.0, y: 0.0 },
        DVec2::ZERO,
        6.371e6,
        BLUE,
        5.972e24,
        None,
    );

    let satellite = BodyConfig::new(
        None,
        "Sattelite".to_owned(),
        DVec2 {
            x: 0.0,
            y: 6.371e6 + 200e3,
        },
        DVec2 { x: 8000.0, y: 0.0 },
        2.0,
        GREEN,
        1e4,
        Some(earth.id),
    );

    bodies.insert(earth.id, earth);
    bodies.insert(satellite.id, satellite);

    bodies
}

async fn edit_body(setup_config: &mut SetupConfig, body_id: Option<BodyId>) {
    let Some(body_id) = body_id else {
        return;
    };

    let Some(reference_body_id) = setup_config.bodies[&body_id].reference_body_id else {
        return;
    };

    let Some(reference_body) = setup_config.bodies.get(&reference_body_id).cloned() else {
        return;
    };

    let Some(body) = setup_config.bodies.get_mut(&body_id) else {
        return;
    };

    *body = configure_sattelite(&reference_body, body).await;
}

pub async fn setup_simulation() -> SimConfig {
    let mut setup_config: SetupConfig = SetupConfig {
        timewarp: 1000.0,
        physics_hz: 60.0,
        bodies: default_bodies(),
    };

    let mut body_id_to_edit: Option<BodyId> = None;

    let mut start = false;

    while !start {
        clear_background(SPACEBLUE);
        egui_macroquad::ui(|egui_ctx| {
            egui::CentralPanel::default().show(egui_ctx, |ui: &mut egui::Ui| {
                let mut visuals = egui::Visuals::dark();
                visuals.override_text_color = Some(egui::Color32::WHITE);

                egui_ctx.set_visuals(visuals);

                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Config")
                            .heading()
                            .color(egui::Color32::from_rgb(255, 255, 255)),
                    );
                });

                ui.horizontal(|ui| {
                    ui.add(action_button(
                        egui::RichText::new("Load")
                            .size(12.0)
                            .color(egui::Color32::WHITE),
                        egui::Color32::from_rgb(0, 100, 0),
                        (50.0, 25.0).into(),
                        5.0.into(),
                        || {
                            if let Some(file) = FileDialog::new()
                                .set_directory(env::current_dir().unwrap())
                                .add_filter("Setup files", &["json"])
                                .pick_file()
                            {
                                match fs::read_to_string(&file) {
                                    Ok(content) => {
                                        setup_config = serde_json::from_str(&content).unwrap();
                                    }
                                    Err(error) => {
                                        println!("{}", error)
                                    }
                                }
                            }
                        },
                    ));
                    ui.add(action_button(
                        egui::RichText::new("Save")
                            .size(12.0)
                            .color(egui::Color32::WHITE),
                        egui::Color32::from_rgb(0, 100, 0),
                        (50.0, 25.0).into(),
                        5.0.into(),
                        || {
                            if let Some(path) = FileDialog::new()
                                .set_directory(env::current_dir().unwrap())
                                .add_filter("Setup files", &["json"])
                                .save_file()
                            {
                                std::fs::write(path, json!(setup_config).to_string()).unwrap();
                            }
                        },
                    ));
                });

                egui::ComboBox::from_label("Select time warp")
                    .selected_text(format!("{:?}", setup_config.timewarp))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut setup_config.timewarp, 1.0, "Real time");
                        ui.selectable_value(&mut setup_config.timewarp, 10.0, "10x Real time");
                        ui.selectable_value(&mut setup_config.timewarp, 100.0, "100x Real time");
                        ui.selectable_value(&mut setup_config.timewarp, 1000.0, "1000x Real time");
                        ui.selectable_value(
                            &mut setup_config.timewarp,
                            10000.0,
                            "10000x Real time",
                        );
                    });

                egui::ComboBox::from_label("Select physics resolution")
                    .selected_text(format!("{:?}", setup_config.physics_hz))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut setup_config.physics_hz, 60.0, "60 hz");
                        ui.selectable_value(&mut setup_config.physics_hz, 240.0, "240 hz");
                        ui.selectable_value(&mut setup_config.physics_hz, 960.0, "960 hz");
                        ui.selectable_value(&mut setup_config.physics_hz, 10000.0, "10000 hz");
                    });

                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                    for i in 0..setup_config.bodies.len() {
                        let i = i as u64;
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [ui.available_width() - 50.0, ui.available_height()],
                                BodyConfigWidget {
                                    bodies: &mut setup_config.bodies,
                                    body_id: &mut BodyId(i),
                                },
                            );
                            let edit_button = ui.button("Edit");

                            if edit_button.clicked() {
                                body_id_to_edit = Some(BodyId(i));
                            }
                        });
                    }

                    ui.add(action_button(
                        egui::RichText::new("Add New")
                            .size(25.0)
                            .color(egui::Color32::WHITE),
                        egui::Color32::from_rgb(0, 100, 0),
                        (200.0, 50.0).into(),
                        5.0.into(),
                        || {
                            let new_body = BodyConfig {
                                ..Default::default()
                            };
                            setup_config.bodies.insert(new_body.id, new_body);
                        },
                    ));
                });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add(action_button(
                        egui::RichText::new("Start")
                            .size(50.0)
                            .color(egui::Color32::WHITE),
                        egui::Color32::from_rgb(0, 100, 0),
                        (200.0, 50.0).into(),
                        5.0.into(),
                        || {
                            start = true;
                        },
                    ));
                });
            });
        });

        let body_id = body_id_to_edit.take();
        edit_body(&mut setup_config, body_id).await;

        egui_macroquad::draw();
        next_frame().await;
    }
    let mut w = File::create("test.json").unwrap();
    write!(&mut w, "{}", json!(setup_config).to_string()).unwrap();
    return SimConfig::from(setup_config);
}
