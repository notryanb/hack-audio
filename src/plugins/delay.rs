use nih_plug::prelude::*;
use nih_plug::util::db_to_gain;

use crate::HackPlugin;

pub struct Delay {
    pub(crate) current_index: usize,
    pub(crate) sample_rate: f32,
    // Must heap allocate. Creating arrays allocates on the stack and this blows up on windows when the buffers are large.
    pub(crate) left_buffer: Vec<f32>,
    pub(crate) right_buffer: Vec<f32>,
}

impl Default for Delay {
    fn default() -> Self {
        Self {
            current_index: 0,
            sample_rate: 0.0,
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
            feedback: IntParam::new("Delay Feedback", -5, IntRange::Linear { min: -120, max: 6 })
                .with_unit(" dB"),

            time: IntParam::new("Delay Time", 300, IntRange::Linear { min: 50, max: 1000 })
                .with_unit(" ms"),

            mix_in: IntParam::new("Delay Mix In", 0, IntRange::Linear { min: -120, max: 6 })
                .with_unit(" dB"),

            wet_out: IntParam::new("Delay Wet Out", -6, IntRange::Linear { min: -120, max: 6 })
                .with_unit(" dB"),

            dry_out: IntParam::new("Delay Dry Out", 0, IntRange::Linear { min: -120, max: 6 })
                .with_unit(" dB"),
        }
    }
}

impl HackPlugin for Delay {
    type Params = DelayParams;

    fn initialize(&mut self, _params: &DelayParams, sample_rate: f32) {
        self.sample_rate = sample_rate;
    }

    // fn reset(&mut self) {}

    fn process(&mut self, buffer: &mut Buffer, params: &DelayParams) -> ProcessStatus {
        let feedback = db_to_gain(params.feedback.value() as f32);
        let mix_in = db_to_gain(params.mix_in.value() as f32);
        let wet_out = db_to_gain(params.wet_out.value() as f32);
        let dry_out = db_to_gain(params.dry_out.value() as f32);

        let delay_time_ms = params.time.value();
        let delay_samples = (self.sample_rate * (delay_time_ms as f32 / 1000.0)) as usize;
        let buffer_len = self.left_buffer.len();
        let num_samples = buffer.samples();
        let output = buffer.as_slice();

        for sample_idx in 0..num_samples {
            let write_idx = (self.current_index + sample_idx) % buffer_len;
            let read_idx = (write_idx + buffer_len - delay_samples) % buffer_len;

            let dry_l = output[0][sample_idx];
            let dry_r = output[1][sample_idx];

            let delay_l = self.left_buffer[read_idx];
            let delay_r = self.right_buffer[read_idx];

            self.left_buffer[write_idx] =
                (((dry_l * mix_in) + (delay_l * feedback)).max(-4.0)).min(4.0);
            self.right_buffer[write_idx] =
                (((dry_r * mix_in) + (delay_r * feedback)).max(-4.0)).min(4.0);

            output[0][sample_idx] = dry_l * dry_out + delay_l * wet_out;
            output[1][sample_idx] = dry_r * dry_out + delay_r * wet_out;
        }

        self.current_index = (self.current_index + num_samples) % buffer_len;

        ProcessStatus::Normal
    }
}
