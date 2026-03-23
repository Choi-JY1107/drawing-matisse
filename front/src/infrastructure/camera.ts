import { dom } from '../ui/dom';
import { showStatus } from '../ui/status';
import { loadImageBuffer } from './file';

let stream: MediaStream | null = null;

export async function openCamera(): Promise<void> {
  try {
    stream = await navigator.mediaDevices.getUserMedia({
      video: { facingMode: 'environment' },
    });
    dom.cameraVideo.srcObject = stream;
    dom.cameraSection.hidden = false;
  } catch (error) {
    console.error('Camera error:', error);
    showStatus('카메라를 열 수 없습니다', true);
  }
}

export async function captureFrame(): Promise<void> {
  const video = dom.cameraVideo;
  const canvas = dom.captureCanvas;

  canvas.width = video.videoWidth;
  canvas.height = video.videoHeight;

  const ctx = canvas.getContext('2d');
  if (!ctx) {
    return;
  }

  ctx.drawImage(video, 0, 0);

  const blob = await new Promise<Blob | null>((resolve) =>
    canvas.toBlob(resolve, 'image/png'),
  );
  if (!blob) {
    showStatus('캡처 실패', true);
    return;
  }

  const arrayBuffer = await blob.arrayBuffer();
  const buffer = new Uint8Array(arrayBuffer);
  const previewUrl = canvas.toDataURL('image/png');

  closeCamera();
  loadImageBuffer(buffer, previewUrl);
}

export function closeCamera(): void {
  if (stream) {
    stream.getTracks().forEach((track) => track.stop());
    stream = null;
  }
  dom.cameraVideo.srcObject = null;
  dom.cameraSection.hidden = true;
}
