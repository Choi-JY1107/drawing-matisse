import init, { process_step } from '../../../core/pkg/core.js';
import { state } from '../application/state';
import { showStatus } from '../ui/status';
import type { PipelineParams } from '../domain/types';

export async function initWasm(): Promise<void> {
  try {
    await init();
    state.wasmReady = true;
    console.log('WASM module loaded');
  } catch (error) {
    console.error('Failed to load WASM:', error);
    showStatus('Failed to load WASM module', true);
  }
}

export function runProcessStep(
  buffer: Uint8Array,
  step: number,
  params: PipelineParams,
): string {
  return process_step(
    buffer,
    step,
    params.blur,
    params.threshold,
    params.simplify,
    params.lineCount,
    params.strokeWidth,
    params.maxJump,
    params.thinning,
    params.maxDimension,
  );
}
