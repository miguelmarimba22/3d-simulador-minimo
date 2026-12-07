pub mod eventbus;
pub mod graphics_engine;
pub mod objects;
pub mod physics_engine;

use std::{
    cell::RefCell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
    vec,
};

use glium::{
    glutin::surface::WindowSurface,
    winit::{
        self,
        event::{DeviceEvent, ElementState, Event, MouseButton, WindowEvent},
        event_loop::EventLoop,
        window::{CursorGrabMode, Window},
    },
};

use eventbus::EventBus;
use graphics_engine::GraphicsEngine;
use nalgebra::Vector3;
use physics_engine::PhysicsEngine;

use crate::core::{
    eventbus::WindowResizeEvent,
    objects::{Camera, Mesh, Properties, Vertex},
};

pub struct App {
    eventbus: Rc<RefCell<EventBus>>,
    game: Rc<RefCell<Game>>,
    cursor_locked: bool,
    event_loop: EventLoop<()>,
    window: Arc<Window>,
    display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    graphics_engine: graphics_engine::GraphicsEngine,
    physics_engine: physics_engine::PhysicsEngine,
}
pub struct Game {
    pub camera: Camera,
    pub scene: Scene,
}

pub struct Scene {
    pub size: [u32; 2],
    pub objects: Vec<Box<objects::Object>>,
}

impl Game {
    fn new() -> Self {
        Self {
            camera: Camera::new(Properties {
                position: Vector3::new(0.0, 0.0, 3.0),
                velocity: Vector3::zeros(),
                acceleration: Vector3::zeros(),

                rotation: Vector3::zeros(),
                angular_velocity: Vector3::zeros(),
                angular_acceleration: Vector3::zeros(),

                size: 1.0,
            }),
            scene: Scene::new(),
        }
    }
}

impl Scene {
    fn new() -> Self {
        Self {
            size: [0, 0],
            objects: vec![],
        }
    }

    fn init(&mut self, new_size: [u32; 2]) {
        self.size = new_size.clone();
    }

    fn put_obj_in_scene(&mut self, obj: Box<objects::Object>) {
        self.objects.push(obj);
    }

    fn resize(&mut self, new_size: [u32; 2]) {
        self.size = new_size.clone();
    }
}

impl App {
    pub fn new() -> Self {
        let eventbus = Rc::new(RefCell::new(EventBus::new()));
        let game = Rc::new(RefCell::new(Game::new()));
        let event_loop = winit::event_loop::EventLoop::builder().build().unwrap();

        let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
            .with_title("Simulador em Rust")
            .build(&event_loop);

        let arc_w = Arc::new(window);
        let arc_d = Arc::new(display);

        let graphics_engine =
            GraphicsEngine::new(eventbus.clone(), game.clone(), arc_w.clone(), arc_d.clone());

        let physics_engine = PhysicsEngine::new(eventbus.clone(), game.clone());

        Self {
            eventbus,
            game,
            cursor_locked: false,
            event_loop,
            window: arc_w,
            display: arc_d,
            graphics_engine,
            physics_engine,
        }
    }

    pub fn init(&mut self) {
        let game = Rc::clone(&self.game);

        let mut eventbus = self.eventbus.borrow_mut();

        let game_event = Rc::clone(&game);

        self.game.borrow_mut().scene.init([
            self.window.inner_size().width,
            self.window.inner_size().height,
        ]);

        eventbus.subscribe(move |e: &eventbus::WindowResizeEvent| {
            let mut game = game_event.borrow_mut();
            game.camera.resize([e.new_size[0], e.new_size[1]]);
            game.scene.resize([e.new_size[0], e.new_size[1]]);
        });

        self.graphics_engine.init();

        let mesh = Mesh::new(vec![
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.0, 1.0, 1.0, 1.0],
            },
        ]);

        let obj = objects::Object::new(
            Properties {
                position: Vector3::zeros(),
                velocity: Vector3::zeros(),
                acceleration: Vector3::zeros(),

                rotation: Vector3::zeros(),
                angular_velocity: Vector3::new(20.0_f64.to_radians(), 15.0_f64.to_radians(), 0.0),
                angular_acceleration: Vector3::zeros(),

                size: 0.5,
            },
            mesh,
        );

        game.borrow_mut().scene.put_obj_in_scene(obj);
    }

    pub fn loop_game(mut self) {
        let fixed_dt = Duration::from_secs_f64(1.0 / 60.0);
        let max_frame_time = Duration::from_millis(250);

        let mut previous_time = Instant::now();
        let mut accumulator = Duration::ZERO;

        let _ = self.event_loop.run(move |ev, window_target| {
            match ev {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => window_target.exit(),
                    WindowEvent::RedrawRequested => {
                        self.graphics_engine.tick();
                    }
                    WindowEvent::Resized(new_size) => {
                        self.eventbus.borrow_mut().publish(WindowResizeEvent {
                            new_size: [
                                self.window.inner_size().width,
                                self.window.inner_size().height,
                            ],
                        });
                    }
                    WindowEvent::MouseInput {
                        state: ElementState::Pressed,
                        button: MouseButton::Left,
                        ..
                    } => {
                        if !self.cursor_locked {
                            let _ = self
                                .window
                                .set_cursor_grab(CursorGrabMode::Locked)
                                .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined));
                            self.window.set_cursor_visible(false);
                            self.cursor_locked = true;
                        }
                    }
                    _ => (),
                },
                Event::DeviceEvent {
                    event: DeviceEvent::MouseMotion { delta: (dx, dy) },
                    ..
                } => {
                    if self.cursor_locked {
                        let mut game = self.game.borrow_mut();
                        game.camera
                            .rotate((-dx as f32) * 0.002_f32, (-dy as f32) * 0.002_f32);
                    }
                }
                Event::AboutToWait => {
                    self.eventbus.borrow_mut().process();
                    let current_time = Instant::now();
                    let mut frame_time = current_time - previous_time;
                    previous_time = current_time;

                    if frame_time > max_frame_time {
                        frame_time = max_frame_time;
                    }

                    accumulator += frame_time;

                    while accumulator >= fixed_dt {
                        self.physics_engine.update(fixed_dt.as_secs_f64());
                        accumulator -= fixed_dt;
                    }

                    self.window.request_redraw();
                }
                _ => (),
            };
        });
    }
}
