import { STEP_NAMES, STEP_DESCRIPTIONS } from './domain/constants';
import { state } from './application/state';
import { dom } from './ui/dom';
import { updateDebugUI } from './ui/status';
import { setupParamListener } from './ui/params';
import { handleFile } from './infrastructure/file';
import { initWasm } from './infrastructure/wasm';
import { runNextStep, runFinalStep } from './application/pipeline';

// ============================================================
// Event Listeners
// ============================================================

dom.uploadBtn.addEventListener('click', () => dom.fileInput.click());

dom.fileInput.addEventListener('change', (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  handleFile(file);
});

dom.nextStepBtn.addEventListener('click', runNextStep);

dom.debugModeCheckbox.addEventListener('change', () => {
  updateDebugUI();

  if (!dom.debugModeCheckbox.checked && state.currentImageBuffer) {
    runFinalStep();
  }

  if (dom.debugModeCheckbox.checked && state.currentImageBuffer) {
    state.currentStep = 2;
    dom.nextStepBtn.disabled = false;
    dom.nextStepBtn.textContent = `Next: 3. ${STEP_NAMES[3]}`;
    dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[3]}`;
    dom.resultContainer.innerHTML = '';
  }
});

// Parameter listeners
setupParamListener(dom.thresholdInput, dom.thresholdVal);
setupParamListener(dom.simplifyInput, dom.simplifyVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(dom.lineCountInput, dom.lineCountVal);
setupParamListener(dom.strokeWidthInput, dom.strokeWidthVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(dom.maxJumpInput, dom.maxJumpVal);

// Re-run on parameter change (non-debug mode)
const paramInputs = [dom.thresholdInput, dom.simplifyInput, dom.lineCountInput, dom.strokeWidthInput, dom.maxJumpInput, dom.qualityInput];
paramInputs.forEach(input => {
  input.addEventListener('change', () => {
    if (!dom.debugModeCheckbox.checked && state.currentImageBuffer) {
      runFinalStep();
    }
  });
});

// ============================================================
// Initialize
// ============================================================

initWasm();
