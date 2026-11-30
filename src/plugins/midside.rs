use nih_plug::prelude::*;

#[derive(Params)]
pub struct MidSideParams {
    #[id = "mid-side-encoding-stereo-width"]
    pub encode_stereo_width: FloatParam,
    
}

impl Default for MidSideParams {
    fn default() -> Self {
        Self {
            encode_stereo_width: FloatParam::new(
                "Stereo Width",
                0.0,
                FloatRange::Linear { min: 0.0, max: 2.0 },
            )
            .with_value_to_string(formatters::v2s_f32_rounded(2)),
        }
    }
}
