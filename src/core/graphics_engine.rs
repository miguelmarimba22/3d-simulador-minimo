use glium::{
    Program, Surface, glutin::surface::WindowSurface, implement_vertex, winit::window::Window,
};

use crate::core::{Game, objects::*};

use std::{cell::RefCell, rc::Rc, sync::Arc};

implement_vertex!(Vertex, position, color);

const VERTEX_SHADER_SRC: &'static str = include_str!("../../shaders/shader.vert");
const FRAGMENT_SHADER_SRC: &'static str = include_str!("../../shaders/shader.frag");

#[warn(unused)]
pub struct GraphicsEngine {
    game: Rc<RefCell<Game>>,
    window: Arc<Window>,
    display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    program: Option<Program>,
}

impl GraphicsEngine {
    pub fn new(
        game: Rc<RefCell<Game>>,
        window: Arc<Window>,
        display: Arc<glium::backend::glutin::Display<WindowSurface>>,
    ) -> Self {
        Self {
            game,
            window: window,
            display: display,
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

    pub fn tick(&self) {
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

                if obj.mesh.vertex_buffer.is_none() {
                    obj.mesh.create_vertexbuffer(&self.display);
                }

                if let (Some(vb), Some(idx)) = (&obj.mesh.vertex_buffer, &obj.mesh.indices) {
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
