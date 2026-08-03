import type { ImageSource } from '../domain/types';
import { state } from './state';
import { resetSteps } from './pipeline';
import { measureLongestSide, readImageFile } from '../infrastructure/file';
import { syncQualityOptions } from '../ui/params';
import { showStatus } from '../ui/status';
import { showPreview } from '../ui/workspace';

/// 파일 선택 → 검증 → 적재
export async function loadFile(file: File | undefined): Promise<void> {
  if (!file) {
    return;
  }

  if (!file.type.startsWith('image/')) {
    showStatus('Please select an image file', true);
    return;
  }

  const source = await readImageFile(file).catch(() => null);

  if (!source) {
    showStatus('Failed to read file', true);
    return;
  }

  await load(source);
}

/// 이미지를 적재하고 변환을 시작한다.
/// 원본 크기를 알아야 Quality 옵션을 정리할 수 있으므로 디코드를 기다린다.
export async function load(source: ImageSource): Promise<void> {
  state.currentImageBuffer = source.buffer;
  showPreview(source.previewUrl);

  state.originalImageDimension = await measureLongestSide(source.previewUrl);
  syncQualityOptions(state.originalImageDimension);
  resetSteps();
}
