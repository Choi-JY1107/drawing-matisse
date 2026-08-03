import { dom } from './dom';
import { FIRST_STEP, FINAL_STEP, STEP_NAMES, STEP_DESCRIPTIONS } from '../domain/constants';

export function isDebugMode(): boolean {
  return dom.debugModeCheckbox.checked;
}

/// 스텝 컨트롤은 Debug 모드에서만 보인다
export function syncDebugControls(): void {
  const isDebug = isDebugMode();
  dom.nextStepBtn.hidden = !isDebug;
  dom.stepDesc.hidden = !isDebug;
}

/// 첫 스텝을 기다리는 상태로 되돌린다
export function showFirstStep(): void {
  dom.nextStepBtn.disabled = false;
  showStepPrompt(FIRST_STEP);
}

/// 다음에 무엇을 누를지 안내한다. 마지막 스텝까지 갔으면 더 누를 게 없다.
export function showStepProgress(currentStep: number): void {
  if (currentStep >= FINAL_STEP) {
    dom.nextStepBtn.textContent = 'Done';
    dom.nextStepBtn.disabled = true;
    dom.stepDesc.textContent = '';
    return;
  }

  showStepPrompt(currentStep + 1);
}

function showStepPrompt(step: number): void {
  dom.nextStepBtn.textContent = `Next: ${step}. ${STEP_NAMES[step]}`;
  dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[step]}`;
}
