import { state } from '../application/state';
import { dom } from '../ui/dom';
import { showStatus } from '../ui/status';
import { resetSteps } from '../application/pipeline';

export function handleFile(file: File | undefined): void {
  if (!file) {
    return;
  }

  if (!file.type.startsWith('image/')) {
    showStatus('Please select an image file', true);
    return;
  }

  readFileAsArrayBuffer(file);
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

function readFileAsArrayBuffer(file: File): void {
  const reader = new FileReader();

  reader.onload = (e) => {
    const buffer = new Uint8Array(e.target!.result as ArrayBuffer);
    const previewReader = new FileReader();
    previewReader.onload = (pe) => {
      loadImageBuffer(buffer, pe.target!.result as string);
    };
    previewReader.readAsDataURL(file);
  };

  reader.onerror = () => {
    showStatus('Failed to read file', true);
  };

  reader.readAsArrayBuffer(file);
}

function updateQualityOptions(): void {
  const options = dom.qualityInput.options;
  for (let i = 0; i < options.length; i++) {
    const value = parseInt(options[i].value);
    options[i].disabled = value > 0 && value > state.originalImageDimension;
  }

  const currentValue = parseInt(dom.qualityInput.value);
  if (currentValue > 0 && currentValue > state.originalImageDimension) {
    for (let i = 0; i < options.length; i++) {
      if (!options[i].disabled) {
        dom.qualityInput.value = options[i].value;
        break;
      }
    }
  }
}
