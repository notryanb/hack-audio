use nih_plug::prelude::*;

#[derive(Clone, Enum, PartialEq)]
pub enum PanningMode {
    #[id = "linear"]
    Linear,

    #[id = "square"]
    Square,

    #[id = "sine"]
    Sine,
}

impl PanningMode {
    pub fn to_f32(gm: PanningMode) -> f32 {
        match gm {
            PanningMode::Linear => 0.0,
            PanningMode::Square => 1.0,
            PanningMode::Sine => 2.0,
        }
    }

    pub fn from_f32(i: f32) -> Self {
        match i {
            2.0 => PanningMode::Sine,
            1.0 => PanningMode::Square,
            _ => PanningMode::Linear,
        }
    }
}

#[derive(Params)]
pub struct PanningParams {
    #[id = "pan"]
    pub pan: FloatParam,

    #[id = "panning_mode"]
    pub mode: EnumParam<PanningMode>,
}

impl Default for PanningParams {
    fn default() -> Self {
        Self {
            mode: EnumParam::new("Panning Mode", PanningMode::Linear),
            pan: FloatParam::new(
                "Pan",
                0.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(2)),
        }
    }
}
