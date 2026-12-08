use std::{cell::RefCell, collections::HashSet, rc::Rc, sync::Arc};

use glium::winit::{
    event::{ElementState, MouseButton},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::{CursorGrabMode, Window},
};
use nalgebra::Vector3;

use crate::core::{Game, events};

pub struct InputSystem {
    eventbus: Rc<RefCell<events::EventBus>>,
    game: Rc<RefCell<Game>>,
    window: Arc<Window>,
    cursor_locked: Rc<RefCell<bool>>,
    pressed_keys: Rc<RefCell<HashSet<KeyCode>>>,
}

impl InputSystem {
    pub fn new(
        eventbus: Rc<RefCell<events::EventBus>>,
        game: Rc<RefCell<Game>>,
        window: Arc<Window>,
    ) -> Self {
        Self {
            eventbus,
            game,
            window,
            cursor_locked: Rc::new(RefCell::new(false)),
            pressed_keys: Rc::new(RefCell::new(HashSet::new())),
        }
    }

    fn update_camera_velocity(game: &mut Game, keys: &HashSet<KeyCode>) {
        let speed = 5.0_f64;

        let forward = game.camera.forward().cast::<f64>();
        let right = game.camera.right().cast::<f64>();

        let mut dir = Vector3::zeros();

        if keys.contains(&KeyCode::KeyW) {
            dir += forward;
        }
        if keys.contains(&KeyCode::KeyS) {
            dir -= forward;
        }
        if keys.contains(&KeyCode::KeyD) {
            dir += right;
        }
        if keys.contains(&KeyCode::KeyA) {
            dir -= right;
        }

        if dir.norm_squared() > 0.0 {
            game.camera.properties.velocity = dir.normalize() * speed;
        } else {
            game.camera.properties.velocity = Vector3::zeros();
        }
    }

    pub fn init(&mut self) {
        {
            let game_event = Rc::clone(&self.game);
            let window = Arc::clone(&self.window);
            let cursor_locked = Rc::clone(&self.cursor_locked);
            let pressed_keys = Rc::clone(&self.pressed_keys);

            self.eventbus
                .borrow_mut()
                .subscribe(move |e: &events::MouseEvent| {
                    let mut locked = cursor_locked.borrow_mut();

                    if (e.state, e.button)
                        == (Some(ElementState::Released), Some(MouseButton::Left))
                    {
                        if !*locked {
                            let _ = window
                                .set_cursor_grab(CursorGrabMode::Locked)
                                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
                            window.set_cursor_visible(false);
                            *locked = true;
                        }
                    } else if (e.state, e.button) == (None, None) && *locked {
                        let mut game = game_event.borrow_mut();
                        game.camera.rotate(
                            (-e.delta[0]) * 0.002_f64,
                            (-e.delta[1]) * 0.002_f64,
                            0.0,
                        );
                        Self::update_camera_velocity(&mut game, &pressed_keys.borrow());
                    }
                });
        }
        {
            let game_event = Rc::clone(&self.game);
            let window = Arc::clone(&self.window);
            let cursor_locked = Rc::clone(&self.cursor_locked);
            let pressed_keys = Rc::clone(&self.pressed_keys);

            self.eventbus
                .borrow_mut()
                .subscribe(move |e: &events::KeyboardEvent| {
                    if e.logical_key == Key::Named(NamedKey::Escape)
                        && e.state == ElementState::Pressed
                    {
                        let mut locked = cursor_locked.borrow_mut();
                        if *locked {
                            let _ = window.set_cursor_grab(CursorGrabMode::None);
                            window.set_cursor_visible(true);
                            *locked = false;

                            let mut keys = pressed_keys.borrow_mut();
                            keys.clear();
                            game_event.borrow_mut().camera.properties.velocity = Vector3::zeros();
                        }
                        return;
                    }

                    if let PhysicalKey::Code(code) = e.physical_key {
                        let mut keys = pressed_keys.borrow_mut();
                        match e.state {
                            ElementState::Pressed => {
                                keys.insert(code);
                            }
                            ElementState::Released => {
                                keys.remove(&code);
                            }
                        }

                        let mut game = game_event.borrow_mut();
                        Self::update_camera_velocity(&mut game, &keys);
                    }
                });
        }
    }
}