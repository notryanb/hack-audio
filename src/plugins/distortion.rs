use nih_plug::prelude::*;

#[derive(Clone, Enum, PartialEq)]
pub enum DistortionMode {
    #[id = "cubic"]
    Cubic,

    #[id = "arctangent"]
    ArcTangent,

    #[id = "inf-clip"]
    InfiniteClipping,

    #[id = "exp-soft-clip"]
    ExponentialSoftClipping,

    #[id = "piece-wise-ovdrv"]
    PieceWiseOverDrive,

    #[id = "diode"]
    Diode,

    #[id = "bit-crush"]
    BitCrush,
}

impl DistortionMode {
    pub fn to_f32(gm: DistortionMode) -> f32 {
        match gm {
            DistortionMode::Cubic => 0.0,
            DistortionMode::ArcTangent => 1.0,
            DistortionMode::InfiniteClipping => 2.0,
            DistortionMode::ExponentialSoftClipping => 3.0,
            DistortionMode::PieceWiseOverDrive => 4.0,
            DistortionMode::Diode => 5.0,
            DistortionMode::BitCrush => 6.0,
        }
    }

    pub fn from_f32(i: f32) -> Self {
        match i {
            6.0 => DistortionMode::BitCrush,
            5.0 => DistortionMode::Diode,
            4.0 => DistortionMode::PieceWiseOverDrive,
            3.0 => DistortionMode::ExponentialSoftClipping,
            2.0 => DistortionMode::InfiniteClipping,
            1.0 => DistortionMode::ArcTangent,
            _ => DistortionMode::Cubic,
        }
    }
}

#[derive(Params)]
pub struct DistortionParams {
    #[id = "distortion_mode"]
    pub mode: EnumParam<DistortionMode>,

    #[id = "distortion_amount"]
    pub amount: FloatParam,

    #[id = "bit-crush-bits"]
    pub bit_crush_bits: IntParam,

    #[id = "distortion-mix"]
    pub mix: FloatParam,
}

impl Default for DistortionParams {
    fn default() -> Self {
        Self {
            mode: EnumParam::new("Distortion Mode", DistortionMode::Cubic),

            amount: FloatParam::new(
                "Distortion Amount",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2)),

            mix: FloatParam::new(
                "Distortion Mix",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2)),

            bit_crush_bits: IntParam::new(
                "BitCrush Bits",
                16,
                IntRange::Linear { min: 1, max: 16 },
            ),
        }
    }
}

