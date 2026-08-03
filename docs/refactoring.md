# 리팩토링 기록 — 구조 정리 (동작 무변경)

알고리즘·파라미터·임계값은 **하나도 건드리지 않았다.** 코드가 어디에 있는지,
누가 누구를 아는지만 바꿨다. 골든 출력으로 검증했고(문서 끝), 그래도 달라진
두 곳은 「동작 차이」 절에 적었다.

## 왜

기능이 쌓이면서 두 가지가 어긋나 있었다.

- **`pipeline.rs`가 잡동사니 서랍이 됐다** (357줄). 오케스트레이션 외에 stroke 두께
  계산, 해상도 비례 기준값 3개, 크롭 안전망, 에러 SVG 생성이 함께 있었다.
  전부 특정 도메인 단계의 규칙인데 그 단계 밖에 살고 있었다.
- **프론트 레이어 의존이 역방향이었다.** `infrastructure/file.ts`가
  `application/pipeline.ts`와 `ui/dom.ts`를 import하고, `application/pipeline.ts`가
  `dom.resultContainer.innerHTML`을 직접 만졌다. 바깥 껍데기가 안쪽을 부르고
  안쪽이 껍데기를 만지는 상태였다.

## core — 규칙을 그 규칙을 쓰는 모듈로

| 옮긴 것 | 어디서 | 어디로 | 이유 |
|---------|--------|--------|------|
| `Weighting` + `average_along()` | `pipeline.rs` + `edge.rs` | `domain/weighting.rs` | 전처리가 만들고 선택·굵기가 읽는 공유 값. `edge.rs`에 있던 `average_magnitude` 때문에 tracing이 preprocessing을 import하고 있었다 |
| `MIN_BRANCH_RATIO`, `min_branch_pixels()` | `pipeline.rs` | `tracing/skeleton.rs` | 가지 추적의 잡음 기준 |
| `EPSILON_REFERENCE_DIMENSION`, `scaled_epsilon()` | `pipeline.rs` | `tracing/simplify.rs` | RDP의 기준 해상도 |
| stroke 상수 4개 + `compute_stroke_weights()` | `pipeline.rs` | `rendering/stroke.rs` (신규) | 굵기는 렌더링 규칙 |
| `keep_longest_contour()` | `pipeline.rs` | `crop.rs`의 `extend_to_longest_contour()` | 크롭 가드 4개 중 하나만 다른 파일에 있었다 |
| `create_error_svg()` | `pipeline.rs` | `rendering/svg.rs` | application이 SVG 마크업을 만들고 있었다 |
| `polylines_to_svg_lines()` | `infrastructure/debug_output.rs` | `rendering/svg.rs`의 `create_svg_polylines()` | 폴리라인 → SVG는 도메인 렌더링. infrastructure에는 외부 크레이트가 필요한 PNG 인코딩만 남았다 |

새로 생긴 공유 모듈:

- `domain/normalize.rs` — `min_max()`. 선 선택과 stroke 두께가 각자 갖고 있던
  min..max 정규화(경계값 `1e-10` 판정까지 동일)를 하나로 합쳤다. 구간이 없으면
  `None`을 주고, 대체값은 호출자가 정한다 (선택은 1.0, 굵기는 기본 굵기).
- `domain/rendering/stroke.rs` — 두 경로의 굵기 규칙.

경계가 좁아진 것들:

- `Weighting::field()`가 **비공개**가 됐다. 바깥은 `average_along()`으로만 읽는다 —
  「사진 magnitude인지 선화 반경인지」를 잃을 여지가 사라졌다.
- `trace_branches()`가 `min_pixels` 인자를 받지 않고 스스로 계산한다.
  두 호출 지점이 같은 값을 넘기고 있었으므로 어긋날 수 있는 구멍이었다.
- `stroke::weights()`가 `(polylines, indices)` 대신 선택된 폴리라인 슬라이스를
  받는다. `pipeline.rs`가 step 2·3에서 같은 `Vec<&[Point]>`를 재사용해
  step 2의 복사가 없어졌다.
