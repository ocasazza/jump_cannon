use glam::{Mat4, Vec3, Quat};
use winit::event::{ElementState, MouseButton, WindowEvent};

pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,

    // Mouse interaction state
    mouse_pressed: bool,
    last_mouse_pos: Option<(f32, f32)>,
    orbit_sensitivity: f32,
    zoom_sensitivity: f32,
}

impl Camera {
    pub fn new(position: Vec3, target: Vec3, up: Vec3, fov: f32, aspect: f32, near: f32, far: f32) -> Self {
        Self {
            position,
            target,
            up,
            fov,
            aspect,
            near,
            far,
            mouse_pressed: false,
            last_mouse_pos: None,
            orbit_sensitivity: 0.005,
            zoom_sensitivity: 0.1,
        }
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.position, self.target, self.up)
    }

    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov.to_radians(), self.aspect, self.near, self.far)
    }

    pub fn view_proj_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    pub fn handle_input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.mouse_pressed = *state == ElementState::Pressed;
                if !self.mouse_pressed {
                    self.last_mouse_pos = None;
                }
                true
            }
            WindowEvent::CursorMoved { position, .. } => {
                let pos = (position.x as f32, position.y as f32);

                if self.mouse_pressed {
                    if let Some(last_pos) = self.last_mouse_pos {
                        let delta_x = (pos.0 - last_pos.0) * self.orbit_sensitivity;
                        let delta_y = (pos.1 - last_pos.1) * self.orbit_sensitivity;

                        self.orbit(delta_x, delta_y);
                    }
                }

                self.last_mouse_pos = Some(pos);
                self.mouse_pressed
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let scroll = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => *y,
                    winit::event::MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.01,
                };

                self.zoom(scroll * self.zoom_sensitivity);
                true
            }
            _ => false,
        }
    }

    fn orbit(&mut self, delta_x: f32, delta_y: f32) {
        let offset = self.position - self.target;
        let radius = offset.length();

        // Convert to spherical coordinates
        let theta = offset.z.atan2(offset.x) - delta_x;
        let phi = (offset.y / radius).asin() + delta_y;
        let phi = phi.clamp(-1.5, 1.5); // Limit vertical rotation

        // Convert back to cartesian
        self.position = self.target + Vec3::new(
            radius * phi.cos() * theta.cos(),
            radius * phi.sin(),
            radius * phi.cos() * theta.sin(),
        );
    }

    fn zoom(&mut self, delta: f32) {
        let direction = (self.target - self.position).normalize();
        self.position += direction * delta * (self.position - self.target).length() * 0.1;

        // Prevent zooming too close
        let min_distance = 1.0;
        if (self.position - self.target).length() < min_distance {
            self.position = self.target - direction * min_distance;
        }
    }

    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect;
    }

    pub fn set_aspect_ratio(&mut self, aspect: f32) {
        self.aspect = aspect;
    }

    pub fn frame_graph(&mut self, center: Vec3, radius: f32) {
        self.target = center;
        self.position = center + Vec3::new(0.0, 0.0, radius * 2.0);
    }
}
