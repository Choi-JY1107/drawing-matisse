import { dom } from './dom';

export function showStatus(message: string, isError = false): void {
  dom.status.textContent = message;
  dom.status.className = isError ? 'status status--error' : 'status';
}

export function updateDebugUI(): void {
  const isDebug = dom.debugModeCheckbox.checked;
  dom.nextStepBtn.hidden = !isDebug;
  dom.stepDesc.hidden = !isDebug;
}

export function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
