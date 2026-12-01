use nih_plug::prelude::*;

pub mod chorus;
pub mod delay;
pub mod distortion;
pub mod midside;
pub mod panning;

pub trait HackPlugin {
    type Params: Params;

    fn initialize(&mut self, _params: &Self::Params, _sample_rate: f32) {}

    // fn reset(&mut self) {}

    fn process(&mut self, buffer: &mut Buffer, params: &Self::Params) -> ProcessStatus;
}
