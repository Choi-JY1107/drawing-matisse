declare module '../../core/pkg/core.js' {
  export default function init(): Promise<void>;
  export function process(
    buffer: Uint8Array,
    step: number,
    blur_sigma: number,
    edge_threshold: number,
    simplify_epsilon: number,
    max_line_count: number,
    stroke_width: number,
    max_jump: number,
    max_dimension: number,
    color_mode: number,
  ): string;
}
