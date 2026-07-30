import { dom } from './dom';
import type { PipelineParams } from '../domain/types';
import {
  DEFAULT_BLUR,
  DEFAULT_SIMPLIFY,
  DEFAULT_LINE_COUNT,
  DEFAULT_MAX_JUMP,
} from '../domain/constants';

export function getParameters(): PipelineParams {
  return {
    blur: DEFAULT_BLUR,
    threshold: parseFloat(dom.thresholdInput.value),
    simplify: DEFAULT_SIMPLIFY,
    lineCount: DEFAULT_LINE_COUNT,
    strokeWidth: parseFloat(dom.strokeWidthInput.value),
    maxJump: DEFAULT_MAX_JUMP,
    maxDimension: parseInt(dom.qualityInput.value),
    colorMode: getSelectedColorMode(),
    autoCrop: dom.autoCropCheckbox.checked ? 1 : 0,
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
