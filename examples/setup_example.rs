use macroquad::prelude::*;
use rust_orbits::models::Body;
use rust_orbits::sat_config::configure_sattelite;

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
    let planet = Body::new(
        "Earth".to_owned(),
        DVec2 { x: 0.0, y: 0.0 },
        DVec2 { x: 8000.0, y: 0.0 },
        6.371e6,
        BLUE,
        5.972e24,
    );

    let satellite = Body::new(
        "Sattelite".to_owned(),
        DVec2 {
            x: 0.0,
            y: 6.371e6 + 200e3,
        },
        DVec2 { x: 8000.0, y: 0.0 },
        2.0,
        GREEN,
        1e4,
    );

    let new_body: Body = configure_sattelite(planet, satellite).await;
    println!("{:#?}", new_body);
}
