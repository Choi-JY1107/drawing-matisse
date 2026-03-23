export const STEP_NAMES: Record<number, string> = {
  3: 'Blur',
  4: 'Sobel',
  5: 'Components',
  6: 'Trace',
  7: 'RDP',
  8: 'Top N',
  9: 'Bezier',
};

export const STEP_DESCRIPTIONS: Record<number, string> = {
  3: '노이즈 제거',
  4: '에지 검출',
  5: '연결 영역 찾기',
  6: '선 추적',
  7: '점 단순화',
  8: '상위 N개 선택',
  9: '곡선 변환',
};

export const FINAL_STEP = 9;