- `svg.rs`가 헤더·흰 배경·path 요소를 한 곳에서 만든다 (3중 중복 제거).
- `crop.rs`의 `find_dense_region()`을 `to_pixel_region()`·`prefix_sums()`로 쪼개고,
  인자 6개였던 `outside_is_empty()`가 `CropRegion`을 받아 4개가 됐다.
- `selection.rs`의 무게중심 계산이 `centroid()` 하나로 합쳐졌다 (셀 배정·중심 가중치).
- `decode.rs`의 `decode_image()` 삭제 — 호출자가 하나뿐인 공개 래퍼였다.

결과: `pipeline.rs` 357줄 → 201줄. `process()`가 `preprocess` → `subject_region`
→ `trace` → `select` → `render` 순서로만 읽힌다.

## front — 안쪽이 껍데기를 만지지 않게

```
main.ts                합성 루트 — 이벤트 바인딩만
application/           유스케이스: startup, pipeline(스텝), image(적재), camera
infrastructure/        장치·플랫폼 I/O만. application·ui를 import하지 않는다
ui/                    DOM 조작 전담: status, steps, workspace, camera, params, dom
```

- `infrastructure/file.ts`가 `readImageFile()`·`measureLongestSide()`만 하는
  순수 I/O가 됐다. 상태 변경·미리보기·Quality 옵션·첫 변환 트리거는
  `application/image.ts`로 올라갔다.
- `infrastructure/camera.ts`가 video/canvas 엘리먼트를 **인자로** 받는다.
  `dom`을 아는 쪽은 `application/camera.ts`다.
- `infrastructure/wasm.ts`가 `runPipeline(buffer, step, params)`를 노출한다.
  플랫 인자 10개의 순서를 아는 프론트 코드가 여기 한 곳뿐이다.
- `application/pipeline.ts`에 DOM 리터럴이 없다. `ui/steps.ts`(스텝 표시)와
  `ui/workspace.ts`(미리보기·결과)의 이름 붙은 함수를 부른다.
- `main.ts`의 Debug 토글이 `resetSteps()`를 부른다 — 같은 5줄을 복붙해 갖고 있었다.
  파라미터 변경 리스너 3곳의 중복 조건도 `rerunFinalStep()` 하나로 합쳤다.
- `initWasm()`이 상태를 만지지 않는다 (infrastructure → application 의존 제거).
  `application/startup.ts`가 결과를 받아 `wasmReady`를 세운다.

**남긴 것:** application → ui 방향의 의존 (`getParameters`, `showStatus`,
`isDebugMode`). 완전히 뒤집으려면 뷰 포트를 주입해야 하는데, 500줄짜리
프론트엔드에 그 간접층을 넣는 편이 더 나쁘다고 판단했다. 대신 **DOM 접근은
`ui/`에만** 이라는 규칙은 지켰다.

## 레이어 규칙 요약

새 코드를 어디 둘지 정할 때 이 순서로 묻는다.

| 질문 | 그렇다면 |
|------|---------|
| 외부 세계(파일·카메라·WASM·이미지 디코드)를 만지나? | `infrastructure/` |
| DOM을 만지나? | `ui/` (front) |
| 픽셀·좌표·점수만 다루는 순수 계산인가? | `domain/` (core) |
| 위 단계들을 순서대로 엮는 일인가? | `application/` |

core에서 한 가지 더: **기준값은 그 값을 쓰는 모듈에 둔다.** 해상도 비례
기준값 4개(`min_branch_pixels`·`scaled_epsilon`·`min_length`·`scaled_width`)가
각각 skeleton·simplify·selection·stroke 안에 있는 이유다. `pipeline.rs`에
모아두면 그 파일이 다시 서랍이 되고, 규칙을 고칠 때 쓰는 쪽을 보지 않게 된다.
`JOIN_GAP`만 `pipeline.rs`에 남았다 — 잇기 단계의 값이지만 해상도에 비례시키면
안 되는 예외라 오케스트레이터에서 명시적으로 넘긴다.

## 동작 차이 (2곳, 의도적)

구조만 바꾸려 했지만 중복을 합치면서 두 곳이 달라졌다. 둘 다 그대로 뒀다.

