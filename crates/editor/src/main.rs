use eframe::egui;
use motor_engine_core::game_loop::GameLoopConfig;
use motor_engine_core::render::{DrawCommand, DrawSpace, RenderPipeline, Vec2};
use motor_engine_core::runtime::EngineRuntime;
use motor_engine_core::scene::{SceneBlueprint, SceneTransitionError};
use motor_engine_core::world::{Entity, WorldError};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

const START_SCENE: &str = r##"{
  "schemaVersion": 1,
  "sceneId": "start",
  "requiredAssets": [],
  "zones": [
    {"id":"world","label":"World","x":0,"y":0,"width":800,"height":600}
  ],
  "entities": [
    {
      "uid":"player",
      "name":"Player",
      "tags":["actor"],
      "components":{
        "Transform":{"x":0,"y":0,"z":0},
        "Visual":{"color":"#4fa3e3","width":48,"height":48}
      }
    },
    {
      "uid":"prop-1",
      "name":"Prop",
      "tags":["prop"],
      "components":{
        "Transform":{"x":120,"y":80,"z":0},
        "Visual":{"color":"#e0a838","width":64,"height":64}
      }
    }
  ]
}"##;

struct EditorApp {
    runtime: EngineRuntime,
    renderer: RenderPipeline,
    scene_path: String,
    plugin_path: String,
    status: String,
    selected_entity: Option<String>,
    selected_plugin: Option<String>,
    show_data: bool,
    next_entity: u64,
    last_frame: Instant,
}

impl EditorApp {
    fn new() -> Self {
        let mut runtime = EngineRuntime::new(Some(256 * 1024 * 1024), GameLoopConfig::default())
            .expect("editor game loop configuration is valid");
        runtime
            .set_scene_json(START_SCENE)
            .expect("built-in editor scene must satisfy the scene schema");
        runtime.start();
        Self {
            runtime,
            renderer: RenderPipeline::default(),
            scene_path: "scene.json".into(),
            plugin_path: String::new(),
            status: "Native editor ready (Rust + egui/wgpu).".into(),
            selected_entity: Some("player".into()),
            selected_plugin: None,
            show_data: false,
            next_entity: 2,
            last_frame: Instant::now(),
        }
    }

    fn add_entity(&mut self) -> Result<(), WorldError> {
        let scene = self
            .runtime
            .scenes
            .active_mut()
            .expect("editor always has a scene");
        let uid = format!("entity-{}", self.next_entity);
        self.next_entity += 1;
        let mut components = BTreeMap::new();
        components.insert(
            "Transform".into(),
            BTreeMap::from([
                ("x".into(), json!(0)),
                ("y".into(), json!(0)),
                ("z".into(), json!(0)),
            ]),
        );
        components.insert(
            "Visual".into(),
            BTreeMap::from([
                ("color".into(), json!("#61afef")),
                ("width".into(), json!(48)),
                ("height".into(), json!(48)),
            ]),
        );
        scene.world.spawn(Entity {
            uid: uid.clone(),
            name: uid.clone(),
            tags: BTreeSet::new(),
            components,
        })?;
        self.selected_entity = Some(uid);
        Ok(())
    }

    fn save_scene(&mut self) {
        let Some(scene) = self.runtime.scenes.active() else {
            self.status = "There is no active scene to save.".into();
            return;
        };
        let mut blueprint = scene.blueprint.clone();
        blueprint.entities = scene.world.entities().cloned().collect();
        blueprint.zones = scene.world.zones().cloned().collect();
        match blueprint.to_json() {
            Ok(json) => match std::fs::write(&self.scene_path, json) {
                Ok(()) => self.status = format!("Saved {}", self.scene_path),
                Err(error) => self.status = format!("Could not save scene: {error}"),
            },
            Err(error) => self.status = format!("Scene data is invalid: {error}"),
        }
    }

    fn load_scene(&mut self) {
        let json = match std::fs::read_to_string(&self.scene_path) {
            Ok(json) => json,
            Err(error) => {
                self.status = format!("Could not read scene: {error}");
                return;
            }
        };
        match self.runtime.set_scene_json(&json) {
            Ok(()) => {
                self.selected_entity = None;
                self.status = format!("Loaded {}", self.scene_path);
            }
            Err(error) => {
                self.status = format!("Could not load scene: {}", transition_error(&error));
            }
        }
    }

