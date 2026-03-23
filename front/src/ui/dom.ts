function getElement<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) throw new Error(`Element #${id} not found`);
  return el as T;
}

export const dom = {
  fileInput: getElement<HTMLInputElement>('fileInput'),
  uploadBtn: getElement<HTMLButtonElement>('uploadBtn'),
  workspace: getElement<HTMLElement>('workspace'),
  previewImg: getElement<HTMLImageElement>('previewImg'),
  resultContainer: getElement<HTMLDivElement>('resultContainer'),
  status: getElement<HTMLDivElement>('status'),

  debugModeCheckbox: getElement<HTMLInputElement>('debugMode'),
  nextStepBtn: getElement<HTMLButtonElement>('nextStepBtn'),
  stepDesc: getElement<HTMLSpanElement>('stepDesc'),

  qualityInput: getElement<HTMLSelectElement>('quality'),
  thresholdInput: getElement<HTMLInputElement>('threshold'),
  simplifyInput: getElement<HTMLInputElement>('simplify'),
  lineCountInput: getElement<HTMLInputElement>('lineCount'),
  strokeWidthInput: getElement<HTMLInputElement>('strokeWidth'),
  maxJumpInput: getElement<HTMLInputElement>('maxJump'),

  thresholdVal: getElement<HTMLSpanElement>('thresholdVal'),
  simplifyVal: getElement<HTMLSpanElement>('simplifyVal'),
  lineCountVal: getElement<HTMLSpanElement>('lineCountVal'),
  strokeWidthVal: getElement<HTMLSpanElement>('strokeWidthVal'),
  maxJumpVal: getElement<HTMLSpanElement>('maxJumpVal'),
};
