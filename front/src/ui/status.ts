import { dom } from './dom';

export function showStatus(message: string, isError = false): void {
  dom.status.textContent = message;
  dom.status.className = isError ? 'status status--error' : 'status';
}
