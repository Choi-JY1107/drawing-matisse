# 처리 파이프라인

## 전체 데이터 흐름

```
[사진 파일 또는 웹캠 캡처]
    │
    ▼  front: infrastructure/file.ts — File → Uint8Array (camera.ts는 canvas → Blob → Uint8Array)
    │
    ▼  front: ui/params.ts — UI 값 + 하드코딩 기본값을 PipelineParams로 수집
    │
    ▼  front: application/pipeline.ts — core/pkg의 process() 직접 호출
    │        (infrastructure/wasm.ts는 WASM 초기화만 담당)
    │
    ════════════════ WASM 경계 ════════════════
    │
    ▼  core: infrastructure/wasm_bindings.rs — #[wasm_bindgen] 진입점, 플랫 인자 → PipelineConfig
    │
    ▼  core: infrastructure/decode.rs — 바이트 → DynamicImage 디코드 + 리사이즈
    │
    ▼  core: application/pipeline.rs — 아래 domain 단계들을 순서대로 오케스트레이션
    │
    │  ┌─── preprocessing (이미지 → 에지 맵) ─────────┐
    │  │  blur.rs      grayscale + gaussian blur      │
    │  │  edge.rs      Sobel 에지 검출 (+ magnitudes) │
    │  │  thinning.rs  Zhang-Suen 세선화 (1픽셀 골격)  │
    │  │  crop.rs      피사체 영역 탐색 → 크롭 후 재전처리 │
    │  └──────────────────────────────────────────────┘
    │                                    └─ step 1 → base64 PNG 반환
    │  ┌─── tracing (에지 맵 → 폴리라인) ─────────────┐
    │  │  contour.rs   연결 영역 탐색 + 선 추적        │
    │  │  simplify.rs  RDP 단순화                     │
    │  │  smooth.rs    Chaikin corner cutting         │
    │  │  selection.rs 점수 기반 공간 분산 선택         │
    │  └──────────────────────────────────────────────┘
    │                                    └─ step 2 → 디버그 SVG(직선) 반환
    │  ┌─── rendering (폴리라인 → SVG) ───────────────┐
    │  │  pipeline.rs  에지 강도 기반 stroke 두께      │
    │  │  bezier.rs    Catmull-Rom → Bézier 곡선      │
    │  │  color.rs     8x8 격자 색상 → 파스텔 매핑     │
    │  │  svg.rs       SVG 문자열 생성                │
    │  └──────────────────────────────────────────────┘
    │
    ════════════════ WASM 경계 ════════════════
    │
    ▼  front: application/pipeline.ts — SVG 문자열을 DOM에 삽입 (step 1은 <img> base64)
    │
[SVG 선화 렌더링]
```

## 파이프라인 단계별 상세

### preprocessing — 이미지 → 에지 맵

| 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|
| decode.rs | `&[u8]` 원본 바이트 | `DynamicImage` | 이미지 디코드 + Lanczos3 리사이즈 (max_dimension=0이면 원본 유지) |
| blur.rs | `DynamicImage` | `GrayImage` | 흑백 변환 |
| blur.rs | `GrayImage` | `GrayImage` | 분리형 Gaussian blur (수평 → 수직, 노이즈 제거) |
| edge.rs | `GrayImage` | `Vec<bool>` edges + `Vec<f64>` magnitudes | Sobel 에지 검출, gradient magnitude의 백분위를 임계값으로 사용 (백분위 상한 99.5) |
| thinning.rs | `Vec<bool>` | `Vec<bool>` | Zhang-Suen 세선화 — 에지 밴드를 1픽셀 폭 골격으로 축소 |
| crop.rs | `Vec<bool>` | `CropRegion` | 에지의 `KEEP_RATIO`를 담는 최소 영역 탐색 (Auto-crop 시) |

> `step == 1`이면 여기서 `edges_to_png_base64()`로 **세선화된** 에지 맵을 base64 PNG로 반환.

### 자동 크롭 — 2패스 전처리

`auto_crop`이 켜져 있으면 전처리를 두 번 한다.

1. 전체 이미지로 에지 맵을 만들고 `crop::find_dense_region()`으로 피사체 영역을 찾는다
2. 그 영역만 잘라 blur → Sobel → 세선화를 **다시** 수행한다

재계산이 낭비처럼 보이지만 두 가지를 얻는다.

- 피사체가 화면을 채워 얼굴 특징이 충분한 픽셀을 갖는다
- 에지 임계값 백분위가 피사체 기준으로 다시 계산되어 디테일이 늘어난다

