# Matisse

사진을 마티스 스타일의 line drawing SVG로 변환하는 웹 앱.

서버 없이 브라우저에서 실시간으로 동작합니다.
이미지 처리 전체가 Rust → WebAssembly로 구현되어 있습니다.

## 주요 기능

- 사진 업로드 또는 웹캠 촬영으로 즉시 line drawing 변환
- 에지 감도, 선 두께, 해상도 실시간 조절
- 세선화로 뽑은 1픽셀 골격을 추적해 매끄러운 단일 선 생성
- 자동 크롭으로 피사체 영역을 찾아 확대 (배경이 넓은 사진에서 얼굴이 살아남)
- 에지 강도 기반 선 두께 변화 (강한 윤곽은 굵게, 약한 디테일은 가늘게)
- 원본 이미지 색상을 파스텔 톤 배경으로 변환 (선은 검은색 유지)
- 공간 분산 선택으로 이미지 전체에 균형 잡힌 선 분포
- Debug 모드로 파이프라인 단계별 중간 결과 확인

## 시작하기

### 사전 요구사항

- [Rust](https://rustup.rs/) + [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Node.js](https://nodejs.org/)

### 실행

```bash
npm run build   # 전체 빌드 (core WASM + front)
npm run dev     # 개발 서버 → http://localhost:5173
npm run lint    # 전체 lint (Rust clippy + ESLint)
```

## 처리 파이프라인

```
사진 → [ preprocessing ] → [ tracing ] → [ rendering ] → SVG
         blur, edge           contour       bezier
         detection,           simplify      SVG 생성
         thinning             selection
```

1. **Preprocessing** — Gaussian blur → Sobel 에지 검출 → Zhang-Suen 세선화 → (Auto-crop 시) 피사체 영역만 잘라 재전처리
2. **Tracing** — 연결 영역 탐색 → 폴리라인 추적 → RDP 단순화 → Chaikin smoothing → 공간 분산 선택
3. **Rendering** — Catmull-Rom → cubic Bézier 변환 → 에지 강도 기반 두께 → (Pastel 모드) 파스텔 배경 레이어 합성 → SVG 출력

- 상세 문서: [docs/pipeline.md](docs/pipeline.md)
- 개선 기록: [docs/improvements.md](docs/improvements.md)

## 파라미터

| 파라미터 | 설명 | 범위 | 기본값 |
|---------|------|------|--------|
| Quality | 처리 해상도 | Original / High / Medium / Low | Medium |
| Color | 색상 모드 | B&W / Pastel | B&W |
| Auto-crop | 피사체 영역 자동 확대 | on / off | on |
| Edge | 에지 검출 감도 | 80–99 | 90 |
| Stroke | 선 두께 | 1.0–5.0 | 2.0 |

## 기술 스택

| 영역 | 기술 |
|------|------|
| 이미지 처리 | Rust, wasm-pack, image crate |
| 프론트엔드 | Vite, TypeScript (프레임워크 없음) |
| 런타임 | WebAssembly (브라우저 내 실행) |

## 프로젝트 구조

```
core/                          Rust WASM (클린 아키텍처)
  src/domain/
    preprocessing/               이미지 → 에지 맵 (blur, edge, thinning, crop)
    tracing/                     에지 맵 → 폴리라인 (contour, simplify, smooth, selection)
    rendering/                   폴리라인 → SVG (bezier, color, svg)
  src/application/               파이프라인 오케스트레이션
  src/infrastructure/            WASM 바인딩, 이미지 디코드, 디버그 출력

front/                         Vite + TypeScript (클린 아키텍처)
  src/domain/                    타입, 상수
  src/application/               상태 관리, 파이프라인 실행
  src/infrastructure/            WASM 래퍼, 파일/카메라 핸들링
  src/ui/                        DOM, 상태 표시, 파라미터 컨트롤
```
