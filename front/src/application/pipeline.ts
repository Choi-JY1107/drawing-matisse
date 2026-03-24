import { process } from '../../../core/pkg/core.js';
import { STEP_NAMES, STEP_DESCRIPTIONS, FINAL_STEP } from '../domain/constants';
import { state } from './state';
import { dom } from '../ui/dom';
import { showStatus, delay } from '../ui/status';
import { getParameters } from '../ui/params';

export function resetSteps(): void {
  state.currentStep = 0;
  dom.nextStepBtn.disabled = false;
  dom.nextStepBtn.textContent = `Next: 1. ${STEP_NAMES[1]}`;
  dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[1]}`;
  dom.resultContainer.innerHTML = '';

  if (!dom.debugModeCheckbox.checked) {
    runStep(FINAL_STEP);
  }
}

function updateStepUI(): void {
  if (state.currentStep >= FINAL_STEP) {
    dom.nextStepBtn.textContent = 'Done';
    dom.nextStepBtn.disabled = true;
    dom.stepDesc.textContent = '';
    return;
  }

  const nextStep = state.currentStep + 1;
  dom.nextStepBtn.textContent = `Next: ${nextStep}. ${STEP_NAMES[nextStep]}`;
  dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[nextStep]}`;
}

export async function runStep(step?: number): Promise<void> {
  if (!state.wasmReady || !state.currentImageBuffer || state.isProcessing) {
    return;
  }

  const targetStep = step ?? state.currentStep + 1;

  if (targetStep > FINAL_STEP) {
    return;
  }

  state.currentStep = targetStep;
  state.isProcessing = true;
  updateStepUI();
  showStatus('Processing...');

  await delay(10);

  try {
    const params = getParameters();
    const startTime = performance.now();

    const result = process(
      state.currentImageBuffer,
      targetStep,
      params.blur,
      params.threshold,
      params.simplify,
      params.lineCount,
      params.strokeWidth,
      params.maxJump,
      params.maxDimension,
      params.colorMode,
    );

    const elapsed = Math.round(performance.now() - startTime);

    if (targetStep === 1) {
      dom.resultContainer.innerHTML = `<img src="data:image/png;base64,${result}" alt="Step ${targetStep}">`;
    } else {
      dom.resultContainer.innerHTML = result;
    }

    showStatus(`${elapsed}ms`);
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${(error as Error).message}`, true);
  } finally {
    state.isProcessing = false;
  }
}
