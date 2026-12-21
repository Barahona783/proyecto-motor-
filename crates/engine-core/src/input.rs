use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputSourceKind {
    Key,
    Button,
    Axis,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputBinding {
    pub action: String,
    pub kind: InputSourceKind,
    pub code: String,
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ActionState {
    pub active: bool,
    pub just_pressed: bool,
    pub just_released: bool,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputError {
    EmptyAction,
    EmptyCode,
    InvalidScale,
    InvalidAxis,
}

impl Display for InputError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyAction => write!(formatter, "input action cannot be empty"),
            Self::EmptyCode => write!(formatter, "input source code cannot be empty"),
            Self::InvalidScale => write!(formatter, "input scale must be finite"),
            Self::InvalidAxis => write!(formatter, "axis value must be finite"),
        }
    }
}

impl Error for InputError {}

#[derive(Default)]
pub struct InputMap {
    bindings: Vec<InputBinding>,
    raw_states: HashMap<String, bool>,
    raw_axes: HashMap<String, f64>,
    actions: HashMap<String, ActionState>,
}

impl InputMap {
    pub fn bind(&mut self, binding: InputBinding) -> Result<(), InputError> {
        if binding.action.trim().is_empty() {
            return Err(InputError::EmptyAction);
        }
        if binding.code.trim().is_empty() {
            return Err(InputError::EmptyCode);
        }
        if !binding.scale.is_finite() {
            return Err(InputError::InvalidScale);
        }
        self.actions.entry(binding.action.clone()).or_default();
        self.bindings.push(binding);
        Ok(())
    }

    pub fn set_digital(&mut self, code: impl Into<String>, down: bool) {
        self.raw_states.insert(code.into(), down);
    }

    pub fn set_axis(&mut self, code: impl Into<String>, value: f64) -> Result<(), InputError> {
        if !value.is_finite() {
            return Err(InputError::InvalidAxis);
        }
        self.raw_axes.insert(code.into(), value.clamp(-1.0, 1.0));
        Ok(())
    }

    pub fn unbind_action(&mut self, action: &str) {
        self.bindings.retain(|binding| binding.action != action);
        self.actions.remove(action);
    }

    pub fn clear_bindings(&mut self) {
        self.bindings.clear();
        self.actions.clear();
    }

    pub fn update(&mut self) {
        let previous = self
            .actions
            .iter()
            .map(|(action, state)| (action.clone(), state.active))
            .collect::<HashMap<_, _>>();
        let mut totals = self
            .actions
            .keys()
            .map(|action| (action.clone(), 0.0))
            .collect::<HashMap<_, _>>();

        for binding in &self.bindings {
            let contribution = match binding.kind {
                InputSourceKind::Key | InputSourceKind::Button => {
                    if self.raw_states.get(&binding.code).copied().unwrap_or(false) {
                        binding.scale
                    } else {
                        0.0
                    }
                }
                InputSourceKind::Axis => {
                    self.raw_axes.get(&binding.code).copied().unwrap_or(0.0) * binding.scale
                }
            };
            *totals.entry(binding.action.clone()).or_default() += contribution;
        }

        for (action, total) in totals {
            let value = total.clamp(-1.0, 1.0);
            let was_active = previous.get(&action).copied().unwrap_or(false);
            let active = value.abs() > f64::EPSILON;
            self.actions.insert(
                action,
                ActionState {
                    active,
                    just_pressed: active && !was_active,
                    just_released: !active && was_active,
                    value,
                },
            );
        }
    }

    pub fn action(&self, action: &str) -> ActionState {
        self.actions.get(action).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::{InputBinding, InputMap, InputSourceKind};

    #[test]
    fn combines_opposing_inputs_and_tracks_press_release_edges() {
        let mut input = InputMap::default();
        for (code, scale) in [("A", -1.0), ("D", 1.0)] {
            input
                .bind(InputBinding {
                    action: "move".into(),
                    kind: InputSourceKind::Key,
                    code: code.into(),
                    scale,
                })
                .unwrap();
        }

        input.set_digital("D", true);
        input.update();
        assert_eq!(input.action("move").value, 1.0);
        assert!(input.action("move").just_pressed);
        input.set_digital("A", true);
        input.update();
        assert_eq!(input.action("move").value, 0.0);
        assert!(input.action("move").just_released);
    }

    #[test]
    fn clamps_axis_and_rejects_non_finite_values() {
        let mut input = InputMap::default();
        assert!(input.set_axis("stick-x", 1.5).is_ok());
        assert_eq!(
            input.set_axis("stick-x", f64::NAN),
            Err(super::InputError::InvalidAxis)
        );
    }
}
