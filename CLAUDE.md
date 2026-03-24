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
      edge.rs                   Sobel 에지 검출
      thinning.rs               Zhang-Suen, NMS, erosion
    tracing/                  에지 맵 → 폴리라인
      contour.rs                연결 영역 탐색, 폴리라인 추적
      simplify.rs               RDP 단순화, 곡률 필터
      selection.rs              top-N 선택
    rendering/                폴리라인 → SVG
      bezier.rs                 Catmull-Rom → cubic Bézier
      svg.rs                    SVG 문자열 생성
  application/
    pipeline.rs               process_image + process_step 오케스트레이션
  infrastructure/
    wasm_bindings.rs          #[wasm_bindgen] 진입점, console_log
    decode.rs                 이미지 디코드 + 리사이즈
    debug_output.rs           PNG/base64 인코딩, 디버그 시각화
```

파이프라인 (step 3–9): blur → Sobel → thinning → components → trace → RDP → top-N → Bézier → SVG.
step 3–5는 base64 PNG, step 6–9는 SVG 문자열 반환.

### `front/` — Vite + TypeScript 프론트엔드

```
src/
  main.ts                   진입점: initWasm + 이벤트 바인딩
  domain/
    types.ts                  PipelineParams, AppState 인터페이스
    constants.ts              스텝 이름/설명
  application/
    state.ts                  앱 상태 객체
    pipeline.ts               runNextStep, runFinalStep, resetSteps
  infrastructure/
    wasm.ts                   WASM 초기화 + 타입 래퍼
    file.ts                   파일 읽기, 프리뷰, quality 옵션
  ui/
    dom.ts                    타입 지정된 DOM 요소 참조
    status.ts                 showStatus, updateDebugUI, delay
    params.ts                 getParameters, setupParamListener
  wasm.d.ts                 WASM 모듈 타입 선언
```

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
- `process` WASM 함수가 단일 진입점 (step: 1=preprocessing, 2=tracing, 3=rendering)
- 테스트 프레임워크 미설정
- Rust 프로필: `opt-level = "s"` + LTO (작은 WASM 바이너리)
- TypeScript strict 모드, Vite가 esbuild로 트랜스파일
