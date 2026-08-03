import { FINAL_STEP } from '../domain/constants';
import { state } from './state';
import { runPipeline } from '../infrastructure/wasm';
import { getParameters } from '../ui/params';
import { isDebugMode, showFirstStep, showStepProgress } from '../ui/steps';
import { showStatus } from '../ui/status';
import { clearOutput, showOutput } from '../ui/workspace';

/// 'Processing...' 이 화면에 그려질 틈을 주는 지연(ms).
/// WASM 호출이 메인 스레드를 붙잡기 때문에 양보가 필요하다.
const RENDER_YIELD_MS = 10;

/// 새 이미지가 들어왔을 때 스텝을 처음으로 되돌린다.
/// Debug 모드가 아니면 곧바로 최종 결과까지 만든다.
export function resetSteps(): void {
  state.currentStep = 0;
  showFirstStep();
  clearOutput();

  if (!isDebugMode()) {
    runStep(FINAL_STEP);
  }
}

export async function runStep(step?: number): Promise<void> {
  if (!state.wasmReady || !state.currentImageBuffer || state.isProcessing) {
    return;
  }

  const targetStep = step ?? state.currentStep + 1;

  if (targetStep > FINAL_STEP) {
    return;
  }

  state.currentStep = targetStep;
  state.isProcessing = true;
  showStepProgress(state.currentStep);
  showStatus('Processing...');

  await delay(RENDER_YIELD_MS);

  try {
    const startTime = performance.now();
    const output = runPipeline(state.currentImageBuffer, targetStep, getParameters());
    const elapsed = Math.round(performance.now() - startTime);

    showOutput(targetStep, output);
    showStatus(`${elapsed}ms`);
  } catch (error) {
    console.error('Processing error:', error);
    showStatus(`Error: ${(error as Error).message}`, true);
  } finally {
    state.isProcessing = false;
  }
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
