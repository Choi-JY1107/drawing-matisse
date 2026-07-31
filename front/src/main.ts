import { STEP_NAMES, STEP_DESCRIPTIONS, FINAL_STEP } from './domain/constants';
import { state } from './application/state';
import { dom } from './ui/dom';
import { updateDebugUI } from './ui/status';
import { setupParamListener } from './ui/params';
import { handleFile } from './infrastructure/file';
import { openCamera, captureFrame, closeCamera } from './infrastructure/camera';
import { initWasm } from './infrastructure/wasm';
import { runStep } from './application/pipeline';

// Event Listeners

dom.uploadBtn.addEventListener('click', () => dom.fileInput.click());

dom.fileInput.addEventListener('change', (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  handleFile(file);
});

dom.captureBtn.addEventListener('click', openCamera);
dom.shutterBtn.addEventListener('click', captureFrame);
dom.closeCameraBtn.addEventListener('click', closeCamera);

dom.nextStepBtn.addEventListener('click', () => runStep());

dom.debugModeCheckbox.addEventListener('change', () => {
  updateDebugUI();

  if (!dom.debugModeCheckbox.checked && state.currentImageBuffer) {
    runStep(FINAL_STEP);
    return;
  }

  if (dom.debugModeCheckbox.checked && state.currentImageBuffer) {
    state.currentStep = 0;
    dom.nextStepBtn.disabled = false;
    dom.nextStepBtn.textContent = `Next: 1. ${STEP_NAMES[1]}`;
    dom.stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[1]}`;
    dom.resultContainer.innerHTML = '';
  }
});

// Parameter listeners
setupParamListener(dom.thresholdInput, dom.thresholdVal);
setupParamListener(dom.strokeWidthInput, dom.strokeWidthVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(dom.lineCountInput, dom.lineCountVal);

// Re-run on parameter change (non-debug mode)
const paramInputs = [
  dom.thresholdInput,
  dom.strokeWidthInput,
  dom.lineCountInput,
  dom.qualityInput,
  dom.autoCropCheckbox,
];
paramInputs.forEach((input) => {
  input.addEventListener('change', () => {
    if (!dom.debugModeCheckbox.checked && state.currentImageBuffer) {
      runStep(FINAL_STEP);
    }
  });
});

dom.colorModeRadios.forEach((radio) => {
  radio.addEventListener('change', () => {
    if (!dom.debugModeCheckbox.checked && state.currentImageBuffer) {
      runStep(FINAL_STEP);
    }
  });
});

// Initialize

initWasm();
