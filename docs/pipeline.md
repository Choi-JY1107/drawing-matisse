# 처리 파이프라인

## 전체 데이터 흐름

```
[사진 파일]
    │
    ▼  front: infrastructure/file.ts — FileReader로 Uint8Array 변환
    │
    ▼  front: application/pipeline.ts — 파라미터 수집 후 WASM 호출
    │
    ▼  front: infrastructure/wasm.ts — process_step() 호출
    │
    ════════════════ WASM 경계 ════════════════
    │
    ▼  core: infrastructure/wasm_bindings.rs — #[wasm_bindgen] 진입점
    │
    ▼  core: infrastructure/decode.rs — 바이트 → DynamicImage 디코드 + 리사이즈
    │
    ▼  core: application/pipeline.rs — 아래 domain 단계들을 순서대로 오케스트레이션
    │
    │  ┌─── preprocessing (이미지 → 에지 맵) ───┐
    │  │  blur.rs      grayscale + gaussian blur │
    │  │  edge.rs      Sobel 에지 검출           │
    │  │  thinning.rs  에지 얇게 처리 (선택적)    │
    │  └─────────────────────────────────────────┘
    │
    │  ┌─── tracing (에지 맵 → 폴리라인) ───────┐
    │  │  contour.rs   연결 영역 탐색 + 선 추적   │
    │  │  simplify.rs  RDP 단순화                │
    │  │  selection.rs top-N 선택                 │
    │  └─────────────────────────────────────────┘
    │
    │  ┌─── rendering (폴리라인 → SVG) ─────────┐
    │  │  bezier.rs    Catmull-Rom → Bézier 곡선 │
    │  │  svg.rs       SVG 문자열 생성            │
    │  └─────────────────────────────────────────┘
    │
    ════════════════ WASM 경계 ════════════════
    │
    ▼  front: application/pipeline.ts — SVG 문자열을 DOM에 삽입
    │
[SVG 선화 렌더링]
```

## 파이프라인 단계별 상세

### preprocessing — 이미지 → 에지 맵

| 단계 | 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|------|
| 1 | decode.rs | `&[u8]` 원본 바이트 | `DynamicImage` | 이미지 디코드 + 리사이즈 |
| 2 | blur.rs | `DynamicImage` | `GrayImage` | 흑백 변환 |
| 3 | blur.rs | `GrayImage` | `GrayImage` | Gaussian blur (노이즈 제거) |
| 4 | edge.rs | `GrayImage` | `Vec<bool>` + 방향/크기 | Sobel 에지 검출 (백분위 임계값) |
| 4.5 | thinning.rs | `Vec<bool>` | `Vec<bool>` | 에지 얇게 처리 (0=없음, 1=Zhang-Suen, 2=NMS, 3=Erosion) |

### tracing — 에지 맵 → 폴리라인

| 단계 | 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|------|
| 5 | contour.rs | `Vec<bool>` | `Vec<Vec<(u32,u32)>>` | BFS로 연결 영역 탐색 (최소 50px) |
| 6 | contour.rs | `Vec<(u32,u32)>` | `Vec<Vec<Point>>` | 최근접 이웃 순서로 추적, max_jump 초과 시 분리 |
| 7 | simplify.rs | `Vec<Point>` | `Vec<Point>` | RDP 알고리즘으로 점 수 축소 |
| 8 | selection.rs | `Vec<Vec<Point>>` | `Vec<&Vec<Point>>` | 길이순 정렬 후 상위 N개 선택 |

### rendering — 폴리라인 → SVG

| 단계 | 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|------|
| 9 | bezier.rs | `Vec<Point>` | `String` (SVG path) | Catmull-Rom → cubic Bézier 제어점 계산 |
| 9 | svg.rs | `Vec<String>` | `String` (SVG) | `<svg>` + `<path>` 조합 |

## Debug 모드

일반 모드에서는 step 9(최종)만 실행. Debug 모드에서는 step 3부터 하나씩 실행하며 중간 결과 확인 가능.

- **step 3–5** → base64 PNG 이미지로 반환 (blur, edge, components 시각화)
- **step 6–9** → SVG 문자열로 반환 (polyline, simplified, selected, bezier)

## 파라미터 영향 범위

```
Quality(해상도)  ──→ decode 단계 리사이즈
Edge(임계값)     ──→ Sobel 에지 검출 백분위
Simplify(epsilon)──→ RDP 단순화 허용 오차
Lines(개수)      ──→ top-N 선택
Stroke(두께)     ──→ SVG stroke-width
Max Jump(거리)   ──→ 폴리라인 분할 임계 거리
```
