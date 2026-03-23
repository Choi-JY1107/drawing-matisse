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
  displayPreview(file);
}

function readFileAsArrayBuffer(file: File): void {
  const reader = new FileReader();

  reader.onload = (e) => {
    state.currentImageBuffer = new Uint8Array(e.target!.result as ArrayBuffer);
    resetSteps();
  };

  reader.onerror = () => {
    showStatus('Failed to read file', true);
  };

  reader.readAsArrayBuffer(file);
}

function displayPreview(file: File): void {
  const reader = new FileReader();

  reader.onload = (e) => {
    dom.previewImg.src = e.target!.result as string;
    dom.workspace.hidden = false;

    const img = new Image();
    img.onload = () => {
      state.originalImageDimension = Math.max(img.width, img.height);
      updateQualityOptions();
    };
    img.src = e.target!.result as string;
  };

  reader.readAsDataURL(file);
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
