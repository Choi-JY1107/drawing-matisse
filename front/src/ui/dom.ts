function getElement<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) throw new Error(`Element #${id} not found`);
  return el as T;
}

export const dom = {
  fileInput: getElement<HTMLInputElement>('fileInput'),
  uploadBtn: getElement<HTMLButtonElement>('uploadBtn'),
  captureBtn: getElement<HTMLButtonElement>('captureBtn'),
  workspace: getElement<HTMLElement>('workspace'),
  previewImg: getElement<HTMLImageElement>('previewImg'),
  resultContainer: getElement<HTMLDivElement>('resultContainer'),
  status: getElement<HTMLDivElement>('status'),

  debugModeCheckbox: getElement<HTMLInputElement>('debugMode'),
  nextStepBtn: getElement<HTMLButtonElement>('nextStepBtn'),
  stepDesc: getElement<HTMLSpanElement>('stepDesc'),

  qualityInput: getElement<HTMLSelectElement>('quality'),
  colorModeRadios: document.querySelectorAll<HTMLInputElement>('input[name="colorMode"]'),
  autoCropCheckbox: getElement<HTMLInputElement>('autoCrop'),
  thresholdInput: getElement<HTMLInputElement>('threshold'),
  strokeWidthInput: getElement<HTMLInputElement>('strokeWidth'),
  lineCountInput: getElement<HTMLInputElement>('lineCount'),

  thresholdVal: getElement<HTMLSpanElement>('thresholdVal'),
  strokeWidthVal: getElement<HTMLSpanElement>('strokeWidthVal'),
  lineCountVal: getElement<HTMLSpanElement>('lineCountVal'),

  cameraSection: getElement<HTMLElement>('cameraSection'),
  cameraVideo: getElement<HTMLVideoElement>('cameraVideo'),
  shutterBtn: getElement<HTMLButtonElement>('shutterBtn'),
  closeCameraBtn: getElement<HTMLButtonElement>('closeCameraBtn'),
  captureCanvas: getElement<HTMLCanvasElement>('captureCanvas'),
};