크롭 영역이 원본과 같으면 1패스 결과를 그대로 재사용해 재계산하지 않는다.

**과잉 크롭 방지 가드 3개** (하나라도 걸리면 크롭하지 않음):

| 가드 | 조건 |
|------|------|
| `SKIP_CROP_AREA_RATIO` | 크롭 결과가 원본의 85% 이상이면 무의미 |
| `MIN_SIDE_RATIO` | 한 변이 원본의 30%보다 짧으면 중심 기준으로 넓힘 |
| `MAX_OUTSIDE_DENSITY_RATIO` | 버리는 영역의 에지 밀도가 남기는 영역의 25%를 넘으면 중단 |

마지막 가드가 핵심이다. 이미 피사체가 화면을 채운 사진은 버리는 쪽에도 내용이
있으므로 크롭이 차단된다. 이 가드가 없으면 인물 사진에서 가장 촘촘한 얼굴
부위로만 확대해 머리가 잘려나간다.

### 세선화가 필요한 이유

Sobel은 경계마다 여러 픽셀 두께의 밴드를 만든다. 이 밴드를 최근접 이웃으로 추적하면
밴드 양쪽을 지그재그로 왕복하며 선이 털처럼 흔들린다. Zhang-Suen으로 골격만 남기면
추적 경로가 하나로 확정되어 매끄러운 단일 선이 나온다.

단, 세선화는 밴드를 얇게 만들 뿐 **굵은 선의 양쪽 윤곽을 하나로 합치지는 않는다.**
원본의 굵은 붓선은 여전히 평행한 두 선으로 남는다 (Sobel의 본질적 한계).

### tracing — 에지 맵 → 폴리라인

| 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|
| contour.rs | `Vec<bool>` | `Vec<Vec<(u32,u32)>>` | 8방향 BFS로 연결 영역 탐색 (최소 `MIN_COMPONENT_SIZE`=20px) |
| contour.rs | `Vec<(u32,u32)>` | `Vec<Vec<Point>>` | 최근접 이웃 순서로 추적, `max_jump` 초과 시 폴리라인 분리 (길이 1인 조각은 폐기) |
| simplify.rs | `Vec<Point>` | `Vec<Point>` | RDP 알고리즘으로 점 수 축소 (2점 미만은 폐기) |
| smooth.rs | `Vec<Point>` | `Vec<Point>` | Chaikin corner cutting 2회 반복 (75:25 분할) |
| selection.rs | `Vec<Vec<Point>>` + magnitudes | `Vec<usize>` | `MIN_LENGTH`(24px) 미만 제외 → 점수순 정렬 → 셀당 `MAX_PER_CELL` 상한으로 선택 → 자리가 남으면 상한 없이 채움 |

> `step == 2`이면 선택된 폴리라인을 `polylines_to_svg_lines()`로 직선 SVG로 반환.

### rendering — 폴리라인 → SVG

| 파일 | 입력 | 출력 | 설명 |
|------|------|------|------|
| pipeline.rs | magnitudes + 선택된 폴리라인 | `Vec<f64>` stroke weights | `edge::average_magnitude()` → **min..max 구간** 정규화 → `stroke * (0.4 + 0.6 * n)` |
| bezier.rs | `Vec<Point>` | `String` (SVG path) | Catmull-Rom → cubic Bézier 제어점 계산 (2점이면 직선 `L`) |
| color.rs | `DynamicImage` | `Vec<ColorCell>` | Pastel 모드에서만 실행. 8x8 격자 평균색 → hue 기준 파스텔 팔레트 매핑 |
| svg.rs | `Vec<(String, f64)>` (+ cells) | `String` (SVG) | `create_svg_bw()` 또는 `create_svg_pastel()` |

## Debug 모드

일반 모드에서는 최종 step(3)만 실행. Debug 모드에서는 step 1부터 하나씩 실행하며 중간 결과 확인 가능.

| step | 이름 | 반환 형식 | 내용 |
|------|------|----------|------|
| 1 | Preprocessing | base64 PNG | 세선화된 에지 맵 (흰 선 / 검은 배경) |
| 2 | Tracing | SVG | 선택된 폴리라인을 직선으로 렌더링 |
| 3 | Rendering | SVG | 최종 결과 (Bézier + 두께 변화 + 색상 모드) |

## 색상 모드

