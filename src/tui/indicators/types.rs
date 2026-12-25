use crate::tui::format;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IndicatorCategory {
    Trend,
    Momentum,
    Volatility,
    Volume,
    Levels,
    Other,
    Custom,
}

impl IndicatorCategory {
    pub const ALL: &'static [IndicatorCategory] = &[
        IndicatorCategory::Trend,
        IndicatorCategory::Momentum,
        IndicatorCategory::Volatility,
        IndicatorCategory::Volume,
        IndicatorCategory::Levels,
        IndicatorCategory::Other,
        IndicatorCategory::Custom,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            IndicatorCategory::Trend => "Trend",
            IndicatorCategory::Momentum => "Momentum",
            IndicatorCategory::Volatility => "Volatility",
            IndicatorCategory::Volume => "Volume",
            IndicatorCategory::Levels => "S/R & Levels",
            IndicatorCategory::Other => "Other",
            IndicatorCategory::Custom => "Pine Script",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DisplayLocation {
    #[default]
    Overlay,
    Panel,
}

impl DisplayLocation {
    pub const fn label(self) -> &'static str {
        match self {
            DisplayLocation::Overlay => "Main Chart",
            DisplayLocation::Panel => "Subpanel",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            DisplayLocation::Overlay => DisplayLocation::Panel,
            DisplayLocation::Panel => DisplayLocation::Overlay,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum LineStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
    Histogram,
}

impl LineStyle {
    pub const ALL: &'static [LineStyle] = &[
        LineStyle::Solid,
        LineStyle::Dashed,
        LineStyle::Dotted,
        LineStyle::Histogram,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            LineStyle::Solid => "Solid ─",
            LineStyle::Dashed => "Dashed ╌",
            LineStyle::Dotted => "Dotted ·",
            LineStyle::Histogram => "Histogram ▄",
        }
    }

