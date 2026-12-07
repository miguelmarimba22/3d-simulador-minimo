use std::sync::Arc;

use glium::{VertexBuffer, glutin::surface::WindowSurface, index::NoIndices};
use nalgebra::*;

#[derive(Copy, Clone)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

pub struct Properties {
    pub position: Vector3<f64>,
    pub velocity: Vector3<f64>,
    pub acceleration: Vector3<f64>,

    pub rotation: Vector3<f64>,
    pub angular_velocity: Vector3<f64>,
    pub angular_acceleration: Vector3<f64>,

    pub size: f64
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            acceleration: Vector3::zeros(),
            rotation: Vector3::zeros(),
            angular_velocity: Vector3::zeros(),
            angular_acceleration: Vector3::zeros(),
            size: 1.0,
        }
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub vertex_buffer: Option<VertexBuffer<Vertex>>,
    pub indices: Option<NoIndices>,
}

pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub properties: Properties,
}

impl Camera {   
    pub fn new(prop: Properties) -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            fov: 70.0_f32.to_radians(),
            aspect: 0.0,
            near: 0.1,
            far: 1000.0,
            properties: prop,
        }
    }

    pub fn forward(&self) -> Vector3<f32> {
        Vector3::new(
            -self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos()
        ).normalize()
    }

    pub fn right(&self) -> Vector3<f32> {
        self.forward().cross(&Vector3::y()).normalize()
    }

    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32) {
        let max_pitch = 89.0_f32.to_radians();

        self.yaw += delta_yaw;
        self.pitch = (self.pitch + delta_pitch).clamp(-max_pitch, max_pitch);
    }

    pub fn calculate_view_matrix(&self) -> Matrix4<f32> {
        let target = self.properties.position.cast::<f32>() + self.forward();
        Isometry3::look_at_rh(
            &Point3::from(self.properties.position.cast::<f32>()),
            &Point3::from(target),
            &Vector3::y()
        ).to_homogeneous()
    }

    pub fn calculate_projmatrix(&self) -> Matrix4<f32> {
        Perspective3::<f32>::new(self.aspect, self.fov, self.near, self.far).into_inner()
    }

    pub fn resize(&mut self, new_size: [u32; 2]) {
        self.aspect = new_size[0] as f32 / new_size[1] as f32;
    }
}

pub struct Object {
    pub properties: Properties,
    pub mesh: Mesh,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>) -> Self {
        Self {
            vertices: vertices,
            vertex_buffer: None,
            indices: None,
        }
    }

    pub fn create_vertexbuffer(
        &mut self,
        display: &Arc<glium::backend::glutin::Display<WindowSurface>>,
    ) {
        if self.vertex_buffer.is_none() {
            self.vertex_buffer =
                Some(glium::VertexBuffer::new(&*display.as_ref(), &self.vertices).unwrap());
        }

        if self.indices.is_none() {
            self.indices = Some(glium::index::NoIndices(
                glium::index::PrimitiveType::TrianglesList,
            ));
        }
    }
}

impl Object {
    pub fn new(properties: Properties, mesh: Mesh) -> Box<Self> {
        Box::new(Self { properties, mesh })
    }

    pub fn calculate_modelmatrix(&self) -> Matrix4<f32> {
        Similarity3::new(self.properties.position.cast::<f32>(), UnitQuaternion::from_euler_angles(self.properties.rotation.x as f32, self.properties.rotation.y as f32, self.properties.rotation.z as f32).scaled_axis(), self.properties.size as f32).to_homogeneous()
    }
}
