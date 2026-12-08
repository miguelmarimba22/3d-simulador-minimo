use std::{cell::RefCell, rc::Rc};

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

    pub size: f64,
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

#[derive(Clone)]
pub struct Mesh {
    vertices: Vec<Vertex>,
}

pub struct Camera {
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub properties: Properties,
}

impl Camera {
    pub fn new(prop: Properties) -> Self {
        Self {
            fov: 70.0_f32.to_radians(),
            aspect: 0.0,
            near: 0.1,
            far: 1000.0,
            properties: prop,
        }
    }

    pub fn forward(&self) -> Vector3<f32> {
        Vector3::new(
            -self.properties.rotation[0].sin() as f32 * self.properties.rotation[1].cos() as f32,
            self.properties.rotation[1].sin() as f32,
            -self.properties.rotation[0].cos() as f32 * self.properties.rotation[1].cos() as f32,
        )
        .normalize()
    }

    pub fn up(&self) -> Vector3<f32> {
        let forward = Unit::new_normalize(self.forward());
        let roll_angle = self.properties.rotation[2] as f32;

        let roll_quat = UnitQuaternion::from_axis_angle(&forward, roll_angle);
        (roll_quat * Vector3::y()).normalize()
    }

    pub fn right(&self) -> Vector3<f32> {
        self.forward().cross(&self.up()).normalize()
    }

    pub fn rotate(&mut self, delta_yaw: f64, delta_pitch: f64, delta_roll: f64) {
        let max_pitch = 89.0_f64.to_radians();

        self.properties.rotation[0] += delta_yaw;
        self.properties.rotation[1] =
            (self.properties.rotation[1] + delta_pitch).clamp(-max_pitch, max_pitch);
        self.properties.rotation[2] += delta_roll;
    }

    pub fn calculate_view_matrix(&self) -> Matrix4<f32> {
        let pos = Point3::from(self.properties.position.cast::<f32>());
        let target = pos + self.forward();

        Isometry3::look_at_rh(&pos, &target, &self.up()).to_homogeneous()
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
    pub mesh: Rc<RefCell<Mesh>>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self { vertices: vertices }))
    }

    pub fn return_vertices(&self) -> &Vec<Vertex> {
        &self.vertices
    }
}

impl Object {
    pub fn new(properties: Properties, mesh: Rc<RefCell<Mesh>>) -> Box<Self> {
        Box::new(Self { properties, mesh })
    }

    pub fn calculate_modelmatrix(&self) -> Matrix4<f32> {
        Similarity3::new(
            self.properties.position.cast::<f32>(),
            UnitQuaternion::from_euler_angles(
                self.properties.rotation.x as f32,
                self.properties.rotation.y as f32,
                self.properties.rotation.z as f32,
            )
            .scaled_axis(),
            self.properties.size as f32,
        )
        .to_homogeneous()
    }
}
