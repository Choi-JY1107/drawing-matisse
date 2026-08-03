import { state } from './state';
import { initWasm } from '../infrastructure/wasm';
import { showStatus } from '../ui/status';

/// WASM이 올라와야 변환이 가능하다. 실패하면 사용자에게 알린다.
export async function start(): Promise<void> {
  try {
    await initWasm();
    state.wasmReady = true;
    console.log('WASM module loaded');
  } catch (error) {
    console.error('Failed to load WASM:', error);
    showStatus('Failed to load WASM module', true);
  }
}
