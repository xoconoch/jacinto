use serde::{Deserialize, Serialize};

use super::{Setting, StructuredConfig};

/// A human-readable mirror of [`super::StructuredConfig`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanReadableStructuredConfig {
    pub settings: Vec<HumanReadableSetting>,
}

impl HumanReadableStructuredConfig {
    /// Validate that the structure of the settings is valid.
    /// Returns `true` if it is valid and `false` otherwise.
    pub fn validate(&self) -> bool {
        self.settings.iter().all(|setting| setting.validate())
    }

    /// Convert this human-readable structure into a runtime [`StructuredConfig`].
    ///
    /// Human-facing metadata is preserved where the runtime structure supports it.
    pub fn to_structured_config(&self) -> Option<StructuredConfig> {
        if !self.validate() {
            return None;
        }

        Some(StructuredConfig {
            settings: self
                .settings
                .iter()
                .map(HumanReadableSetting::to_setting)
                .collect::<Option<_>>()?,
        })
    }

    /// Build a human-readable structure from a runtime [`StructuredConfig`].
    pub fn from_structured_config(config: &StructuredConfig) -> Self {
        Self {
            settings: config
                .settings
                .iter()
                .map(HumanReadableSetting::from_setting)
                .collect(),
        }
    }
}

/// A human-readable mirror of [`super::Setting`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HumanReadableSetting {
    Bool {
        name: String,
        state: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
    /// Selects one of many rules.
    OneOfMany {
        /// The names of the linters we can select from.
        names: Vec<String>,
        /// The selected linter name, if any.
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        labels: Option<Vec<String>>,
    },
    Group {
        label: Option<String>,
        description: String,
        child: HumanReadableStructuredConfig,
    },
}

impl HumanReadableSetting {
    /// Validate that the internal structure of the enum is valid.
    /// Returns `true` if it is valid and `false` otherwise.
    pub fn validate(&self) -> bool {
        match self {
            Self::Bool { .. } => true,
            Self::OneOfMany {
                names,
                name,
                labels,
                ..
            } => {
                labels
                    .as_ref()
                    .is_none_or(|labels| labels.len() == names.len())
                    && name
                        .as_ref()
                        .is_none_or(|selected| names.iter().any(|name| name == selected))
            }
            Self::Group { child, .. } => child.validate(),
        }
    }

    fn to_setting(&self) -> Option<Setting> {
        match self {
            Self::Bool { name, state, .. } => Some(Setting::Bool {
                name: name.clone(),
                state: *state,
            }),
            Self::OneOfMany {
                names,
                name,
                labels,
                ..
            } => {
                let choice = match name {
                    Some(selected) => Some(names.iter().position(|name| name == selected)?),
                    None => None,
                };

                Some(Setting::OneOfMany {
                    names: names.clone(),
                    labels: labels.clone().unwrap_or_else(|| names.clone()),
                    choice,
                })
            }
            Self::Group {
                label,
                description,
                child,
            } => Some(Setting::Group {
                label: label.clone().unwrap_or_default(),
                description: description.clone(),
                child: child.to_structured_config()?,
            }),
        }
    }

    fn from_setting(setting: &Setting) -> Self {
        match setting {
            Setting::Bool { name, state } => Self::Bool {
                name: name.clone(),
                state: *state,
                label: None,
            },
            Setting::OneOfMany {
                names,
                labels,
                choice,
            } => Self::OneOfMany {
                names: names.clone(),
                name: choice.map(|choice| names[choice].clone()),
                labels: (labels != names).then(|| labels.clone()),
            },
            Setting::Group {
                label,
                description,
                child,
            } => Self::Group {
                label: Some(label.clone()),
                description: description.clone(),
                child: HumanReadableStructuredConfig::from_structured_config(child),
            },
        }
    }
}
