import { dom } from './dom';
import type { PipelineParams } from '../domain/types';

export function getParameters(): PipelineParams {
  return {
    blur: 1.5,
    threshold: parseFloat(dom.thresholdInput.value),
    simplify: 3.0,
    lineCount: 30,
    strokeWidth: parseFloat(dom.strokeWidthInput.value),
    maxJump: 5,
    maxDimension: parseInt(dom.qualityInput.value),
    colorMode: getSelectedColorMode(),
  };
}

function getSelectedColorMode(): number {
  for (const radio of dom.colorModeRadios) {
    if (radio.checked) {
      return radio.value === 'pastel' ? 1 : 0;
    }
  }
  return 0;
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
