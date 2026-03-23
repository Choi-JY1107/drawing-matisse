use wasm_bindgen::prelude::*;
use crate::application::pipeline;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn process_image(
    buffer: &[u8],
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
) -> String {
    console_log!("Processing image ({} bytes)", buffer.len());
    pipeline::process_image(buffer, blur_sigma, edge_threshold, simplify_epsilon, max_line_count, stroke_width, max_jump)
}

#[wasm_bindgen]
pub fn process_step(
    buffer: &[u8],
    step: u32,
    blur_sigma: f64,
    edge_threshold: f64,
    simplify_epsilon: f64,
    max_line_count: u32,
    stroke_width: f64,
    max_jump: f64,
    thinning_strategy: u32,
    max_dimension: u32,
) -> String {
    pipeline::process_step(buffer, step, blur_sigma, edge_threshold, simplify_epsilon, max_line_count, stroke_width, max_jump, thinning_strategy, max_dimension)
}
