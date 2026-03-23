import { STEP_NAMES, STEP_DESCRIPTIONS, FINAL_STEP } from '../domain/constants';
import { state } from './state';
import { dom } from '../ui/dom';
import { showStatus, delay } from '../ui/status';
import { getParameters } from '../ui/params';
import { runProcessStep } from '../infrastructure/wasm';

export function resetSteps(): void {
  state.currentStep = 2;
  dom.nextStepBtn.disabled = false;
  dom.nextStepBtn.textContent = `Next: 3. ${STEP_NAMES[3]}`;
  dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[3]}`;
  dom.resultContainer.innerHTML = '';

  if (!dom.debugModeCheckbox.checked) {
    runFinalStep();
  }
}

function updateStepUI(): void {
  if (state.currentStep < FINAL_STEP) {
    const nextStep = state.currentStep + 1;
    dom.nextStepBtn.textContent = `Next: ${nextStep}. ${STEP_NAMES[nextStep]}`;
    dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[nextStep]}`;
  } else {
    dom.nextStepBtn.textContent = 'Done';
    dom.stepDesc.textContent = '';
  }
}

export async function runNextStep(): Promise<void> {
  if (!state.wasmReady || !state.currentImageBuffer || state.isProcessing) {
    return;
  }

  if (state.currentStep >= FINAL_STEP) {
    return;
  }

  state.currentStep++;
  state.isProcessing = true;
  updateStepUI();
  showStatus('Processing...');

  await delay(10);

  try {
    const params = getParameters();
    const startTime = performance.now();
    const result = runProcessStep(state.currentImageBuffer, state.currentStep, params);
    const elapsed = Math.round(performance.now() - startTime);

    if (state.currentStep <= 5) {
      dom.resultContainer.innerHTML = `<img src="data:image/png;base64,${result}" alt="Step ${state.currentStep}">`;
    } else {
      dom.resultContainer.innerHTML = result;
    }

    showStatus(`${elapsed}ms`);

    if (state.currentStep >= FINAL_STEP) {
      dom.nextStepBtn.disabled = true;
    }
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${(error as Error).message}`, true);
  } finally {
    state.isProcessing = false;
  }
}

export async function runFinalStep(): Promise<void> {
  if (!state.wasmReady || !state.currentImageBuffer || state.isProcessing) {
    return;
  }

  state.isProcessing = true;
  showStatus('Processing...');

  await delay(10);

  try {
    const params = getParameters();
    const startTime = performance.now();
    const result = runProcessStep(state.currentImageBuffer, FINAL_STEP, params);
    const elapsed = Math.round(performance.now() - startTime);
    dom.resultContainer.innerHTML = result;
    showStatus(`${elapsed}ms`);
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${(error as Error).message}`, true);
  } finally {
    state.isProcessing = false;
  }
}
