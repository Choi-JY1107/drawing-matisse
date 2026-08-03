import { dom } from './dom';
import type { PipelineParams } from '../domain/types';
import { DEFAULT_BLUR, DEFAULT_SIMPLIFY } from '../domain/constants';

export function getParameters(): PipelineParams {
  return {
    blur: DEFAULT_BLUR,
    threshold: parseFloat(dom.thresholdInput.value),
    simplify: DEFAULT_SIMPLIFY,
    lineCount: parseInt(dom.lineCountInput.value),
    strokeWidth: parseFloat(dom.strokeWidthInput.value),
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

/// 원본보다 큰 처리 해상도는 고를 수 없게 한다.
/// 고른 값이 막히면 쓸 수 있는 첫 옵션으로 내린다.
export function syncQualityOptions(originalDimension: number): void {
  const options = dom.qualityInput.options;
  for (let i = 0; i < options.length; i++) {
    const value = parseInt(options[i].value);
    options[i].disabled = value > 0 && value > originalDimension;
  }

  const currentValue = parseInt(dom.qualityInput.value);
  if (currentValue <= 0 || currentValue <= originalDimension) {
    return;
  }

  const firstAvailable = Array.from(options).find((opt) => !opt.disabled);
  if (firstAvailable) {
    dom.qualityInput.value = firstAvailable.value;
  }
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
