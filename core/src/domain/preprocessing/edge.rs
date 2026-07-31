use crate::domain::point::Point;
use image::GrayImage;

/// 폴리라인이 지나는 위치들의 gradient magnitude 평균.
/// 선 두께 계산(pipeline)과 선 선택 점수(selection)가 함께 쓴다.
pub fn average_magnitude(polyline: &[Point], magnitudes: &[f64], width: u32) -> f64 {
    if polyline.is_empty() {
        return 0.0;
    }

    let w = width as usize;
    let sum: f64 = polyline
        .iter()
        .map(|p| {
            let idx = p.y as usize * w + p.x as usize;
            magnitudes.get(idx).copied().unwrap_or(0.0)
        })
        .sum();

    sum / polyline.len() as f64
}

/// Sobel → 비최대 억제 → 히스테리시스 이중 임계값.
///
/// 반환하는 magnitude는 **억제 전 원본**이다. 선 두께(pipeline)와 선 선택 점수
/// (selection)가 이 값을 쓰는데, 폴리라인 점은 능선 위에 놓이므로 억제 여부와
/// 무관하게 같은 값을 읽는다.
pub fn compute_sobel_edges(gray: &GrayImage, threshold_percentile: f64) -> (Vec<bool>, Vec<f64>) {
    let (width, height) = gray.dimensions();
    let (magnitudes, sectors) = compute_gradients(gray);
    let thresholds = compute_local_thresholds(&magnitudes, width, height, threshold_percentile);
    let ridges = suppress_non_maxima(&magnitudes, &sectors, width, height);
    let edges = apply_hysteresis(&ridges, &thresholds, width, height);
    (edges, magnitudes)
}

/// 그라디언트 크기와 **4구역으로 양자화한 방향**.
///
/// 방향은 180도 주기라 4구역이면 능선의 양옆을 고르기에 충분하고,
/// gx·gy를 f64로 들고 다니는 대신 픽셀당 1바이트로 끝난다.
fn compute_gradients(gray: &GrayImage) -> (Vec<f64>, Vec<u8>) {
    let (width, height) = gray.dimensions();
    let w = width as i32;
    let h = height as i32;
    let count = (width * height) as usize;
    let mut magnitudes = vec![0.0; count];
    let mut sectors = vec![0_u8; count];

    let get_pixel = |x: i32, y: i32| -> f64 {
        gray.get_pixel(x.clamp(0, w - 1) as u32, y.clamp(0, h - 1) as u32)
            .0[0] as f64
    };

    for y in 0..h {
        for x in 0..w {
            let gx = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x - 1, y) - get_pixel(x - 1, y + 1)
                + get_pixel(x + 1, y - 1)
                + 2.0 * get_pixel(x + 1, y)
                + get_pixel(x + 1, y + 1);

            let gy = -get_pixel(x - 1, y - 1) - 2.0 * get_pixel(x, y - 1) - get_pixel(x + 1, y - 1)
                + get_pixel(x - 1, y + 1)
                + 2.0 * get_pixel(x, y + 1)
                + get_pixel(x + 1, y + 1);

            let idx = (y * w + x) as usize;
            magnitudes[idx] = (gx * gx + gy * gy).sqrt();
            sectors[idx] = quantize_direction(gx, gy);
        }
    }

    (magnitudes, sectors)
}

/// 각 구역에서 능선을 가로지르는 방향 (반대쪽은 부호를 뒤집어 쓴다)
const SECTOR_OFFSETS: [(i32, i32); 4] = [(1, 0), (1, 1), (0, 1), (-1, 1)];

fn quantize_direction(gx: f64, gy: f64) -> u8 {
    let mut degrees = gy.atan2(gx).to_degrees();

    // 그라디언트 방향은 180도 주기 — 부호만 다른 방향은 같은 능선이다
    if degrees < 0.0 {
        degrees += 180.0;
    }

    match degrees {
        d if d < 22.5 => 0,
        d if d < 67.5 => 1,
        d if d < 112.5 => 2,
        d if d < 157.5 => 3,
        _ => 0,
    }
}