    pub const fn glyph(self) -> &'static str {
        match self {
            LineStyle::Solid => "─",
            LineStyle::Dashed => "╌",
            LineStyle::Dotted => "·",
            LineStyle::Histogram => "▄",
        }
    }

    pub fn cycle(self) -> Self {
        crate::util::cycle_next(Self::ALL, self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ColorChoice {
    #[default]
    Auto,
    Cyan,
    Yellow,
    Magenta,
    Green,
    Red,
    Blue,
    Orange,
    White,
    Muted,
}

impl ColorChoice {
    pub const ALL: &'static [ColorChoice] = &[
        ColorChoice::Auto,
        ColorChoice::Cyan,
        ColorChoice::Yellow,
        ColorChoice::Magenta,
        ColorChoice::Green,
        ColorChoice::Red,
        ColorChoice::Blue,
        ColorChoice::Orange,
        ColorChoice::White,
        ColorChoice::Muted,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            ColorChoice::Auto => "Auto",
            ColorChoice::Cyan => "Cyan",
            ColorChoice::Yellow => "Yellow",
            ColorChoice::Magenta => "Magenta",
            ColorChoice::Green => "Green",
            ColorChoice::Red => "Red",
            ColorChoice::Blue => "Blue",
            ColorChoice::Orange => "Orange",
            ColorChoice::White => "White",
            ColorChoice::Muted => "Muted",
        }
    }

    pub fn to_color(self) -> Color {
        match self {
            ColorChoice::Auto => format::info(),
            ColorChoice::Cyan => Color::Cyan,
            ColorChoice::Yellow => Color::Yellow,
            ColorChoice::Magenta => Color::Magenta,
            ColorChoice::Green => format::up(),
            ColorChoice::Red => format::down(),
            ColorChoice::Blue => Color::LightBlue,
            ColorChoice::Orange => format::warning(),
            ColorChoice::White => Color::White,
            ColorChoice::Muted => format::text_muted(),
        }
    }

    pub fn cycle(self) -> Self {
        crate::util::cycle_next(Self::ALL, self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamKind {
    Int {
        min: i64,
        max: i64,
        default: i64,
        step: i64,
    },
    Float {
        min: f64,
        max: f64,
        default: f64,
        step: f64,
    },
    Bool {
        default: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamSpec {
    pub name: &'static str,
    pub kind: ParamKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ParamValue {
    Int(i64),
    Float(f64),
    Bool(bool),
}

impl ParamValue {
    pub fn as_usize(&self) -> usize {
        match self {
            ParamValue::Int(v) => usize::try_from((*v).max(0)).unwrap_or(0),
            ParamValue::Float(v) => {
                if *v <= 0.0 || !v.is_finite() {
                    0
                } else {
                    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    {
                        *v as usize
                    }
                }
            }
            ParamValue::Bool(b) => usize::from(*b),
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            ParamValue::Int(v) => {
                #[expect(clippy::cast_precision_loss)]
                {
                    *v as f64
                }
            }
            ParamValue::Float(v) => *v,
            ParamValue::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            ParamValue::Bool(b) => *b,
            ParamValue::Int(v) => *v != 0,
            ParamValue::Float(v) => *v != 0.0,
        }
    }

    pub fn default_for(kind: ParamKind) -> Self {
        match kind {
            ParamKind::Int { default, .. } => ParamValue::Int(default),
            ParamKind::Float { default, .. } => ParamValue::Float(default),
            ParamKind::Bool { default } => ParamValue::Bool(default),
        }
    }

    pub fn step(&mut self, kind: ParamKind, dir: i8) {
        let d = i64::from(dir);
        match (self, kind) {
            (ParamValue::Int(v), ParamKind::Int { min, max, step, .. }) => {
                *v = (*v + step * d).clamp(min, max);
            }
            (ParamValue::Float(v), ParamKind::Float { min, max, step, .. }) => {
                *v = (*v + step * f64::from(dir)).clamp(min, max);
                *v = (*v * 1000.0).round() / 1000.0;
            }
            (ParamValue::Bool(b), ParamKind::Bool { .. }) => {
                *b = !*b;
            }
            _ => {}
        }
    }

    pub fn format_short(&self) -> String {
        match self {
            ParamValue::Int(v) => v.to_string(),
            ParamValue::Float(v) => {
                if (*v - v.round()).abs() < 1e-6 {
                    format!("{v:.1}")
                } else {
                    format!("{v:.2}")
                }
            }
            ParamValue::Bool(b) => if *b { "on" } else { "off" }.to_string(),
        }
    }
}

pub struct IndicatorSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub short_name: &'static str,
    pub category: IndicatorCategory,
    pub default_location: DisplayLocation,
    pub description: &'static str,
    pub params: &'static [ParamSpec],
    pub fixed_bounds: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IndicatorKind {
    Builtin(String),
    PineScript { id: String, name: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndicatorInstance {
    pub uid: u64,
    pub kind: IndicatorKind,
    pub visible: bool,
    pub location: DisplayLocation,
    pub color: ColorChoice,
    pub line_style: LineStyle,
    pub thickness: u8,
    pub params: Vec<ParamValue>,
}

impl IndicatorInstance {
    pub fn short_label(&self) -> String {
        let base = match &self.kind {
            IndicatorKind::Builtin(id) => super::catalog::spec_by_id(id)
                .map_or_else(|| id.to_uppercase(), |s| s.short_name.to_string()),
            IndicatorKind::PineScript { name, .. } => name.clone(),
        };
        if self.params.is_empty() {
            base
        } else {
            let args: Vec<String> = self.params.iter().map(ParamValue::format_short).collect();
            format!("{base}({})", args.join(","))
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputLine {
    pub name: String,
    pub values: Vec<Option<f64>>,
    pub style: LineStyle,
    pub color: Option<ColorChoice>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct IndicatorOutput {
    pub lines: Vec<OutputLine>,
    pub fixed_bounds: Option<(f64, f64)>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComputedIndicator {
    pub instance: IndicatorInstance,
    pub output: IndicatorOutput,
}
