use macroquad::prelude::*;
use rust_orbits::{models::SimConfig, setup::setup_simulation, sim::run_sim};

fn window_conf() -> Conf {
    Conf {
        window_title: "Orbits".to_owned(),
        window_width: 800,
        window_height: 800,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let config: SimConfig = setup_simulation().await;
    run_sim(config).await;
}
