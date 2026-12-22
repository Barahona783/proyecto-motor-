use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    position: Vec2,
    zoom: f32,
    rotation: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec2::default(),
            zoom: 1.0,
            rotation: 0.0,
        }
    }
}

impl Camera {
    pub fn position(&self) -> Vec2 {
        self.position
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn rotation(&self) -> f32 {
        self.rotation
    }

    pub fn set_position(&mut self, position: Vec2) -> Result<(), RenderError> {
        if !position.x.is_finite() || !position.y.is_finite() {
            return Err(RenderError::InvalidCamera);
        }
        self.position = position;
        Ok(())
    }

    pub fn set_zoom(&mut self, zoom: f32) -> Result<(), RenderError> {
        if !zoom.is_finite() || zoom <= 0.0 {
            return Err(RenderError::InvalidCamera);
        }
        self.zoom = zoom;
        Ok(())
    }

    pub fn set_rotation(&mut self, rotation: f32) -> Result<(), RenderError> {
        if !rotation.is_finite() {
            return Err(RenderError::InvalidCamera);
        }
        self.rotation = rotation;
        Ok(())
    }

    pub fn world_to_screen(&self, point: Vec2, viewport: Vec2) -> Vec2 {
        let dx = point.x - self.position.x;
        let dy = point.y - self.position.y;
        let cos = self.rotation.cos();
        let sin = self.rotation.sin();
        Vec2 {
            x: (dx * cos - dy * sin) * self.zoom + viewport.x * 0.5,
            y: (dx * sin + dy * cos) * self.zoom + viewport.y * 0.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawSpace {
    World,
    Screen,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand {
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: String,
        selected: bool,
        space: DrawSpace,
    },
    Text {
        text: String,
        x: f32,
        y: f32,
        color: String,
        space: DrawSpace,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    InvalidCamera,
    UnknownLayer(String),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCamera => {
                write!(formatter, "camera values must be finite and zoom positive")
            }
            Self::UnknownLayer(layer) => write!(formatter, "render layer {layer:?} does not exist"),
        }
    }
}

impl std::error::Error for RenderError {}

struct RenderLayer {
    z_index: i32,
    visible: bool,
    commands: Vec<DrawCommand>,
}

pub struct RenderPipeline {
    pub camera: Camera,
    layers: BTreeMap<String, RenderLayer>,
}

impl Default for RenderPipeline {
    fn default() -> Self {
        let mut pipeline = Self {
            camera: Camera::default(),
            layers: BTreeMap::new(),
        };
        pipeline.create_layer("background", -10, true);
        pipeline.create_layer("world", 0, true);
        pipeline.create_layer("ui", 100, true);
        pipeline
    }
}

impl RenderPipeline {
    pub fn create_layer(&mut self, id: impl Into<String>, z_index: i32, visible: bool) {
        self.layers.insert(
            id.into(),
            RenderLayer {
                z_index,
                visible,
                commands: Vec::new(),
            },
        );
    }

    pub fn set_layer_visible(&mut self, id: &str, visible: bool) -> Result<(), RenderError> {
        let layer = self
            .layers
            .get_mut(id)
            .ok_or_else(|| RenderError::UnknownLayer(id.into()))?;
        layer.visible = visible;
        Ok(())
    }

    pub fn submit(&mut self, layer: &str, command: DrawCommand) -> Result<(), RenderError> {
        let layer = self
            .layers
            .get_mut(layer)
            .ok_or_else(|| RenderError::UnknownLayer(layer.into()))?;
        if layer.visible {
            layer.commands.push(command);
        }
        Ok(())
    }

    pub fn render_frame(&mut self, viewport: Vec2) -> Vec<DrawCommand> {
        let mut layers = self.layers.iter_mut().collect::<Vec<_>>();
        layers.sort_by_key(|(_, layer)| layer.z_index);

        let mut output = Vec::new();
        for (_, layer) in layers {
            if layer.visible {
                output.extend(
                    layer
                        .commands
                        .iter()
                        .map(|command| transform(command, self.camera, viewport)),
                );
            }
            layer.commands.clear();
        }
        output
    }
}

fn transform(command: &DrawCommand, camera: Camera, viewport: Vec2) -> DrawCommand {
    match command {
        DrawCommand::Rect {
            x,
            y,
            width,
            height,
            color,
            selected,
            space: DrawSpace::World,
        } => {
            let center = camera.world_to_screen(Vec2 { x: *x, y: *y }, viewport);
            DrawCommand::Rect {
                x: center.x,
                y: center.y,
                width: width * camera.zoom,
                height: height * camera.zoom,
                color: color.clone(),
                selected: *selected,
                space: DrawSpace::Screen,
            }
        }
        DrawCommand::Text {
            text,
            x,
            y,
            color,
            space: DrawSpace::World,
        } => {
            let point = camera.world_to_screen(Vec2 { x: *x, y: *y }, viewport);
            DrawCommand::Text {
                text: text.clone(),
                x: point.x,
                y: point.y,
                color: color.clone(),
                space: DrawSpace::Screen,
            }
        }
        _ => command.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Camera, DrawCommand, DrawSpace, RenderError, RenderPipeline, Vec2};

    #[test]
    fn transforms_world_commands_and_clears_the_frame_queue() {
        let mut pipeline = RenderPipeline::default();
        pipeline
            .submit(
                "world",
                DrawCommand::Rect {
                    x: 10.0,
                    y: -5.0,
                    width: 20.0,
                    height: 10.0,
                    color: "#ffffff".into(),
                    selected: false,
                    space: DrawSpace::World,
                },
            )
            .unwrap();
        let frame = pipeline.render_frame(Vec2 { x: 100.0, y: 80.0 });

        assert!(matches!(
            &frame[0],
            DrawCommand::Rect {
                x: 60.0,
                y: 35.0,
                width: 20.0,
                height: 10.0,
                ..
            }
        ));
        assert!(pipeline.render_frame(Vec2 { x: 100.0, y: 80.0 }).is_empty());
    }

    #[test]
    fn rejects_invalid_camera_zoom_and_unknown_layers() {
        let mut camera = Camera::default();
        assert_eq!(camera.set_zoom(0.0), Err(RenderError::InvalidCamera));
        let mut pipeline = RenderPipeline::default();
        assert_eq!(
            pipeline.submit(
                "missing",
                DrawCommand::Text {
                    text: "x".into(),
                    x: 0.0,
                    y: 0.0,
                    color: "#fff".into(),
                    space: DrawSpace::Screen,
                }
            ),
            Err(RenderError::UnknownLayer("missing".into()))
        );
    }
}