| 모드 | `color_mode` | 렌더링 |
|------|-------------|--------|
| B&W | 0 | 흰 배경 + 검은 선 |
| Pastel | 1 | 파스텔 격자 배경(`feGaussianBlur`로 블러 처리) + 검은 선 |

파스텔 배경의 블러 반경은 `max(긴 변 / 16, 10)`으로 이미지 크기에 비례한다.

## 파라미터 영향 범위

```
Quality(해상도)  ──→ decode 단계 리사이즈 (0=Original / 1200 / 800 / 400)
Auto-crop        ──→ 0=전체 사용 / 1=피사체 영역만 잘라 재전처리 (기본 켜짐)
Edge(임계값)     ──→ Sobel 에지 검출 백분위 (80–99, 기본 90)
Color(색상모드)  ──→ 0=흑백 / 1=파스텔 배경 (기본 흑백)
Stroke(두께)     ──→ stroke weight 계산의 기준값 (1.0–5.0, 기본 2.0)
```

UI에 노출되지 않는 하드코딩 파라미터 (`front/src/domain/constants.ts`):

| 상수 | 값 | 용도 |
|------|-----|------|
| `DEFAULT_BLUR` | 1.5 | Gaussian blur sigma |
| `DEFAULT_SIMPLIFY` | 3.0 | RDP epsilon |
| `DEFAULT_LINE_COUNT` | 30 | 최종 선택 선 개수 |
| `DEFAULT_MAX_JUMP` | 5 | 폴리라인 분리 거리 임계값 |

core 쪽 상수:

파이프라인 순서대로 정리했다.

| 상수 | 값 | 위치 | 용도 |
|------|-----|------|------|
| `MAX_PERCENTILE` | 99.5 | `edge.rs` | 백분위 상한 (100이면 에지가 0개가 됨) |
| `MAX_ITERATIONS` | 32 | `thinning.rs` | 세선화 반복 상한 |
| `GRID` | 16 | `crop.rs` | 에지 밀도 격자 |
| `KEEP_RATIO` | 0.55 | `crop.rs` | 크롭 영역이 담아야 할 에지 비율 |
| `MARGIN_CELLS` | 1 | `crop.rs` | 크롭 여백 (셀 단위) |
| `SKIP_CROP_AREA_RATIO` | 0.85 | `crop.rs` | 이 비율 이상이면 크롭 생략 |
| `MIN_SIDE_RATIO` | 0.3 | `crop.rs` | 크롭 한 변의 최소 비율 |
| `MAX_OUTSIDE_DENSITY_RATIO` | 0.25 | `crop.rs` | 버리는 영역 허용 밀도 배율 |
| `MIN_COMPONENT_SIZE` | 20 | `pipeline.rs` | 연결 영역 최소 픽셀 수 |
| `ITERATIONS` | 2 | `smooth.rs` | Chaikin 반복 횟수 |
| `MIN_LENGTH` | 24.0 | `selection.rs` | 선택 후보 최소 길이(px) |
| `MAX_PER_CELL` | 3 | `selection.rs` | 격자 셀당 선 개수 **상한** |
| `WIGGLE_FULL` | 2.5 | `selection.rs` | 곡률 만점 기준 (길이/양끝거리) |
| `EDGE_OF_FRAME_WEIGHT` | 0.25 | `selection.rs` | 화면 테두리 선의 점수 배율 |
| `GRID_COLS`/`GRID_ROWS` | 4 | `selection.rs` | 공간 분산 격자 |
| `GRID_COLS`/`GRID_ROWS` | 8 | `color.rs` | 파스텔 색상 샘플링 격자 |

### 선 선택 점수

```
score = length
      × (0.3 + 0.7 × 정규화된 에지 강도)    // 약한 에지 감점
      × (0.4 + 0.6 × 곡률)                  // 직선 감점
      × 중심 가중치                          // 테두리 감점
```

곡률은 `wiggle = 길이 / 양 끝점 거리`로 계산한다. 직선은 1.0, 닫힌 곡선은
양 끝점이 만나므로 만점을 준다.

> 이 점수화는 배경 직선(천장 몰딩 등) 억제를 노렸지만 **실패했다.**
> 후보 폴리라인 수가 `lineCount`에 근접하면 순위 조정으로 뺄 수 있는 선이
> 몇 개뿐이기 때문이다. 상세한 측정값과 이유는
> [improvements.md 개선 K](improvements.md)에 있다.
>
> 배경 문제는 결국 순위가 아니라 **자동 크롭**(위 「자동 크롭」 절)이 해결했다.
> 배경을 프레임에서 아예 빼는 방식이다.
