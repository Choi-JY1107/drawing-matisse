use wasm_bindgen::prelude::*;
use crate::application::pipeline;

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
) -> String {
    pipeline::process(buffer, step, blur_sigma, edge_threshold, simplify_epsilon, max_line_count, stroke_width, max_jump, max_dimension, color_mode)
}
