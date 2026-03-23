import type { AppState } from '../domain/types';

export const state: AppState = {
  wasmReady: false,
  currentImageBuffer: null,
  isProcessing: false,
  currentStep: 2,
  originalImageDimension: 0,
};
