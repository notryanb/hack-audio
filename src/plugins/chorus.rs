use nih_plug::prelude::*;
use nih_plug::util::db_to_gain;

use crate::HackPlugin;

pub struct Chorus {
    pub(crate) buffer_idx: usize,
    pub(crate) buffer: Vec<f32>,
    pub(crate) lfos: Vec<f32>,
    pub(crate) last_voice_count: usize,
    pub(crate) sample_rate: f32,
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
            sample_rate: 0.0,
        }
    }
}

impl HackPlugin for Chorus {
    type Params = ChorusParams;

    fn initialize(&mut self, params: &ChorusParams, sample_rate: f32) {
        self.sample_rate = sample_rate;

        let voice_count = params.voice_count.value() as usize;
        self.initialize_lfos(voice_count);
    }

    // fn reset(&mut self) {}

    fn process(&mut self, buffer: &mut Buffer, params: &ChorusParams) -> ProcessStatus {
        let voice_count = params.voice_count.value() as usize;

        // Voice Count should never be negative, so I think it is safe to cast to usize
        if self.last_voice_count != voice_count {
            self.initialize_lfos(voice_count);
            self.last_voice_count = voice_count;
        }

        let rate_hz = params.rate.value();
        let rate_radians = rate_hz * 2.0 * std::f32::consts::PI / self.sample_rate;
        let dry_out = db_to_gain(params.out_mix_dry.value() as f32);
        let wet_out = db_to_gain(params.out_mix_wet.value() as f32);
        let wet_mix = wet_out / voice_count as f32;

        let buffer_capacity = self.buffer.len();
        let num_samples = buffer.samples();
        let output = buffer.as_slice();

        for sample_idx in 0..num_samples {
            let depth = params.depth.smoothed.next();
            let chorus_time_ms = params.time.smoothed.next();
            let sample_length = chorus_time_ms * self.sample_rate * 0.001; // (ms * samples/sec * 0.001)
            let spread = sample_length / voice_count as f32 * depth;

            // Save original sample to write into the chorus buffer
            let left_in = output[0][sample_idx];
            let mut out = left_in * dry_out;
            // let _dry_r = output[1][sample_idx] * dry_out;

            // Take care of circular buffer
            let write_idx = self.buffer_idx;
            self.buffer[write_idx] = left_in;

            /*
                Main algorithm
                - For each LFO, calculate the LFO oscillator position, which will most likely not be an integer value
                    - LERP the output value to be the current chorus buffer position with the next one.
                    - Add the LERPed value to the dry mixed value and set that as the output sample
            */
            for voice_idx in 0..voice_count {
                // TODO - Experiment with different LFO shapes and numerically stable oscillator(phasor)
                self.lfos[voice_idx] += rate_radians;

                // Wrap the phase if it gets out of 0..2pi bounds
                if self.lfos[voice_idx] >= std::f32::consts::TAU {
                    self.lfos[voice_idx] -= std::f32::consts::TAU;
                }

                let delay =
                    (0.5 + 0.49 * self.lfos[voice_idx].sin()) * (voice_idx + 1) as f32 * spread;
                let delay_int = delay as usize;
                let frac = delay - delay_int as f32;

                let idx0 = (write_idx + buffer_capacity - delay_int) % buffer_capacity;
                let idx1 = (idx0 + buffer_capacity - 1) % buffer_capacity;

                out += wet_mix * (self.buffer[idx0] * (1.0 - frac) + self.buffer[idx1] * frac);
            }

            self.buffer_idx = (write_idx + 1) % buffer_capacity;
            // Mono output
            output[0][sample_idx] = out;
            output[1][sample_idx] = out;
        }

        ProcessStatus::Normal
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
