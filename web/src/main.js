import init, { process_step } from '../../lineart-wasm/pkg/lineart_wasm.js';

// ============================================================
// DOM Elements
// ============================================================

const fileInput = document.getElementById('fileInput');
const uploadBtn = document.getElementById('uploadBtn');
const workspace = document.getElementById('workspace');
const previewImg = document.getElementById('previewImg');
const resultContainer = document.getElementById('resultContainer');
const status = document.getElementById('status');

// Step controls
const debugModeCheckbox = document.getElementById('debugMode');
const nextStepBtn = document.getElementById('nextStepBtn');
const stepDesc = document.getElementById('stepDesc');

// Parameter inputs
const qualityInput = document.getElementById('quality');
const thresholdInput = document.getElementById('threshold');
const simplifyInput = document.getElementById('simplify');
const lineCountInput = document.getElementById('lineCount');
const strokeWidthInput = document.getElementById('strokeWidth');
const maxJumpInput = document.getElementById('maxJump');

// Parameter value displays
const thresholdVal = document.getElementById('thresholdVal');
const simplifyVal = document.getElementById('simplifyVal');
const lineCountVal = document.getElementById('lineCountVal');
const strokeWidthVal = document.getElementById('strokeWidthVal');
const maxJumpVal = document.getElementById('maxJumpVal');

// ============================================================
// Constants
// ============================================================

const STEP_NAMES = {
  3: 'Blur',
  4: 'Sobel',
  5: 'Components',
  6: 'Trace',
  7: 'RDP',
  8: 'Top N',
  9: 'Bezier',
};

const STEP_DESCRIPTIONS = {
  3: '노이즈 제거',
  4: '에지 검출',
  5: '연결 영역 찾기',
  6: '선 추적',
  7: '점 단순화',
  8: '상위 N개 선택',
  9: '곡선 변환',
};

const FINAL_STEP = 9;

// ============================================================
// State
// ============================================================

let wasmReady = false;
let currentImageBuffer = null;
let isProcessing = false;
let currentStep = 2;
let originalImageDimension = 0;

// ============================================================
// WASM Initialization
// ============================================================

async function initWasm() {
  try {
    await init();
    wasmReady = true;
    console.log('WASM module loaded');
  } catch (error) {
    console.error('Failed to load WASM:', error);
    showStatus('Failed to load WASM module', true);
  }
}

// ============================================================
// Status Management
// ============================================================

function showStatus(message, isError = false) {
  status.textContent = message;
  status.className = 'status' + (isError ? ' error' : '');
}

// ============================================================
// UI State Management
// ============================================================

function updateDebugUI() {
  const isDebug = debugModeCheckbox.checked;
  nextStepBtn.hidden = !isDebug;
  stepDesc.hidden = !isDebug;
}

// ============================================================
// Step Management
// ============================================================

function resetSteps() {
  currentStep = 2;
  nextStepBtn.disabled = false;
  nextStepBtn.textContent = `Next: 3. ${STEP_NAMES[3]}`;
  stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[3]}`;
  resultContainer.innerHTML = '';

  if (!debugModeCheckbox.checked) {
    runFinalStep();
  }
}

function updateStepUI() {
  if (currentStep < FINAL_STEP) {
    const nextStep = currentStep + 1;
    nextStepBtn.textContent = `Next: ${nextStep}. ${STEP_NAMES[nextStep]}`;
    stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[nextStep]}`;
  } else {
    nextStepBtn.textContent = 'Done';
    stepDesc.textContent = '';
  }
}

async function runNextStep() {
  if (!wasmReady || !currentImageBuffer || isProcessing) {
    return;
  }

  if (currentStep >= FINAL_STEP) {
    return;
  }

  currentStep++;
  isProcessing = true;
  updateStepUI();
  showStatus('Processing...');

  await delay(10);

  try {
    const params = getParameters();
    const startTime = performance.now();

    const result = process_step(
      currentImageBuffer,
      currentStep,
      params.blur,
      params.threshold,
      params.simplify,
      params.lineCount,
      params.strokeWidth,
      params.maxJump,
      params.thinning,
      params.maxDimension
    );

    const elapsed = Math.round(performance.now() - startTime);

    if (currentStep <= 5) {
      resultContainer.innerHTML = `<img src="data:image/png;base64,${result}" alt="Step ${currentStep}">`;
    } else {
      resultContainer.innerHTML = result;
    }

    showStatus(`${elapsed}ms`);

    if (currentStep >= FINAL_STEP) {
      nextStepBtn.disabled = true;
    }
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${error.message}`, true);
  } finally {
    isProcessing = false;
  }
}

async function runFinalStep() {
  if (!wasmReady || !currentImageBuffer || isProcessing) {
    return;
  }

  isProcessing = true;
  showStatus('Processing...');

  await delay(10);

  try {
    const params = getParameters();
    const startTime = performance.now();

    const result = process_step(
      currentImageBuffer,
      FINAL_STEP,
      params.blur,
      params.threshold,
      params.simplify,
      params.lineCount,
      params.strokeWidth,
      params.maxJump,
      params.thinning,
      params.maxDimension
    );

    const elapsed = Math.round(performance.now() - startTime);
    resultContainer.innerHTML = result;
    showStatus(`${elapsed}ms`);
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${error.message}`, true);
  } finally {
    isProcessing = false;
  }
}

