# Matisse

사진을 마티스 스타일의 line drawing SVG로 변환하는 웹 앱.

서버 없이 브라우저에서 실시간으로 동작합니다.
이미지 처리 전체가 Rust → WebAssembly로 구현되어 있습니다.

## 주요 기능

- 사진 업로드 또는 웹캠 촬영으로 즉시 line drawing 변환
- 에지 감도, 선 두께, 해상도 실시간 조절
- **선화/사진 자동 판별** — 선화는 잉크 획을 직접 골격화해 굵은 획 하나가 선 하나가 됨 (이중 윤곽 없음)
- 선화에서는 원본 붓 두께를 그대로 재현 (거리 변환)
- Canny 방식 에지 검출 (비최대 억제 + 히스테리시스) — 윤곽이 점선으로 끊기지 않음
- **국소 적응 임계값** — 16x16 타일마다 임계값을 따로 정해, 대비가 강한 배경이
  임계값을 독점해 얼굴 안쪽이 통째로 비는 문제를 막음 (입·코·턱선 복원)
- 세선화로 뽑은 1픽셀 골격을 **그래프로 보고 가지 단위로 추적** (눈·안경테·입이 각각의 선이 됨)
- 끊긴 가지를 방향이 이어지는 쪽으로 다시 이어 하나의 스트로크로 복원.
  닫힌 고리는 끝점이 아니라 **몸통 최근접점**에서 끊어 이음 (눈처럼 작은 고리로
  끊긴 특징이 하나의 선이 됨)
- 자동 크롭으로 피사체 영역을 찾아 확대 (배경이 넓은 사진에서 얼굴이 살아남)
- 에지 강도 기반 선 두께 변화 — 단, 하한을 둬서 이목구비가 흐려지지 않게 함 (1.5~2.0px)
- 원본 이미지 색상을 파스텔 톤 배경으로 변환 (선은 검은색 유지).
  파스텔 진하기가 원본 chroma에 비례해, 검은 머리·흰 벽이 형광색으로 튀지 않음
- 길이·에지 강도·곡률·화면 위치를 합친 점수로 그릴 선 선택 (긴 배경선이 독점하지 못하게 길이 비중을 눌러 둠)
- Debug 모드로 파이프라인 단계별 중간 결과 확인

## 시작하기

### 사전 요구사항