| 차이 | 이유 | 영향 |
|------|------|------|
| Debug step 2의 `stroke-width`가 `2.6666666666666665` → `2.7` | path 요소를 최종 SVG와 공유. 디버그 SVG만 전체 정밀도로 출력하고 있었다 | 렌더링 결과 동일. 경로 데이터(`d`)는 바이트 단위로 같다 |
| 카메라 캡처에서 canvas 2d 컨텍스트를 못 얻으면 '캡처 실패'가 뜬다 | 원래는 `return`만 하고 아무 말도 없었다 | 실질적으로 도달 불가능한 분기. 침묵보다 알리는 편이 낫다고 판단 |

## 검증 방법

동작 무변경을 눈으로 확인할 수는 없으므로 골든 출력을 비교했다. 그때 쓴 방법을
**커밋되는 테스트로 남겼다** (`core/tests/golden.rs`) — 다음 리팩토링은 하네스를
다시 만들 필요가 없다.

```bash
npm run test        # 골든 비교 + 커버리지 불변식
npm run diagnose    # 값이 깨졌을 때 viewBox·path 개수를 찍어본다
```

`process()` 출력의 길이와 FNV-1a 해시를 13개 케이스에 대해 박아뒀다. 네이티브로
돌아간다 — wasm-bindgen은 호스트 타깃에서도 컴파일되므로 브라우저가 필요 없다.
값이 달라지면 테스트가 **붙여넣을 블록을 그대로 찍어준다.** 의도한 변경이면
붙여넣고 이유를 커밋 메시지에 남긴다.

입력은 코드에서 생성한다 (픽스처 파일 없음). 두 전처리 경로를 모두 타도록
만들어져 있고, 그 사실 자체를 테스트가 검사한다 — 해시가 다 맞아도 입력이
한쪽 경로만 타면 검증의 절반이 조용히 죽기 때문이다.

| 테스트 | 지키는 것 |
|--------|----------|
| `golden_outputs_unchanged` | 13개 케이스의 출력 (step 1/2/3 × B&W/Pastel × 크롭 on·off × 굵기·해상도·Lines 변형) |
| `paths_are_covered` | 합성 선화가 **잉크 경로**를, 합성 사진이 **에지 경로**를 탄다 |
| `crop_branch_is_exercised` | 자동 크롭이 실제로 발동한다 (= 2패스 전처리가 검사된다). 선화 입력도 크롭이 걸리게 만들어, 「판정은 1패스에서 한 번만」 불변식까지 덮는다 |
| `bad_input_returns_error_svg` | 잘못된 입력이 패닉이 아니라 에러 SVG로 끝난다 (WASM에서 패닉은 복구 불가) |

**테스트가 실제로 회귀를 잡는지 확인했다.** `MIN_STROKE_SCALE`을 0.75 → 0.70으로
바꿔보니 13개 중 **정확히 4개**(사진 경로 케이스 전부)가 실패했다. 그 상수는
잉크 경로에 영향이 없으므로 기대한 그대로다.

### 리팩토링 당시의 결과

임시 하네스로 실제 사진(`image.png`, 마티스 원화 스캔)까지 포함해 15개 케이스를
비교했고, **13개가 바이트 단위로 동일**했다. 나머지 2개는 위 「동작 차이」의
`stroke-width` 자릿수뿐이다.

그 2개가 정말 포맷 차이인지는 따로 증명했다. 길이 감소가 path 하나당 정확히
15바이트(17개 path에서 255, 7개에서 105)여서 다른 변화가 섞였을 여지가 없고,
포맷을 `{}`로 되돌리자 step 1·2가 기준값과 **완전히 일치**했다 (대신 step 3이
어긋났다 — 최종 SVG는 원래부터 `{:.1}`이었다).

**교훈:** 「동작 무변경」은 주장이 아니라 측정이다. 이 리팩토링에서 실제로
바뀐 두 곳은 둘 다 **눈으로 코드를 읽어서는 예상하지 못한 것**이었고
(포맷 문자열 하나, 도달 불가능한 early return), 골든 비교가 잡아냈다.
