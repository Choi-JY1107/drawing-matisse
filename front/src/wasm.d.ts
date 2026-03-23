declare module '../../core/pkg/core.js' {
  export default function init(): Promise<void>;
  export function process_step(
    buffer: Uint8Array,
    step: number,
    blur_sigma: number,
    edge_threshold: number,
    simplify_epsilon: number,
    max_line_count: number,
    stroke_width: number,
    max_jump: number,
    thinning_strategy: number,
    max_dimension: number,
  ): string;
  export function process_image(
    buffer: Uint8Array,
    blur_sigma: number,
    edge_threshold: number,
    simplify_epsilon: number,
    max_line_count: number,
    stroke_width: number,
    max_jump: number,
  ): string;
}
