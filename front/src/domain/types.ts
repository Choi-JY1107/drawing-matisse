export interface PipelineParams {
  blur: number;
  threshold: number;
  simplify: number;
  lineCount: number;
  strokeWidth: number;
  maxJump: number;
  maxDimension: number;
  colorMode: number;
  autoCrop: number;
}

export interface AppState {
  wasmReady: boolean;
  currentImageBuffer: Uint8Array | null;
  isProcessing: boolean;
  currentStep: number;
  originalImageDimension: number;
}