/// 비최대 억제: 그라디언트 방향으로 능선의 정점만 남기고 나머지는 0으로 만든다.
///
/// 이게 없으면 히스테리시스가 **선을 잇는 대신 굵게 만든다.** magnitude는
/// 경계에 수직으로 완만하게 떨어지는 능선이라, 문턱을 낮추면 능선이 옆으로
/// 번져 이웃한 특징끼리 붙어버린다. 실제로 억제 없이 히스테리시스만 넣었을 때
/// 에지 픽셀이 3.4배로 늘고 얼굴 특징이 하나의 덩어리로 뭉쳤다.
fn suppress_non_maxima(magnitudes: &[f64], sectors: &[u8], width: u32, height: u32) -> Vec<f64> {
    let w = width as i32;
    let h = height as i32;
    let mut ridges = vec![0.0; magnitudes.len()];

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = (y * w + x) as usize;
            let magnitude = magnitudes[idx];

            if magnitude <= 0.0 {
                continue;
            }

            let (dx, dy) = SECTOR_OFFSETS
                .get(sectors[idx] as usize)
                .copied()
                .unwrap_or((1, 0));

            let ahead = magnitudes[((y + dy) * w + x + dx) as usize];
            let behind = magnitudes[((y - dy) * w + x - dx) as usize];

            // 양옆보다 작으면 능선의 정점이 아니다.
            // `>=`로 비교해 평평한 능선도 살린다 (세선화가 정리한다).
            if magnitude < ahead || magnitude < behind {
                continue;
            }

            ridges[idx] = magnitude;
        }
    }

    ridges
}

/// 백분위 상한. 100이면 임계값이 최대 magnitude가 되어
/// `mag > threshold`를 만족하는 픽셀이 하나도 없다 (빈 결과).
const MAX_PERCENTILE: f64 = 99.5;

fn find_threshold(magnitudes: &[f64], percentile: f64) -> f64 {
    let mut sorted: Vec<f64> = magnitudes.iter().copied().filter(|&m| m > 0.0).collect();

    if sorted.is_empty() {
        return 0.0;
    }

    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let clamped = percentile.clamp(0.0, MAX_PERCENTILE);
    let idx = ((sorted.len() as f64 * clamped / 100.0) as usize).min(sorted.len() - 1);
    sorted[idx]
}

/// 국소 임계값 격자의 한 변.
///
/// 한 장에 백분위 **하나**를 쓰면 대비가 가장 강한 영역이 임계값을 정해버리고,
/// 약한 영역은 통째로 문턱 아래로 사라진다. 인물 사진 실측에서 전역 임계값이
/// 85.1이었는데 같은 백분위를 타일별로 재면 코·입 타일은 39~77, 이마·턱 같은
/// 매끈한 피부는 12~25였다. **얼굴 안쪽 전체가 문턱 아래였다** — 안경테와
/// 배경 간판만 남고 눈·코·입이 하나도 그려지지 않던 이유다.
///
/// 16이면 800px 이미지에서 타일이 50x38px로, 이목구비 하나가 자기 타일을
/// 갖는 크기다. 더 굵게 잡으면 안경테가 눈과 같은 타일에 들어와 임계값을
/// 다시 끌어올린다.
const THRESHOLD_TILES: u32 = 16;

/// 국소 임계값이 전역 임계값의 이 배율보다 낮아지지 않게 한다.
///
/// 평탄한 벽 타일은 실측 백분위가 4까지 떨어진다. 그대로 쓰면 벽의 얼룩·
/// 압축 잡음이 선이 되어 배경이 폭발한다. 하한을 두면 국소 임계값은
/// 「전역보다 낮출 수는 있어도 노이즈 수준까지는 못 내려간다」가 된다.
const MIN_LOCAL_THRESHOLD_RATIO: f64 = 0.35;

/// 픽셀마다 적용할 임계값. 타일별 백분위를 구해 이중선형 보간한다.
///
/// 국소 임계값은 **전역 임계값을 넘지 않는다.** 그래서 이 변경은 에지를
/// 더할 뿐 빼지 않는다 — 선화(플랫 컬러) 경로가 퇴행할 위험이 없다.
fn compute_local_thresholds(
    magnitudes: &[f64],
    width: u32,
    height: u32,
    percentile: f64,
) -> Vec<f64> {
    let global = find_threshold(magnitudes, percentile);
    let floor = global * MIN_LOCAL_THRESHOLD_RATIO;
    let tiles = THRESHOLD_TILES;
    let tile_w = (width as f64 / tiles as f64).max(1.0);
    let tile_h = (height as f64 / tiles as f64).max(1.0);

    let mut tile_thresholds = vec![global; (tiles * tiles) as usize];

    for row in 0..tiles {
        for col in 0..tiles {
            let x0 = (col as f64 * tile_w) as u32;
            let y0 = (row as f64 * tile_h) as u32;
            let x1 = ((((col + 1) as f64) * tile_w) as u32).min(width);
            let y1 = ((((row + 1) as f64) * tile_h) as u32).min(height);

            let mut values: Vec<f64> = Vec::new();
            for y in y0..y1 {
                for x in x0..x1 {
                    values.push(magnitudes[(y * width + x) as usize]);
                }
            }

            tile_thresholds[(row * tiles + col) as usize] =
                find_threshold(&values, percentile).clamp(floor, global);
        }
    }

    interpolate_thresholds(&tile_thresholds, width, height, tile_w, tile_h)
}

