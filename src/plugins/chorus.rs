use nih_plug::prelude::*;

pub struct Chorus {
    pub(crate) buffer_idx: usize,
    pub(crate) buffer: Vec<f32>,
    pub(crate) lfos: Vec<f32>,
    pub(crate) last_voice_count: usize,
}

impl Chorus {
    pub fn initialize_lfos(&mut self, voice_count: usize) {
        for voice in 0..voice_count {
            self.lfos[voice as usize] =
                (voice + 1) as f32 / voice_count as f32 * std::f32::consts::PI;
        }
    }
}

impl Default for Chorus {
    fn default() -> Self {
        Self {
            buffer_idx: 0,
            lfos: vec![0.0; 16],
            buffer: vec![0.0; 192_000],
            last_voice_count: 0,
        }
    }
}

#[derive(Params)]
pub struct ChorusParams {
    #[id = "chorus-time"]
    pub time: FloatParam,

    #[id = "chorus-voice-count"]
    pub voice_count: IntParam,

    #[id = "chorus-rate"]
    pub rate: FloatParam,

    #[id = "chorus-depth"]
    pub depth: FloatParam,

    #[id = "chorus-out-mix-wet"]
    pub out_mix_wet: FloatParam,

    #[id = "chorus-out-mix-dry"]
    pub out_mix_dry: FloatParam,
}

impl Default for ChorusParams {
    fn default() -> Self {
        Self {
            time: FloatParam::new(
                "Chorus Time",
                15.0,
                FloatRange::Linear {
                    min: 1.0,
                    max: 250.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(50.0))
            .with_value_to_string(formatters::v2s_f32_rounded(2))
            .with_unit(" ms"),

            voice_count: IntParam::new(
                "Chorus Voice Count",
                1,
                IntRange::Linear { min: 1, max: 8 },
            ),

            rate: FloatParam::new(
                "Chorus Rate",
                0.5,
                FloatRange::Skewed {
                    min: 0.1,
                    max: 16.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2))
            .with_unit(" Hz"),

            depth: FloatParam::new(
                "Chorus Depth",
                0.7,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2))
            .with_smoother(SmoothingStyle::Linear(50.0)),

            out_mix_wet: FloatParam::new(
                "Chorus Out Mix Wet",
                -6.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 12.0,
                },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2))
            .with_unit(" dB"),

            out_mix_dry: FloatParam::new(
                "Chorus Out Mix Dry",
                -6.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 12.0,
                },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2))
            .with_unit(" dB"),
        }
    }
}
