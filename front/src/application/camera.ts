import { captureFrame, closeStream, openStream } from '../infrastructure/camera';
import { dom } from '../ui/dom';
import { hideCameraSection, showCameraSection } from '../ui/camera';
import { showStatus } from '../ui/status';
import { load } from './image';

export async function openCamera(): Promise<void> {
  try {
    await openStream(dom.cameraVideo);
    showCameraSection();
  } catch (error) {
    console.error('Camera error:', error);
    showStatus('카메라를 열 수 없습니다', true);
  }
}

/// 촬영 → 카메라를 닫고 그 프레임을 변환한다
export async function shoot(): Promise<void> {
  const source = await captureFrame(dom.cameraVideo, dom.captureCanvas);

  if (!source) {
    showStatus('캡처 실패', true);
    return;
  }

  closeCamera();
  await load(source);
}

export function closeCamera(): void {
  closeStream(dom.cameraVideo);
  hideCameraSection();
}
