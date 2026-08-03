import init, { process } from '../../../core/pkg/core.js';
import type { PipelineParams } from '../domain/types';

export function initWasm(): Promise<unknown> {
  return init();
}

/// WASM `process`는 플랫 파라미터 10개를 받는다. 그 순서를 아는 곳은 여기뿐이다.
export function runPipeline(buffer: Uint8Array, step: number, params: PipelineParams): string {
  return process(
    buffer,
    step,
    params.blur,
    params.threshold,
    params.simplify,
    params.lineCount,
    params.strokeWidth,
    params.maxDimension,
    params.colorMode,
    params.autoCrop,
  );
}
