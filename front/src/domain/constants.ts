export const STEP_NAMES: Record<number, string> = {
  1: 'Preprocessing',
  2: 'Tracing',
  3: 'Rendering',
};

export const STEP_DESCRIPTIONS: Record<number, string> = {
  1: '에지 맵 생성 (blur + Sobel)',
  2: '폴리라인 추출 (contour + RDP + 선택)',
  3: '최종 SVG (Bézier 곡선)',
};

export const FINAL_STEP = 3;
