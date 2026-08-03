import { dom } from './dom';

export function showCameraSection(): void {
  dom.cameraSection.hidden = false;
}

export function hideCameraSection(): void {
  dom.cameraSection.hidden = true;
}
