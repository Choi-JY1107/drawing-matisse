export interface PipelineParams {
  blur: number;
  threshold: number;
  simplify: number;
  lineCount: number;
  strokeWidth: number;
  maxJump: number;
  thinning: number;
  maxDimension: number;
}

export interface AppState {
  wasmReady: boolean;
  currentImageBuffer: Uint8Array | null;
  isProcessing: boolean;
  currentStep: number;
  originalImageDimension: number;
}
