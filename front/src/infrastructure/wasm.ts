import init from '../../../core/pkg/core.js';
import { state } from '../application/state';
import { showStatus } from '../ui/status';

export async function initWasm(): Promise<void> {
  try {
    await init();
    state.wasmReady = true;
    console.log('WASM module loaded');
  } catch (error) {
    console.error('Failed to load WASM:', error);
    showStatus('Failed to load WASM module', true);
  }
}
