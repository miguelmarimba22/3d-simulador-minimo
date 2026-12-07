use glium::{
    Program, Surface, VertexBuffer, glutin::surface::WindowSurface, implement_vertex, index::NoIndices, winit::window::Window,
};

use crate::core::{Game, eventbus::EventBus, objects::*};

use std::{cell::RefCell, rc::Rc, sync::Arc};

implement_vertex!(Vertex, position, color);

const VERTEX_SHADER_SRC: &'static str = include_str!("../../shaders/shader.vert");
const FRAGMENT_SHADER_SRC: &'static str = include_str!("../../shaders/shader.frag");

#[warn(unused)]
pub struct GraphicsEngine {
    eventbus: Rc<RefCell<EventBus>>,
    game: Rc<RefCell<Game>>,
    window: Arc<Window>,
    display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    vertex_buffer: Option<VertexBuffer<Vertex>>,
    indices: Option<NoIndices>,
    program: Option<Program>,
}

impl GraphicsEngine {
    pub fn new(eventbus: Rc<RefCell<EventBus>>,
        game: Rc<RefCell<Game>>,
        window: Arc<Window>,
        display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    ) -> Self {
        Self {
            eventbus,
            game,
            window: window,
            display: display,
            vertex_buffer: None,
            indices: None,
            program: None,
        }
    }

    pub fn init(&mut self) {
        self.program = Some(
            glium::Program::from_source(
                &*self.display,
                VERTEX_SHADER_SRC,
                FRAGMENT_SHADER_SRC,
                None,
            )
            .unwrap(),
        );
    }

    pub fn tick(&mut self) {
        let mut target = self.display.draw();
        target.clear_color_and_depth((0.0, 0.0, 0.0, 1.0), 1.0);

        if let Some(prog) = &self.program {
            let mut game = self.game.borrow_mut();
            let view_mat: [[f32; 4]; 4] = game.camera.calculate_view_matrix().into();
            let proj_mat: [[f32; 4]; 4] = game.camera.calculate_projmatrix().into();

            for obj in &mut game.scene.objects {
                let model_mat: [[f32; 4]; 4] = obj.calculate_modelmatrix().into();
                let uniforms = glium::uniform! {
                    model: model_mat,
                    view: view_mat,
                    proj: proj_mat
                };

                if self.vertex_buffer.is_none() {
                    self.vertex_buffer = Some(glium::VertexBuffer::new(&*self.display, obj.mesh.return_vertices()).unwrap());
                    self.indices = Some(glium::index::NoIndices(glium::index::PrimitiveType::TrianglesList));
                }

                if let (Some(vb), Some(idx)) = (&self.vertex_buffer, &self.indices) {
                    let params = glium::DrawParameters {
                        depth: glium::Depth {
                            test: glium::draw_parameters::DepthTest::IfLess,
                            write: true,
                            ..Default::default()
                        },
                        backface_culling: glium::BackfaceCullingMode::CullClockwise,
                        ..Default::default()
                    };
                    target.draw(vb, idx, prog, &uniforms, &params).unwrap();
                }
            }
        }

        target.finish().unwrap();
    }
}
