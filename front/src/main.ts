import { FINAL_STEP } from './domain/constants';
import { state } from './application/state';
import { resetSteps, runStep } from './application/pipeline';
import { loadFile } from './application/image';
import { closeCamera, openCamera, shoot } from './application/camera';
import { start } from './application/startup';
import { dom } from './ui/dom';
import { setupParamListener } from './ui/params';
import { isDebugMode, syncDebugControls } from './ui/steps';

// 파라미터를 바꿨을 때 — Debug 모드에서는 사용자가 직접 스텝을 넘긴다
function rerunFinalStep(): void {
  if (isDebugMode() || !state.currentImageBuffer) {
    return;
  }

  runStep(FINAL_STEP);
}

// Event Listeners

dom.uploadBtn.addEventListener('click', () => dom.fileInput.click());

dom.fileInput.addEventListener('change', (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  loadFile(file);
});

dom.captureBtn.addEventListener('click', openCamera);
dom.shutterBtn.addEventListener('click', shoot);
dom.closeCameraBtn.addEventListener('click', closeCamera);

dom.nextStepBtn.addEventListener('click', () => runStep());

dom.debugModeCheckbox.addEventListener('change', () => {
  syncDebugControls();

  if (!state.currentImageBuffer) {
    return;
  }

  // Debug를 끄면 최종 결과를, 켜면 스텝을 처음으로 되돌린다
  if (!isDebugMode()) {
    runStep(FINAL_STEP);
    return;
  }

  resetSteps();
});

// Parameter listeners
setupParamListener(dom.thresholdInput, dom.thresholdVal);
setupParamListener(dom.strokeWidthInput, dom.strokeWidthVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(dom.lineCountInput, dom.lineCountVal);

const paramInputs = [
  dom.thresholdInput,
  dom.strokeWidthInput,
  dom.lineCountInput,
  dom.qualityInput,
  dom.autoCropCheckbox,
];
paramInputs.forEach((input) => input.addEventListener('change', rerunFinalStep));
dom.colorModeRadios.forEach((radio) => radio.addEventListener('change', rerunFinalStep));

// Initialize

start();
