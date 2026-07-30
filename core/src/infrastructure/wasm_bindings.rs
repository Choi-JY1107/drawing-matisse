use crate::application::pipeline::{self, PipelineConfig};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// WASM 진입점: JS에서 플랫 파라미터로 받아 PipelineConfig로 변환
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn process(
    buffer: &[u8],
    step: u32,
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
    max_dimension: u32,
    color_mode: u32,
    auto_crop: u32,
) -> String {
    let config = PipelineConfig {
        step,
        blur_sigma,
        edge_threshold,
        simplify_epsilon,
        max_line_count,
        stroke_width,
        max_jump,
        max_dimension,
        color_mode,
        auto_crop,
    };
    pipeline::process(buffer, &config)
}