// ============================================================
// File Handling
// ============================================================

function handleFile(file) {
  if (!file) {
    return;
  }

  if (!file.type.startsWith('image/')) {
    showStatus('Please select an image file', true);
    return;
  }

  readFileAsArrayBuffer(file);
  displayPreview(file);
}

function readFileAsArrayBuffer(file) {
  const reader = new FileReader();

  reader.onload = (e) => {
    currentImageBuffer = new Uint8Array(e.target.result);
    resetSteps();
  };

  reader.onerror = () => {
    showStatus('Failed to read file', true);
  };

  reader.readAsArrayBuffer(file);
}

function displayPreview(file) {
  const reader = new FileReader();

  reader.onload = (e) => {
    previewImg.src = e.target.result;
    workspace.hidden = false;

    // Get original image dimension for quality options
    const img = new Image();
    img.onload = () => {
      originalImageDimension = Math.max(img.width, img.height);
      updateQualityOptions();
    };
    img.src = e.target.result;
  };

  reader.readAsDataURL(file);
}

function updateQualityOptions() {
  const options = qualityInput.options;
  for (let i = 0; i < options.length; i++) {
    const value = parseInt(options[i].value);
    // value 0 = 원본 (always enabled)
    // Disable if quality resolution > original resolution
    options[i].disabled = value > 0 && value > originalImageDimension;
  }

  // Select best available option if current is disabled
  const currentValue = parseInt(qualityInput.value);
  if (currentValue > 0 && currentValue > originalImageDimension) {
    // Find the first available option
    for (let i = 0; i < options.length; i++) {
      if (!options[i].disabled) {
        qualityInput.value = options[i].value;
        break;
      }
    }
  }
}

// ============================================================
// Parameter Helpers
// ============================================================

function getParameters() {
  return {
    blur: 1.5,
    threshold: parseFloat(thresholdInput.value),
    simplify: parseFloat(simplifyInput.value),
    lineCount: parseInt(lineCountInput.value),
    strokeWidth: parseFloat(strokeWidthInput.value),
    maxJump: parseFloat(maxJumpInput.value),
    thinning: 0,
    maxDimension: parseInt(qualityInput.value),
  };
}

// ============================================================
// Utilities
// ============================================================

function delay(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

// ============================================================
// Event Listeners
// ============================================================

uploadBtn.addEventListener('click', () => fileInput.click());

fileInput.addEventListener('change', (e) => {
  const file = e.target.files?.[0];
  handleFile(file);
});

nextStepBtn.addEventListener('click', runNextStep);

debugModeCheckbox.addEventListener('change', () => {
  updateDebugUI();

  if (!debugModeCheckbox.checked && currentImageBuffer) {
    runFinalStep();
  }

  if (debugModeCheckbox.checked && currentImageBuffer) {
    currentStep = 2;
    nextStepBtn.disabled = false;
    nextStepBtn.textContent = `Next: 3. ${STEP_NAMES[3]}`;
    stepDesc.textContent = `description: ${STEP_DESCRIPTIONS[3]}`;
    resultContainer.innerHTML = '';
  }
});

// Parameter listeners
function setupParamListener(input, display, formatter = (v) => v) {
  input.addEventListener('input', () => {
    display.textContent = formatter(input.value);
  });

  input.addEventListener('change', () => {
    if (!debugModeCheckbox.checked && currentImageBuffer) {
      runFinalStep();
    }
  });
}

setupParamListener(thresholdInput, thresholdVal);
setupParamListener(simplifyInput, simplifyVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(lineCountInput, lineCountVal);
setupParamListener(strokeWidthInput, strokeWidthVal, (v) => parseFloat(v).toFixed(1));
setupParamListener(maxJumpInput, maxJumpVal);

qualityInput.addEventListener('change', () => {
  if (!debugModeCheckbox.checked && currentImageBuffer) {
    runFinalStep();
  }
});


// ============================================================
// Initialize
// ============================================================

initWasm();
