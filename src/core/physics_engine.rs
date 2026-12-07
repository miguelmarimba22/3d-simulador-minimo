use std::{cell::RefCell, rc::Rc, sync::{Arc, Mutex}};

use crate::core::{Game, eventbus::EventBus};

pub struct PhysicsEngine {
    eventbus: Rc<RefCell<EventBus>>,
    game: Rc<RefCell<Game>>
}

impl PhysicsEngine {
    pub fn new(eventbus: Rc<RefCell<EventBus>>, game: Rc<RefCell<Game>>) -> Self {
        Self {
            eventbus,
            game
        }
    }

    pub fn update(&self, dt: f64) {
        let mut game = self.game.borrow_mut();
        let camera = &mut game.camera;
        camera.properties.velocity += camera.properties.acceleration * dt;
        camera.properties.position += camera.properties.velocity * dt;

        camera.properties.angular_velocity += camera.properties.angular_acceleration * dt;
        camera.properties.rotation += camera.properties.angular_velocity * dt;
        for obj in &mut game.scene.objects {
            obj.properties.velocity += obj.properties.acceleration * dt;
            obj.properties.position += obj.properties.velocity * dt;

            obj.properties.angular_velocity += obj.properties.angular_acceleration * dt;
            obj.properties.rotation += obj.properties.angular_velocity * dt;
        }
    }
}