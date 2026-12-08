pub mod events;
pub mod graphics_engine;
pub mod input_system;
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
        event::{DeviceEvent, Event, KeyEvent, WindowEvent},
        event_loop::EventLoop,
        window::Window,
    },
};

use events::EventBus;
use graphics_engine::GraphicsEngine;
use nalgebra::Vector3;
use physics_engine::PhysicsEngine;

use crate::core::{
    events::{MouseEvent, WindowResizeEvent},
    input_system::InputSystem,
    objects::{Camera, Mesh, Properties, Vertex},
};

pub struct App {
    eventbus: Rc<RefCell<EventBus>>,
    game: Rc<RefCell<Game>>,
    event_loop: EventLoop<()>,
    window: Arc<Window>,
    display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    graphics_engine: graphics_engine::GraphicsEngine,
    physics_engine: physics_engine::PhysicsEngine,
    input_system: input_system::InputSystem,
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

        let input_system = InputSystem::new(eventbus.clone(), game.clone(), arc_w.clone());

        Self {
            eventbus,
            game,
            event_loop,
            window: arc_w,
            display: arc_d,
            graphics_engine,
            physics_engine,
            input_system,
        }
    }

    pub fn init(&mut self) {
        let game = Rc::clone(&self.game);

        {
            let mut eventbus = self.eventbus.borrow_mut();

            let game_event = Rc::clone(&game);

            self.game.borrow_mut().scene.init([
                self.window.inner_size().width,
                self.window.inner_size().height,
            ]);

            eventbus.subscribe(move |e: &events::WindowResizeEvent| {
                let mut game = game_event.borrow_mut();
                game.camera.resize([e.new_size[0], e.new_size[1]]);
                game.scene.resize([e.new_size[0], e.new_size[1]]);
            });
        }

        self.graphics_engine.init();

        self.input_system.init();

        let mesh = Mesh::new(vec![
            // Face 1
            Vertex {
                position: [-0.525731, 0.850651, 0.000000],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, 0.525731],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, 0.850651],
                color: [1.0, 0.0, 0.0, 1.0],
            },
            // Face 2
            Vertex {
                position: [-0.525731, 0.850651, 0.000000],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, 0.850651],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.525731, 0.850651, 0.000000],
                color: [0.0, 1.0, 0.0, 1.0],
            },
            // Face 3
            Vertex {
                position: [-0.525731, 0.850651, 0.000000],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [0.525731, 0.850651, 0.000000],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, -0.850651],
                color: [0.0, 0.0, 1.0, 1.0],
            },
            // Face 4
            Vertex {
                position: [-0.525731, 0.850651, 0.000000],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, -0.850651],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, -0.525731],
                color: [1.0, 1.0, 0.0, 1.0],
            },
            // Face 5
            Vertex {
                position: [-0.525731, 0.850651, 0.000000],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, -0.525731],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, 0.525731],
                color: [1.0, 0.0, 1.0, 1.0],
            },
            // Face 6
            Vertex {
                position: [0.525731, 0.850651, 0.000000],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, 0.850651],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, 0.525731],
                color: [0.0, 1.0, 1.0, 1.0],
            },
            // Face 7
            Vertex {
                position: [0.000000, 0.525731, 0.850651],
                color: [1.0, 0.5, 0.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, 0.525731],
                color: [1.0, 0.5, 0.0, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, 0.850651],
                color: [1.0, 0.5, 0.0, 1.0],
            },
            // Face 8
            Vertex {
                position: [-0.850651, 0.000000, 0.525731],
                color: [0.5, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, -0.525731],
                color: [0.5, 0.0, 1.0, 1.0],
            },
            Vertex {
                position: [-0.525731, -0.850651, 0.000000],
                color: [0.5, 0.0, 1.0, 1.0],
            },
            // Face 9
            Vertex {
                position: [-0.850651, 0.000000, -0.525731],
                color: [0.0, 0.5, 1.0, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, -0.850651],
                color: [0.0, 0.5, 1.0, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, -0.850651],
                color: [0.0, 0.5, 1.0, 1.0],
            },
            // Face 10
            Vertex {
                position: [0.000000, 0.525731, -0.850651],
                color: [0.5, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.525731, 0.850651, 0.000000],
                color: [0.5, 1.0, 0.0, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, -0.525731],
                color: [0.5, 1.0, 0.0, 1.0],
            },
            // Face 11
            Vertex {
                position: [0.525731, -0.850651, 0.000000],
                color: [1.0, 0.0, 0.5, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, 0.525731],
                color: [1.0, 0.0, 0.5, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, 0.850651],
                color: [1.0, 0.0, 0.5, 1.0],
            },
            // Face 12
            Vertex {
                position: [0.525731, -0.850651, 0.000000],
                color: [0.0, 1.0, 0.5, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, 0.850651],
                color: [0.0, 1.0, 0.5, 1.0],
            },
            Vertex {
                position: [-0.525731, -0.850651, 0.000000],
                color: [0.0, 1.0, 0.5, 1.0],
            },
            // Face 13
            Vertex {
                position: [0.525731, -0.850651, 0.000000],
                color: [0.8, 0.2, 0.2, 1.0],
            },
            Vertex {
                position: [-0.525731, -0.850651, 0.000000],
                color: [0.8, 0.2, 0.2, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, -0.850651],
                color: [0.8, 0.2, 0.2, 1.0],
            },
            // Face 14
            Vertex {
                position: [0.525731, -0.850651, 0.000000],
                color: [0.2, 0.8, 0.2, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, -0.850651],
                color: [0.2, 0.8, 0.2, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, -0.525731],
                color: [0.2, 0.8, 0.2, 1.0],
            },
            // Face 15
            Vertex {
                position: [0.525731, -0.850651, 0.000000],
                color: [0.2, 0.2, 0.8, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, -0.525731],
                color: [0.2, 0.2, 0.8, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, 0.525731],
                color: [0.2, 0.2, 0.8, 1.0],
            },
            // Face 16
            Vertex {
                position: [0.000000, -0.525731, 0.850651],
                color: [0.8, 0.8, 0.2, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, 0.525731],
                color: [0.8, 0.8, 0.2, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, 0.850651],
                color: [0.8, 0.8, 0.2, 1.0],
            },
            // Face 17
            Vertex {
                position: [-0.525731, -0.850651, 0.000000],
                color: [0.8, 0.2, 0.8, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, 0.850651],
                color: [0.8, 0.2, 0.8, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, 0.525731],
                color: [0.8, 0.2, 0.8, 1.0],
            },
            // Face 18
            Vertex {
                position: [0.000000, -0.525731, -0.850651],
                color: [0.2, 0.8, 0.8, 1.0],
            },
            Vertex {
                position: [-0.525731, -0.850651, 0.000000],
                color: [0.2, 0.8, 0.8, 1.0],
            },
            Vertex {
                position: [-0.850651, 0.000000, -0.525731],
                color: [0.2, 0.8, 0.8, 1.0],
            },
            // Face 19
            Vertex {
                position: [0.850651, 0.000000, -0.525731],
                color: [0.9, 0.6, 0.3, 1.0],
            },
            Vertex {
                position: [0.000000, -0.525731, -0.850651],
                color: [0.9, 0.6, 0.3, 1.0],
            },
            Vertex {
                position: [0.000000, 0.525731, -0.850651],
                color: [0.9, 0.6, 0.3, 1.0],
            },
            // Face 20
            Vertex {
                position: [0.850651, 0.000000, 0.525731],
                color: [0.3, 0.6, 0.9, 1.0],
            },
            Vertex {
                position: [0.850651, 0.000000, -0.525731],
                color: [0.3, 0.6, 0.9, 1.0],
            },
            Vertex {
                position: [0.525731, 0.850651, 0.000000],
                color: [0.3, 0.6, 0.9, 1.0],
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

                size: 1.0,
            },
            mesh.clone(),
        );

        let obj2 = objects::Object::new(
            Properties {
                position: Vector3::new(3.0, 0.0, 0.0),
                velocity: Vector3::zeros(),
                acceleration: Vector3::zeros(),

                rotation: Vector3::zeros(),
                angular_velocity: Vector3::new(20.0_f64.to_radians(), 15.0_f64.to_radians(), 0.0),
                angular_acceleration: Vector3::zeros(),

                size: 1.0,
            },
            mesh.clone(),
        );

        game.borrow_mut().scene.put_obj_in_scene(obj);
        game.borrow_mut().scene.put_obj_in_scene(obj2);
    }

    pub fn loop_game(mut self) {
        let fixed_dt = Duration::from_secs_f64(1.0 / 60.0);
        let max_frame_time = Duration::from_millis(250);

        let mut previous_time = Instant::now();
        let mut accumulator = Duration::ZERO;

        let _ = self.event_loop.run(move |ev, window_target| {
            match ev {
                Event::WindowEvent { event, .. } => {
                    match event {
                        WindowEvent::CloseRequested => window_target.exit(),
                        WindowEvent::RedrawRequested => {
                            self.graphics_engine.tick();
                        }
                        WindowEvent::Resized(_new_size) => {
                            self.eventbus.borrow_mut().dispatch(WindowResizeEvent {
                                new_size: [
                                    self.window.inner_size().width,
                                    self.window.inner_size().height,
                                ],
                            });
                        }
                        WindowEvent::MouseInput { state, button, .. } => {
                            self.eventbus.borrow_mut().publish(MouseEvent {
                                state: Some(state),
                                button: Some(button),

                                delta: [0.0, 0.0],
                            });
                        }
                        WindowEvent::KeyboardInput {
                            event:
                                KeyEvent {
                                    physical_key,
                                    logical_key,
                                    text,
                                    location,
                                    state,
                                    repeat,
                                    ..
                                },
                            ..
                        } => {
                            self.eventbus.borrow_mut().publish(events::KeyboardEvent {
                                physical_key,
                                logical_key,
                                state,
                                text,
                                repeat,
                                location,
                            });
                        }
                        _ => (),
                    }
                }
                Event::DeviceEvent {
                    event: DeviceEvent::MouseMotion { delta: (dx, dy) },
                    ..
                } => {
                    self.eventbus.borrow_mut().publish(MouseEvent {
                        state: None,
                        button: None,

                        delta: [dx, dy],
                    });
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
