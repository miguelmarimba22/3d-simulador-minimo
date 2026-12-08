use std::{cell::RefCell, rc::Rc, sync::Arc};

use glium::winit::{
    event::{ElementState, MouseButton},
    keyboard::{Key, NamedKey},
    window::{CursorGrabMode, Window},
};

use crate::core::{Game, eventbus};

pub struct InputSystem {
    eventbus: Rc<RefCell<eventbus::EventBus>>,
    game: Rc<RefCell<Game>>,
    window: Arc<Window>,

    // Wrap in Rc<RefCell<bool>> so it can be shared and mutated inside the callback
    cursor_locked: Rc<RefCell<bool>>,
}

impl InputSystem {
    pub fn new(
        eventbus: Rc<RefCell<eventbus::EventBus>>,
        game: Rc<RefCell<Game>>,
        window: Arc<Window>,
    ) -> Self {
        Self {
            eventbus,
            game,
            window,
            cursor_locked: Rc::new(RefCell::new(false)),
        }
    }

    pub fn init(&mut self) {
        {
            let game_event = Rc::clone(&self.game);
            let window = Arc::clone(&self.window);
            let cursor_locked = Rc::clone(&self.cursor_locked);

            self.eventbus
                .borrow_mut()
                .subscribe(move |e: &eventbus::MouseEvent| {
                    let mut _game = game_event.borrow_mut();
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
                    } else if (e.state, e.button) == (None, None) {
                        if *locked {
                            _game.camera.rotate(
                                (-e.delta[0] as f32) * 0.002_f32,
                                (-e.delta[1] as f32) * 0.002_f32,
                            );
                        }
                    }
                });
        }
        {
            let window = Arc::clone(&self.window);
            let cursor_locked = Rc::clone(&self.cursor_locked);

            self.eventbus
                .borrow_mut()
                .subscribe(move |e: &eventbus::KeyboardEvent| {
                    let mut locked = cursor_locked.borrow_mut();

                    if e.logical_key == Key::Named(NamedKey::Escape) {
                        if *locked {
                            let _ = window.set_cursor_grab(CursorGrabMode::None);
                            window.set_cursor_visible(true);
                            *locked = false;
                        }
                    }
                });
        }
    }
}
