import { dom } from './dom';
import type { PipelineParams } from '../domain/types';

export function getParameters(): PipelineParams {
  return {
    blur: 1.5,
    threshold: parseFloat(dom.thresholdInput.value),
    simplify: parseFloat(dom.simplifyInput.value),
    lineCount: parseInt(dom.lineCountInput.value),
    strokeWidth: parseFloat(dom.strokeWidthInput.value),
    maxJump: parseFloat(dom.maxJumpInput.value),
    thinning: 0,
    maxDimension: parseInt(dom.qualityInput.value),
  };
}

export function setupParamListener(
  input: HTMLInputElement | HTMLSelectElement,
  display: HTMLSpanElement,
  formatter: (v: string) => string = (v) => v,
): void {
  input.addEventListener('input', () => {
    display.textContent = formatter(input.value);
  });
}
