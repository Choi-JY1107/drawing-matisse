export interface PipelineParams {
  blur: number;
  threshold: number;
  simplify: number;
  lineCount: number;
  strokeWidth: number;
  maxDimension: number;
  colorMode: number;
  autoCrop: number;
}

// 변환할 이미지 하나 — WASM에 넘길 바이트와 화면에 띄울 미리보기 URL
export interface ImageSource {
  buffer: Uint8Array;
  previewUrl: string;
}

export interface AppState {
  wasmReady: boolean;
  currentImageBuffer: Uint8Array | null;
  isProcessing: boolean;
  currentStep: number;
  originalImageDimension: number;
}
