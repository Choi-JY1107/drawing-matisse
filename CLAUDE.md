# CLAUDE.md

이 파일은 Claude Code (claude.ai/code)가 이 저장소에서 작업할 때 참고하는 가이드입니다.

## 프로젝트 개요

사진을 선화(line-art) SVG로 변환하는 웹 앱. Rust/WASM 이미지 처리 파이프라인 + TypeScript 프론트엔드.

## 아키텍처

모노레포 내 두 패키지. 양쪽 모두 클린 아키텍처(domain / application / infrastructure) 적용.

### `core/` — Rust WASM 크레이트

```
src/
  lib.rs                    모듈 선언만
  domain/                   순수 알고리즘 (WASM/IO 의존 없음)
    point.rs                  Point 구조체 (전 모듈 공유)
    preprocessing/            이미지 → 에지 맵
      blur.rs                   grayscale, gaussian blur
      ink.rs                    선화 판별(평탄 비율) + Otsu 이진화 + 거리 변환
      edge.rs                   Sobel → 비최대 억제 → 히스테리시스, average_magnitude 공유
      crop.rs                   에지 밀도로 피사체 영역 탐색 (자동 크롭)
                                 pipeline의 keep_longest_contour가 머리 잘림을 막는다
      thinning.rs               Zhang-Suen 세선화 (1픽셀 골격)
    tracing/                  에지 맵 → 폴리라인
      skeleton.rs               골격을 픽셀 그래프로 보고 가지 단위 추적
      join.rs                   끊긴 가지를 방향이 이어지는 쪽으로 재연결
      simplify.rs               RDP 단순화 (epsilon은 해상도 비례)
      smooth.rs                 Chaikin corner cutting
      selection.rs              점수(길이·강도·곡률·중심) 기반 공간 분산 선택
    rendering/                폴리라인 → SVG
      bezier.rs                 Catmull-Rom → cubic Bézier
      color.rs                  8x8 격자 색상 샘플링 → 파스텔 매핑
      svg.rs                    SVG 문자열 생성 (흑백/파스텔)
  application/
    pipeline.rs               process 오케스트레이션 + stroke 두께 계산
  infrastructure/
    wasm_bindings.rs          #[wasm_bindgen] 진입점, console_log
    decode.rs                 이미지 디코드 + 리사이즈
    debug_output.rs           PNG/base64 인코딩, 디버그 시각화
```

파이프라인 (step 1–3):
선화/사진 판별 → (선화) Otsu 잉크 / (사진) blur → Sobel → 비최대 억제 → 히스테리시스 → 세선화 → (자동 크롭 시 크롭 후 재전처리) → 골격 가지 추적 →
가지 잇기 → RDP → Chaikin → 점수 기반 선택 → Bézier → SVG.
step 1은 base64 PNG, step 2–3은 SVG 문자열 반환.

### `front/` — Vite + TypeScript 프론트엔드

```
src/
  main.ts                   진입점: initWasm + 이벤트 바인딩
  domain/
    types.ts                  PipelineParams, AppState 인터페이스
    constants.ts              스텝 이름/설명, UI 미노출 기본 파라미터
  application/
    state.ts                  앱 상태 객체
    pipeline.ts               runStep, resetSteps
  infrastructure/
    wasm.ts                   WASM 초기화
    file.ts                   파일 읽기, 프리뷰, quality 옵션
    camera.ts                 웹캠 스트림 열기/촬영/닫기
  ui/
    dom.ts                    타입 지정된 DOM 요소 참조
    status.ts                 showStatus, updateDebugUI, delay
    params.ts                 getParameters, setupParamListener
```

`core/pkg/`가 자체 `core.d.ts`를 내보내므로 별도 WASM 타입 선언 파일은 없다.

## 빌드 및 실행

```bash
npm run build        # 전체 빌드 (core WASM + front)
npm run dev          # 프론트 개발 서버
npm run lint         # 전체 lint (rustfmt + clippy + ESLint + Prettier check)
npm run format       # 전체 포맷 (rustfmt + Prettier)
npm run typecheck    # TypeScript 타입 체크
```

WASM을 먼저 빌드해야 프론트가 `core/pkg/`에서 import 가능.

## 코드 컨벤션