- [Rust](https://rustup.rs/) + [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Node.js](https://nodejs.org/)

### 실행

```bash
npm run build   # 전체 빌드 (core WASM + front)
npm run dev     # 개발 서버 → http://localhost:5173
npm run test    # 골든 회귀 테스트 (출력이 예전과 같은지)
npm run lint    # 전체 lint (Rust clippy + ESLint)
```

`npm run test`는 `process()` 출력의 해시를 박아둔 값과 비교한다. 이 프로젝트의
회귀는 「빌드는 되는데 그림이 미묘하게 달라짐」으로 나타나서, 타입 검사나 lint로는
잡히지 않는다. 자세한 내용은 [docs/refactoring.md](docs/refactoring.md#검증-방법).

## 처리 파이프라인

```
사진 → [ preprocessing ] → [ tracing ] → [ rendering ] → SVG
         ink / blur,          skeleton      bezier
         edge detection,      join          color
         thinning, crop       simplify      SVG 생성
                              smooth
                              selection
```

1. **Preprocessing** — 선화/사진 판별 → (선화) Otsu 잉크 이진화 / (사진) Gaussian blur → Sobel → 비최대 억제 → 히스테리시스 → Zhang-Suen 세선화 → (Auto-crop 시) 피사체 영역만 잘라 재전처리
2. **Tracing** — 골격 그래프에서 가지 단위 추적 → 끊긴 가지 잇기 → RDP 단순화 → Chaikin smoothing → 점수 기반 선 선택
3. **Rendering** — Catmull-Rom → cubic Bézier 변환 → 에지 강도 기반 두께 → (Pastel 모드) 파스텔 배경 레이어 합성 → SVG 출력

### 문서

| 문서 | 내용 |
|------|------|
| [docs/pipeline.md](docs/pipeline.md) | 단계별 데이터 흐름, 파라미터, 기준값 |
| [docs/improvements.md](docs/improvements.md) | 선화 품질 개선 기록과 실패한 시도 |
| [docs/refactoring.md](docs/refactoring.md) | 레이어 규칙, 구조 정리 기록, 골든 출력 검증법 |
| [docs/palette.md](docs/palette.md) | Pastel 모드 배경 색 계산과 실측값 |
| [docs/bem.md](docs/bem.md) | CSS 클래스 네이밍 규칙, UI 서체·대비·정렬 결정 |

## 파라미터

| 파라미터 | 설명 | 범위 | 기본값 |
|---------|------|------|--------|
| Quality | 처리 해상도 | Original / High / Medium / Low | Medium |
| Color | 색상 모드 (Pastel은 원본 색을 흐린 배경으로 깔아준다) | B&W / Pastel | B&W |
| Auto-crop | 피사체 영역 자동 확대 (배경이 복잡하면 가드가 거부) | on / off | on |
| Edge | 에지 검출 감도 — **낮출수록 디테일이 늘어난다** | 80–99 | 90 |
| Stroke | 선 두께 기준값 (해상도에 비례해 조정) | 1.0–5.0 | 2.0 |
| Lines | 그릴 선의 **상한** — 후보 수를 넘으면 그림이 변하지 않는다 | 20–200 | 60 |

각 파라미터의 설명은 UI에도 컨트롤 아래 한 줄로 표시된다. 문구는
[docs/pipeline.md](docs/pipeline.md#파라미터-영향-범위)의 「파라미터 영향 범위」에서
가져오므로, 파이프라인 동작을 고치면 `index.html`의 `.field__hint`도 같이 고칠 것
([docs/bem.md](docs/bem.md#파라미터-설명은-항상-보이고-출처가-있다)).

## 알려진 한계

**사진**에서는 Sobel이 경계마다 윤곽을 만들기 때문에 굵은 선 하나가 평행한 두 선으로
나온다. 선화는 잉크 마스크 골격화로 해결했지만, 사진의 '선'은 붓 획이 아니라 명암
경계라 중심선 개념이 약해 같은 방법을 쓸 수 없다.

피사체가 화면에서 작으면 이 두 윤곽의 간격이 좁아져 얼굴 특징이 매듭처럼 엉킨다.
Auto-crop이 피사체를 확대해 대체로 해결하지만, 배경에 구조물이 많아 Auto-crop 가드가
작동하는 사진에서는 얼굴이 프레임의 일부에 머문다. 이목구비가 5~10px밖에 되지 않으면
어떤 추적 방식으로도 살릴 수 없다.

배경 선(천장 몰딩·벽 이음새)이 그릴 선 슬롯을 가져가는 문제도 남아 있다.
Auto-crop이 걸리는 사진에서만 해결된다. **배경에 글자 간판 같은 구조물이 있으면
Auto-crop이 사람 대신 그 구조물을 피사체로 고른다** — 가드가 정상적으로
크롭을 거부하므로 배경이 프레임에 남는다. 실측에서 40슬롯 중 18개가 배경으로 갔다.

**안경 쓴 얼굴의 눈**은 그려지지만 작다. 최근접점 잇기로 눈 후보가
32.9px에서 51.7px까지 커졌으나, 세 조각 중 하나(20.7px)는 몸통에서도 5px 넘게
떨어져 붙지 않는다.

기본 Lines가 60인 것도 이 때문이다. 배경이 배분을 독점하므로 슬롯을 넉넉히
줘야 이목구비까지 돌아간다 (실측: 같은 사진에서 30이면 눈·코·입이 하나도
못 들어오고 60이면 다 들어온다). 배경이 단순한 사진에서는 낮춰서 쓰면 된다.

자세한 근거와 측정값은 [docs/improvements.md](docs/improvements.md)
개선 G·K·L·M·N·Q에 있다.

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
    point.rs, weighting.rs       전 모듈이 쓰는 값 (좌표, 굵기·점수의 근거 필드)
    normalize.rs                 min..max 정규화 (stroke·selection 공유)
    preprocessing/               이미지 → 골격 (blur, ink, edge, thinning, crop)
                                 ink: 선화 판별 + Otsu 이진화 + 거리 변환
                                 edge: Sobel + 비최대 억제 + 히스테리시스
    tracing/                     에지 맵 → 폴리라인 (skeleton, join, simplify, smooth, selection)
    rendering/                   폴리라인 → SVG (bezier, color, stroke, svg)
  src/application/               파이프라인 오케스트레이션
  src/infrastructure/            WASM 바인딩, 이미지 디코드, 디버그 PNG 인코딩

front/                         Vite + TypeScript (클린 아키텍처)
  src/domain/                    타입, 상수
  src/application/               상태, 스텝 실행, 이미지 적재, 카메라 유스케이스
  src/infrastructure/            WASM 래퍼, 파일/카메라 장치 I/O
  src/ui/                        DOM 조작 전담 (상태·스텝·작업영역·파라미터)
```

DOM 조작은 `ui/`에만, 외부 I/O는 `infrastructure/`에만 둔다.
자세한 레이어 규칙과 리팩토링 기록은 [docs/refactoring.md](docs/refactoring.md).
