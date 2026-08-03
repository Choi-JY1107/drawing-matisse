import type { ImageSource } from '../domain/types';

let stream: MediaStream | null = null;

/// 웹캠 스트림을 열어 video에 연결한다. 실패하면 예외를 던진다.
export async function openStream(video: HTMLVideoElement): Promise<void> {
  stream = await navigator.mediaDevices.getUserMedia({
    video: { facingMode: 'environment' },
  });
  video.srcObject = stream;
}

/// 현재 프레임을 PNG로 굽는다. 캡처에 실패하면 null.
export async function captureFrame(
  video: HTMLVideoElement,
  canvas: HTMLCanvasElement,
): Promise<ImageSource | null> {
  canvas.width = video.videoWidth;
  canvas.height = video.videoHeight;

  const ctx = canvas.getContext('2d');
  if (!ctx) {
    return null;
  }

  ctx.drawImage(video, 0, 0);

  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'));
  if (!blob) {
    return null;
  }

  return {
    buffer: new Uint8Array(await blob.arrayBuffer()),
    previewUrl: canvas.toDataURL('image/png'),
  };
}

export function closeStream(video: HTMLVideoElement): void {
  if (stream) {
    stream.getTracks().forEach((track) => track.stop());
    stream = null;
  }
  video.srcObject = null;
}
