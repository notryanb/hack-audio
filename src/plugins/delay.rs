use nih_plug::prelude::*;

pub struct DelayBuffer {
    pub(crate) current_index: usize,
    // Must heap allocate. Creating arrays allocates on the stack and this blows up on windows when the buffers are large.
    pub(crate) left_buffer: Vec<f32>,
    pub(crate) right_buffer: Vec<f32>,
}

impl Default for DelayBuffer {
    fn default() -> Self {
        Self {
            current_index: 0,
            left_buffer: vec![0.0; 192_000],
            right_buffer: vec![0.0; 192_000],
        }
    }
}


#[derive(Params)]
pub struct DelayParams {
    // TODO: Make all of the delay params FloatParam
    // Then skew the Range so the top half has more play
    // Also need to step by 1.0
    #[id = "delay-feedback"]
    pub feedback: IntParam,

    #[id = "delay-time"]
    pub time: IntParam,

    #[id = "delay-mix-in"]
    pub mix_in: IntParam,

    #[id = "delay-wet-out"]
    pub wet_out: IntParam,

    #[id = "delay-dry-out"]
    pub dry_out: IntParam,
}

impl Default for DelayParams {
    fn default() -> Self {
        Self {
            feedback: IntParam::new(
                "Delay Feedback",
                -5,
                IntRange::Linear {
                    min: -120,
                    max: 6,
                },
            )
            .with_unit(" dB"),

            time: IntParam::new(
                "Delay Time",
                300,
                IntRange::Linear {
                    min: 50,
                    max: 1000,
                },
            )
            .with_unit(" ms"),
        
            mix_in: IntParam::new(
                "Delay Mix In",
                0,
                IntRange::Linear {
                    min: -120,
                    max: 6,
                },
            )
            .with_unit(" dB"),

            wet_out: IntParam::new(
                "Delay Wet Out",
                -6,
                IntRange::Linear {
                    min: -120,
                    max: 6,
                },
            )
            .with_unit(" dB"),

            dry_out: IntParam::new(
                "Delay Dry Out",
                0,
                IntRange::Linear {
                    min: -120,
                    max: 6,
                },
            )
            .with_unit(" dB"),
        }
    }
}
