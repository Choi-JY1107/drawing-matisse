import { dom } from './dom';
import { PNG_STEP } from '../domain/constants';

/// 원본 미리보기를 띄우고 작업 영역을 드러낸다
export function showPreview(previewUrl: string): void {
  dom.previewImg.src = previewUrl;
  dom.workspace.hidden = false;
}

export function clearOutput(): void {
  dom.resultContainer.innerHTML = '';
}

/// WASM 출력을 그린다 — PNG 스텝만 base64 이미지, 나머지는 SVG 마크업
export function showOutput(step: number, output: string): void {
  if (step === PNG_STEP) {
    dom.resultContainer.innerHTML = `<img src="data:image/png;base64,${output}" alt="Step ${step}">`;
    return;
  }

  dom.resultContainer.innerHTML = output;
}
