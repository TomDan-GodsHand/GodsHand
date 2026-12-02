use rand::RngExt;
use std::collections::HashSet;
use std::time::Instant;

use ecs::Component;
use ecs::Signature;
use ecs::System;
use ecs::EcsCore;

pub mod renderer;
pub mod camera;

pub struct Gravity {
    force:Vec3,
}

struct RigidBody {
    velocity:Vec3,
    acceleration:Vec3
}

struct Transform {
    position:Vec3,
    rotation:Vec3,
    scale:Vec3
}
struct PhysicsSystem;

#[derive(Debug, Clone, Copy, Default)]
struct Vec3{
    x: f32,
    y: f32,
    z: f32,
}

impl Component for Gravity {}
impl Component for Transform {}
impl Component for RigidBody {}

impl System for PhysicsSystem{
    fn update(&mut self, dt: f32, entities: &HashSet<ecs::Entity>, component_mgr: &mut ecs::ComponentManager) {
        for &entity in entities{
            let gravity_force = component_mgr.get_component::<Gravity>(entity).unwrap().force;
            let velocity = {
                let rigid_body = component_mgr.get_component_mut::<RigidBody>(entity).unwrap();
                let current_vel = rigid_body.velocity;
                rigid_body.velocity.x += gravity_force.x * dt;
                rigid_body.velocity.y += gravity_force.y * dt;
                rigid_body.velocity.z += gravity_force.z * dt;
                current_vel
            }; 
            let transform = component_mgr.get_component_mut::<Transform>(entity).unwrap();
            transform.position.x += velocity.x * dt;
            transform.position.y += velocity.y * dt;
            transform.position.z += velocity.z * dt;        
        }
    }
}


fn main() {
    let mut  main_ecs = EcsCore::new();
    let _ =main_ecs.register_component::<Gravity>();
    let _ =main_ecs.register_component::<RigidBody>();
    let _ =main_ecs.register_component::<Transform>();
    let mut signature = Signature::default();
    signature.set(main_ecs.get_component_type::<Gravity>().unwrap(),true);
    signature.set(main_ecs.get_component_type::<RigidBody>().unwrap(),true);
    signature.set(main_ecs.get_component_type::<Transform>().unwrap(),true);

    let _ = main_ecs.register_system::<PhysicsSystem>(signature, PhysicsSystem).unwrap();

    let count = 1024;
    let mut entities = Vec::with_capacity(count);
    let mut rng = rand::rng();
    let scale: f32 = rng.random_range(3.0..5.0);

    for _ in 0..count {
        let entity = main_ecs.create_entity().unwrap();

        main_ecs
            .add_component(
                entity,
                Gravity {
                    force: Vec3 {
                        x: 0.0,
                        y: rng.random_range(-10.0..-1.0),
                        z: 0.0,
                    },
                },
            )
            .unwrap();

        main_ecs
            .add_component(
                entity,
                RigidBody {
                    velocity: Vec3::default(),
                    acceleration: Vec3::default(),
                },
            )
            .unwrap();

        main_ecs
            .add_component(
                entity,
                Transform {
                    position: Vec3 {
                        x: rng.random_range(-100.0..100.0),
                        y: rng.random_range(-100.0..100.0),
                        z: rng.random_range(-100.0..100.0),
                    },
                    rotation: Vec3 {
                        x: rng.random_range(0.0..3.0),
                        y: rng.random_range(0.0..3.0),
                        z: rng.random_range(0.0..3.0),
                    },
                    scale: Vec3 {
                        x: scale,
                        y: scale,
                        z: scale,
                    },
                },
            )
            .unwrap();

        entities.push(entity);
    }

    let mut dt: f32 = 0.0;
    let sample = entities[0];

    for frame in 1..=5 {
        let start_time = Instant::now();

        main_ecs.update(dt).unwrap();

        dt = start_time.elapsed().as_secs_f32();
        let pos = main_ecs.get_component::<Transform>(sample).unwrap().position;
        let vel = main_ecs.get_component::<RigidBody>(sample).unwrap().velocity;
        println!(
            "Frame {frame}: dt={dt:.6}s, pos=({:.2}, {:.2}, {:.2}), vel=({:.2}, {:.2}, {:.2})",
            pos.x, pos.y, pos.z, vel.x, vel.y, vel.z
        );
    }
}
