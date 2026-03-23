# Matisse

사진을 마티스 스타일의 선화(line drawing) SVG로 변환하는 웹 애플리케이션.

이미지 처리 파이프라인 전체가 Rust → WebAssembly로 구현되어 있어 브라우저에서 서버 없이 실시간으로 동작합니다.

## 처리 파이프라인

사진 한 장이 SVG 선화가 되기까지 거치는 단계:

1. **Grayscale** — 입력 이미지를 흑백으로 변환
2. **Gaussian Blur** — 노이즈 제거
3. **Sobel Edge Detection** — 에지(윤곽선) 검출
4. **NMS Thinning** — 에지를 1px 두께로 얇게 처리 (선택적)
5. **Connected Components** — 연결된 에지 픽셀들을 그룹으로 묶기
6. **Polyline Tracing** — 각 그룹을 순서대로 연결하여 선으로 추적, 큰 점프가 있으면 분리
7. **RDP Simplification** — Ramer-Douglas-Peucker 알고리즘으로 점 수를 줄여 단순화
8. **Top-N Selection** — 가장 긴 선 N개만 선택
9. **Bézier Conversion** — Catmull-Rom 스플라인을 cubic Bézier 곡선으로 변환하여 부드러운 SVG 출력

## 조절 가능한 파라미터

| 파라미터 | 설명 | 범위 |
|---------|------|------|
| Quality | 처리 해상도 (원본/고/중/저) | 0, 400, 800, 1200 |
| Edge | 에지 검출 임계값 (백분위) | 50–95 |
| Simplify | RDP 단순화 강도 (epsilon) | 1.0–10.0 |
| Lines | 선택할 선의 최대 개수 | 1–100 |
| Stroke | SVG 선 두께 | 1.0–5.0 |
| Max Jump | 폴리라인 분할 거리 | 2–30 |

## 기술 스택

- **Rust + wasm-pack** — 이미지 처리 (image crate, 자체 구현 Sobel/Gaussian/RDP/Bézier)
- **Vite + Vanilla JS** — 프론트엔드 (프레임워크 없음)
- **WebAssembly** — 브라우저 내 고성능 실행

## 시작하기

### 사전 요구사항

- [Rust](https://rustup.rs/) + [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Node.js](https://nodejs.org/)

### WASM 빌드

```bash
cd lineart-wasm
wasm-pack build --target web
```

### 개발 서버 실행

```bash
cd web
npm install
npm run dev
```

브라우저에서 이미지를 업로드하면 실시간으로 선화가 생성됩니다. Debug 모드를 켜면 각 파이프라인 단계를 하나씩 확인할 수 있습니다.

## 프로젝트 구조

```
lineart-wasm/          Rust WASM 크레이트
  src/lib.rs           전체 이미지 처리 파이프라인
  pkg/                 wasm-pack 빌드 출력물
web/                   Vite 프론트엔드
  src/main.js          WASM 호출 및 UI 로직
  src/style.css        스타일 (Cormorant Garamond 서체)
  index.html           메인 페이지
```
