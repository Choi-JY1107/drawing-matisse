import { state } from '../application/state';
import { dom } from '../ui/dom';
import { showStatus } from '../ui/status';
import { resetSteps } from '../application/pipeline';

export async function handleFile(file: File | undefined): Promise<void> {
  if (!file) {
    return;
  }

  if (!file.type.startsWith('image/')) {
    showStatus('Please select an image file', true);
    return;
  }

  try {
    const buffer = new Uint8Array(await file.arrayBuffer());
    const previewUrl = URL.createObjectURL(file);
    loadImageBuffer(buffer, previewUrl);
  } catch {
    showStatus('Failed to read file', true);
  }
}

export function loadImageBuffer(buffer: Uint8Array, previewUrl: string): void {
  state.currentImageBuffer = buffer;
  dom.previewImg.src = previewUrl;
  dom.workspace.hidden = false;

  const img = new Image();
  img.onload = () => {
    state.originalImageDimension = Math.max(img.width, img.height);
    updateQualityOptions();
    resetSteps();
  };
  img.src = previewUrl;
}

function updateQualityOptions(): void {
  const options = dom.qualityInput.options;
  for (let i = 0; i < options.length; i++) {
    const value = parseInt(options[i].value);
    options[i].disabled = value > 0 && value > state.originalImageDimension;
  }

  const currentValue = parseInt(dom.qualityInput.value);
  if (currentValue <= 0 || currentValue <= state.originalImageDimension) {
    return;
  }

  const firstAvailable = Array.from(options).find((opt) => !opt.disabled);
  if (firstAvailable) {
    dom.qualityInput.value = firstAvailable.value;
  }
}
