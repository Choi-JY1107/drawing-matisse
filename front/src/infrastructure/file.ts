import type { ImageSource } from '../domain/types';

/// 이미지 파일을 WASM 입력 바이트 + 미리보기 URL로 읽는다
export async function readImageFile(file: File): Promise<ImageSource> {
  const buffer = new Uint8Array(await file.arrayBuffer());

  return { buffer, previewUrl: URL.createObjectURL(file) };
}

/// 원본의 긴 변 길이. 브라우저가 디코드를 끝내야 알 수 있어 비동기다.
export function measureLongestSide(previewUrl: string): Promise<number> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve(Math.max(img.width, img.height));
    img.src = previewUrl;
  });
}
