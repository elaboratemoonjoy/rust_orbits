use std::{
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
    vec,
};

use macroquad::prelude::{Color, DVec2};

const G: f64 = 6.67430e-11;

static NEXT_BODY_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyId(pub u64);

#[derive(Clone, Debug)]
pub struct BodyConfig {
    pub id: BodyId,
    pub name: String,
    pub pos: DVec2,
    pub vel: DVec2,
    pub radius: f64,
    pub colour: Color,
    pub mass: f64,
    pub grav_param: f64,
    pub reference_body_id: Option<BodyId>,
}

impl BodyConfig {
    pub fn new(
        id: Option<BodyId>,
        name: String,
        pos: DVec2,
        vel: DVec2,
        radius: f64,
        colour: Color,
        mass: f64,
        reference_body_id: Option<BodyId>,
    ) -> Self {
        Self {
            id: id.unwrap_or_else(|| BodyId(NEXT_BODY_ID.fetch_add(1, Ordering::Relaxed))),
            name,
            pos,
            vel,
            radius,
            colour,
            mass,
            grav_param: G * mass,
            reference_body_id: reference_body_id,
        }
    }
}

impl Default for BodyConfig {
    fn default() -> Self {
        Self {
            id: BodyId(NEXT_BODY_ID.fetch_add(1, Ordering::Relaxed)),
            name: "Rename me".to_owned(),
            pos: Default::default(),
            vel: DVec2::ZERO,
            radius: Default::default(),
            colour: Default::default(),
            mass: Default::default(),
            grav_param: Default::default(),
            reference_body_id: None,
        }
    }
}

#[derive(PartialEq, Clone, Debug)]
pub struct Body {
    pub id: u64,
    pub name: String,
    pub pos: DVec2,
    pub vel: DVec2,
    pub radius: f64,
    pub colour: Color,
    pub mass: f64,
    pub grav_param: f64,
}

impl Body {
    pub fn new(
        name: String,
        pos: DVec2,
        vel: DVec2,
        radius: f64,
        colour: Color,
        mass: f64,
    ) -> Self {
        Self {
            id: NEXT_BODY_ID.fetch_add(1, Ordering::Relaxed),
            name,
            pos,
            vel,
            radius,
            colour,
            mass,
            grav_param: G * mass,
        }
    }
}

impl Default for Body {
    fn default() -> Self {
        Self {
            id: NEXT_BODY_ID.fetch_add(1, Ordering::Relaxed),
            name: "Rename me".to_owned(),
            pos: Default::default(),
            vel: Default::default(),
            radius: Default::default(),
            colour: Default::default(),
            mass: Default::default(),
            grav_param: Default::default(),
        }
    }
}
impl From<BodyConfig> for Body {
    fn from(body_config: BodyConfig) -> Self {
        Self {
            id: body_config.id.0,
            name: body_config.name,
            pos: body_config.pos,
            vel: body_config.vel,
            radius: body_config.radius,
            colour: body_config.colour,
            mass: body_config.mass,
            grav_param: body_config.grav_param,
        }
    }
}

#[derive(Default)]
pub struct SimConfig {
    pub timewarp: f64,
    pub physics_hz: f64,
    pub bodies: Vec<Body>,
}

impl From<SetupConfig> for SimConfig {
    fn from(setup: SetupConfig) -> Self {
        let mut sim_bodies: Vec<Body> = vec![];

        for setup_body in setup.bodies.values() {
            let mut body = Body::from(setup_body.clone());

            if let Some(reference_body_id) = setup_body.reference_body_id {
                if let Some(reference_body) = setup.bodies.get(&reference_body_id) {
                    body.pos += reference_body.pos;
                    body.vel += reference_body.vel;
                }
            }

            sim_bodies.push(body)
        }

        Self {
            timewarp: setup.timewarp,
            physics_hz: setup.physics_hz,
            bodies: sim_bodies,
        }
    }
}

#[derive(Default)]
pub struct SetupConfig {
    pub timewarp: f64,
    pub physics_hz: f64,
    pub bodies: HashMap<BodyId, BodyConfig>,
}

pub struct Star {
    pub x: f32,
    pub y: f32,
    pub colour: Color,
}