- **클린 코드** 원칙을 따를 것
- **else 사용 금지** — 아래 패턴으로 대체:
  - 함수 흐름: early return, guard clause
  - Rust 값 분기: `match true/false =>`, `match () { _ if ... => }`
  - Rust 배열 접근: `.get().copied().unwrap_or()`
  - TypeScript: 삼항 연산자 `? :`
- **클린 아키텍처** 레이어 준수: domain(순수 로직) → application(오케스트레이션) → infrastructure(외부 I/O, WASM 바인딩)
- 변경 사항에 대한 문서는 `docs/`에 정리
- **구조, 로직, 기획이 바뀌면 항상 README.md와 docs/ 문서를 함께 업데이트할 것**
- **커밋 전에 반드시 `npm run lint` 실행** — Rust clippy + ESLint 통과 필수

## 주요 사항

- Vite 설정(`vite.config.ts`)에서 상위 디렉토리 접근 허용(`fs.allow: ['..']`), `core`를 의존성 최적화에서 제외
- `process` WASM 함수가 단일 진입점 (step: 1=preprocessing, 2=tracing, 3=rendering).
  플랫 파라미터 10개를 받아 `PipelineConfig`로 묶는다 — 파라미터를 추가하면
  `wasm_bindings.rs`, `PipelineConfig`, `types.ts`, `params.ts`, `pipeline.ts`,
  `dom.ts`, `index.html`을 모두 고쳐야 한다
- **전처리는 두 경로다** (`pipeline.rs`의 `Weighting`). 선화면 잉크 골격 + 원본 획
  두께, 사진이면 에지 골격 + 에지 강도. 판정은 평탄 비율로 하고 **1패스에서 한 번만**
  한다 (크롭마다 다시 재면 같은 그림이 패스별로 다른 경로로 간다)
- **기준값은 해상도에 비례시킬 것.** 자동 크롭이 작업 영역을 800px에서 300px로
  줄이면 고정 픽셀 기준값은 전부 어긋나 이목구비를 걸러낸다 (`min_branch_pixels`,
  `scaled_epsilon`, `selection::min_length`, `scaled_stroke_width`). 단, `JOIN_GAP`은 예외다 — 에지
  끊김은 픽셀 단위 현상이라 비례시키면 큰 이미지에서 무관한 선끼리 엉킨다
- **자동 크롭 때문에 전처리가 2패스**다 (`pipeline.rs`). 1패스로 피사체 영역을
  찾고 그 영역만 잘라 다시 전처리한다. 크롭이 없으면 1패스 결과를 재사용한다.
  전처리 단계를 고칠 때는 `preprocess()` 한 곳만 보면 된다
- **에지 임계값은 국소값이다** (`edge.rs`의 `compute_local_thresholds`).
  16x16 타일별 백분위를 이중선형 보간해 픽셀마다 다른 임계값을 쓴다. 전역값이
  상한이라 에지를 더할 뿐 빼지 않는다 — 이 성질을 깨면 선화 경로가 퇴행한다
- **자동 크롭이 배경을 피사체로 고를 수 있다.** `find_dense_region`은 「에지가
  촘촘한 곳 = 피사체」를 가정한다. 배경에 글자 간판이 있으면 전제가 뒤집히고,
  가드3(`MAX_OUTSIDE_DENSITY_RATIO`)이 크롭을 거부해 전체를 쓴다.
  **가드를 느슨하게 하면 배경으로 확대되어 더 나빠진다** (docs/improvements.md 개선 Q)
- **문제를 「검출 / 추적 / 선택」 중 어디서 찾을지 먼저 정할 것.** 「X가 안 보인다」는
  보고를 받으면 ① 에지 맵을 **확대해서** X가 있는지 ② 후보 폴리라인에 있는지
  ③ 선택됐는지 ④ 어떻게 그려지는지를 순서대로 본다. 개선 Q에서는 ①에서
  「렌즈 안의 사각형은 눈이 아니라 반사광」이 바로 드러났다.
  진단용 네이티브 하네스 만드는 법은 docs/improvements.md 「측정 방법」에 있다
- 테스트 프레임워크 미설정
- Rust 프로필: `opt-level = "s"` + LTO (작은 WASM 바이너리)
- TypeScript strict 모드, Vite가 esbuild로 트랜스파일