    fn current_blueprint(&self) -> Option<SceneBlueprint> {
        let scene = self.runtime.scenes.active()?;
        let mut blueprint = scene.blueprint.clone();
        blueprint.entities = scene.world.entities().cloned().collect();
        blueprint.zones = scene.world.zones().cloned().collect();
        Some(blueprint)
    }

    fn draw_scene(&mut self, ui: &mut egui::Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click());
        let rect = response.rect;
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(27, 30, 36));

        let grid_step = 32.0;
        let grid = egui::Color32::from_rgb(49, 54, 64);
        let mut x = rect.left();
        while x < rect.right() {
            painter.line_segment(
                [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                egui::Stroke::new(0.5, grid),
            );
            x += grid_step;
        }
        let mut y = rect.top();
        while y < rect.bottom() {
            painter.line_segment(
                [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                egui::Stroke::new(0.5, grid),
            );
            y += grid_step;
        }

        if let Some(scene) = self.runtime.scenes.active() {
            for entity in scene.world.entities() {
                let transform = entity.components.get("Transform");
                let x = transform
                    .and_then(|component| component.get("x"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0) as f32;
                let y = transform
                    .and_then(|component| component.get("y"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0) as f32;
                let visual = entity.components.get("Visual");
                let width = visual
                    .and_then(|component| component.get("width"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(48.0) as f32;
                let height = visual
                    .and_then(|component| component.get("height"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(48.0) as f32;
                let color = visual
                    .and_then(|component| component.get("color"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("#61afef");
                let selected = self.selected_entity.as_deref() == Some(&entity.uid);
                let commands = [
                    DrawCommand::Rect {
                        x,
                        y,
                        width,
                        height,
                        color: color.to_owned(),
                        selected,
                        space: DrawSpace::World,
                    },
                    DrawCommand::Text {
                        text: entity.name.clone(),
                        x,
                        y: y + height * 0.5 + 6.0,
                        color: "#ffffff".into(),
                        space: DrawSpace::World,
                    },
                ];
                for command in commands {
                    if let Err(error) = self.renderer.submit("world", command) {
                        self.status = format!("Render submission failed: {error}");
                        return;
                    }
                }
            }
        }

        let frame = self.renderer.render_frame(Vec2 {
            x: rect.width(),
            y: rect.height(),
        });
        for command in frame {
            match command {
                DrawCommand::Rect {
                    x,
                    y,
                    width,
                    height,
                    color,
                    selected,
                    ..
                } => {
                    let Some(color) = parse_hex_color(&color) else {
                        self.status = format!("Unsupported entity color: {color}");
                        continue;
                    };
                    let center = rect.left_top() + egui::vec2(x, y);
                    let shape = egui::Rect::from_center_size(center, egui::vec2(width, height));
                    let stroke = if selected {
                        egui::Stroke::new(2.0, egui::Color32::YELLOW)
                    } else {
                        egui::Stroke::new(1.0, egui::Color32::BLACK)
                    };
                    painter.rect(shape, 3.0, color, stroke, egui::StrokeKind::Middle);
                }
                DrawCommand::Text {
                    text, x, y, color, ..
                } => {
                    let color = parse_hex_color(&color).unwrap_or(egui::Color32::WHITE);
                    painter.text(
                        rect.left_top() + egui::vec2(x, y),
                        egui::Align2::CENTER_TOP,
                        text,
                        egui::FontId::proportional(12.0),
                        color,
                    );
                }
            }
        }
    }

    fn draw_inspector(&mut self, ui: &mut egui::Ui) {
        let selected = self.selected_entity.clone();
        let Some(entity) = selected
            .as_deref()
            .and_then(|uid| {
                self.runtime
                    .scenes
                    .active()
                    .and_then(|scene| scene.world.entity(uid))
            })
            .cloned()
        else {
            ui.label("Select an entity to inspect it.");
            return;
        };

        ui.heading(&entity.name);
        ui.label(format!("ID: {}", entity.uid));
        ui.separator();
        ui.label(format!(
            "Tags: {}",
            entity.tags.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
        ui.separator();
        ui.label("Components");
        for (name, data) in entity.components {
            ui.collapsing(name, |ui| match serde_json::to_string_pretty(&data) {
                Ok(json) => {
                    ui.monospace(json);
                }
                Err(error) => {
                    ui.colored_label(egui::Color32::RED, error.to_string());
                }
            });
        }
        if ui.button("Delete entity").clicked() {
            if let Some(scene) = self.runtime.scenes.active_mut() {
                scene.world.despawn(&entity.uid);
            }
            self.selected_entity = None;
        }
    }
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let frame_delta = self.last_frame.elapsed().as_secs_f64();
        self.last_frame = Instant::now();
        if let Err(error) = self.runtime.tick(frame_delta, |_| {}, |_| {}) {
            self.status = format!("Runtime update failed: {error}");
        }

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading("Proyecto Motor");
                if ui.button("Add entity").clicked() {
                    self.status = match self.add_entity() {
                        Ok(()) => "Entity added.".into(),
                        Err(error) => format!("Could not add entity: {error}"),
                    };
                }
                if ui.button("Save").clicked() {
                    self.save_scene();
                }
                if ui.button("Load").clicked() {
                    self.load_scene();
                }
                ui.text_edit_singleline(&mut self.scene_path);
                ui.checkbox(&mut self.show_data, "JSON");
                ui.text_edit_singleline(&mut self.plugin_path);
                if ui.button("Load C++ plugin").clicked() {
                    match self.runtime.load_plugin(self.plugin_path.clone()) {
                        Ok(id) => {
                            self.selected_plugin = Some(id.to_owned());
                            self.status = format!("Loaded plugin {id}");
                        }
                        Err(error) => self.status = format!("Could not load plugin: {error}"),
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(if self.runtime.is_running() {
                    "Runtime running"
                } else {
                    "Runtime stopped"
                });
                if ui.button("Stop runtime").clicked() {
                    self.runtime.stop();
                }
                if ui.button("Start runtime").clicked() {
                    self.runtime.start();
                }
            });
            ui.separator();
            ui.columns(3, |columns| {
                columns[0].heading("Scene");
                if let Some(scene) = self.runtime.scenes.active() {
                    columns[0].label(format!("Scene: {}", scene.blueprint.scene_id));
                    let entities = scene
                        .world
                        .entities()
                        .map(|entity| (entity.uid.clone(), entity.name.clone()))
                        .collect::<Vec<_>>();
                    for (uid, name) in entities {
                        if columns[0]
                            .selectable_label(self.selected_entity.as_deref() == Some(&uid), name)
                            .clicked()
                        {
                            self.selected_entity = Some(uid);
                        }
                    }
                }

                if self.show_data {
                    if let Some(blueprint) = self.current_blueprint() {
                        match blueprint.to_json() {
                            Ok(json) => {
                                egui::ScrollArea::both().show(&mut columns[1], |ui| {
                                    ui.monospace(json);
                                });
                            }
                            Err(error) => {
                                columns[1].colored_label(egui::Color32::RED, error.to_string());
                            }
                        }
                    }
                } else {
                    self.draw_scene(&mut columns[1]);
                }
                self.draw_inspector(&mut columns[2]);
            });
            ui.collapsing("Plugins", |ui| {
                let plugin_ids = self
                    .runtime
                    .plugins
                    .loaded_ids()
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                for id in plugin_ids {
                    ui.selectable_value(&mut self.selected_plugin, Some(id.clone()), &id);
                }
                if ui.button("Unload selected plugin").clicked()
                    && let Some(id) = self.selected_plugin.take()
                    && self.runtime.unload_plugin(&id)
                {
                    self.status = format!("Unloaded plugin {id}");
                }
                for log in self.runtime.plugins.drain_logs() {
                    ui.label(format!("[{}] {}", log.level, log.message));
                }
            });
            ui.separator();
            ui.label(&self.status);
        });
    }
}

fn transition_error(error: &SceneTransitionError) -> String {
    error.to_string()
}

fn parse_hex_color(value: &str) -> Option<egui::Color32> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(red, green, blue))
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Proyecto Motor",
        eframe::NativeOptions::default(),
        Box::new(|_creation_context| Ok(Box::new(EditorApp::new()))),
    )
}
