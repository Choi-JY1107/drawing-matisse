export const STEP_NAMES: Record<number, string> = {
  1: 'Preprocessing',
  2: 'Tracing',
  3: 'Rendering',
};

export const STEP_DESCRIPTIONS: Record<number, string> = {
  1: '에지 맵 생성 (blur + Sobel)',
  2: '폴리라인 추출 (골격 추적 + 잇기 + RDP + 선택)',
  3: '최종 SVG (Bézier 곡선)',
};

export const FIRST_STEP = 1;
export const FINAL_STEP = 3;

// 이 스텝만 base64 PNG를 돌려준다. 나머지 스텝은 SVG 문자열이다.
export const PNG_STEP = 1;

// 내부 하드코딩 파라미터 (UI 미노출)
export const DEFAULT_BLUR = 1.5;
export const DEFAULT_SIMPLIFY = 3.0;