/// 타일 중심값을 픽셀 단위로 이중선형 보간한다.
/// 타일 경계에서 임계값이 계단처럼 튀면 그 자리에서 선이 끊긴다.
fn interpolate_thresholds(
    tile_thresholds: &[f64],
    width: u32,
    height: u32,
    tile_w: f64,
    tile_h: f64,
) -> Vec<f64> {
    let tiles = THRESHOLD_TILES as i64;
    let at = |col: i64, row: i64| -> f64 {
        let c = col.clamp(0, tiles - 1);
        let r = row.clamp(0, tiles - 1);
        tile_thresholds[(r * tiles + c) as usize]
    };

    let mut thresholds = vec![0.0; (width * height) as usize];

    for y in 0..height {
        let gy = (y as f64 + 0.5) / tile_h - 0.5;
        let row = gy.floor();
        let fy = gy - row;

        for x in 0..width {
            let gx = (x as f64 + 0.5) / tile_w - 0.5;
            let col = gx.floor();
            let fx = gx - col;
            let (c, r) = (col as i64, row as i64);

            let top = at(c, r) * (1.0 - fx) + at(c + 1, r) * fx;
            let bottom = at(c, r + 1) * (1.0 - fx) + at(c + 1, r + 1) * fx;
            thresholds[(y * width + x) as usize] = top * (1.0 - fy) + bottom * fy;
        }
    }

    thresholds
}

/// 약한 에지를 살려주는 하한 배율. 임계값의 이 배율을 넘고 **강한 에지에
/// 연결된** 능선 픽셀은 에지로 인정한다 (Canny 히스테리시스).
///
/// 단일 임계값으로 자르면 진짜 윤곽이 점선으로 끊긴다. gradient magnitude는
/// 같은 선을 따라가면서도 오르내리기 때문에, 어디서 자르든 약한 구간이
/// 떨어져 나간다. 특히 플랫한 색으로 칠한 일러스트에서 심했다 —
/// `find_threshold`가 magnitude 0인 픽셀을 제외하고 백분위를 재는데,
/// 넓은 단색 면은 magnitude가 정확히 0이라 모집단이 에지 근처로 쏠린다.
/// 그 모집단의 90번째 백분위는 실제 윤곽을 파고드는 높은 값이 된다.
///
/// "선의 밝기는 오르내리지만 선은 이어져 있다"는 연속성 사전 지식이
/// 어떤 단일 문턱값보다 강하다.
const WEAK_THRESHOLD_RATIO: f64 = 0.5;

const NEIGHBORS: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// 이중 임계값 + 연결성 추적.
/// 임계값을 넘는 픽셀을 씨앗으로 두고, 거기서 이어지는 약한 픽셀까지 넓힌다.
///
/// 임계값은 픽셀마다 다르다 (`compute_local_thresholds`). 약한 문턱도 그 자리의
/// 국소 임계값에서 파생시켜야 한다 — 전역 값을 쓰면 국소로 낮춘 의미가 없다.
fn apply_hysteresis(magnitudes: &[f64], thresholds: &[f64], width: u32, height: u32) -> Vec<bool> {
    let w = width as i32;
    let h = height as i32;

    let inside = |x: i32, y: i32| x > 0 && x < w - 1 && y > 0 && y < h - 1;

    let mut edges = vec![false; magnitudes.len()];
    let mut pending: Vec<usize> = Vec::new();

    for (i, &mag) in magnitudes.iter().enumerate() {
        let x = (i as i32) % w;
        let y = (i as i32) / w;

        if mag > thresholds[i] && inside(x, y) {
            edges[i] = true;
            pending.push(i);
        }
    }

    while let Some(idx) = pending.pop() {
        let x = (idx as i32) % w;
        let y = (idx as i32) / w;

        for &(dx, dy) in NEIGHBORS.iter() {
            let (nx, ny) = (x + dx, y + dy);

            if !inside(nx, ny) {
                continue;
            }

            let nidx = (ny * w + nx) as usize;

            if edges[nidx] || magnitudes[nidx] <= thresholds[nidx] * WEAK_THRESHOLD_RATIO {
                continue;
            }

            edges[nidx] = true;
            pending.push(nidx);
        }
    }

    edges
}
