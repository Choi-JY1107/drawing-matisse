//! 에지 밀도가 높은 영역(= 피사체)을 찾아 크롭 영역을 계산한다.
//!
//! 인물이 화면의 일부만 차지하면 얼굴 특징이 몇 픽셀로 줄어들고,
//! 이중 윤곽 두 줄의 간격이 좁아져 추적기가 그 사이를 왕복하며 매듭이 된다.
//! 피사체 영역만 잘라 다시 전처리하면 같은 알고리즘으로도 얼굴이 살아난다.
//! 임계값 백분위도 피사체 기준으로 재계산되어 디테일이 늘어난다.

use crate::domain::point::Point;

const GRID: u32 = 16;

/// 전체 에지 픽셀 중 이 비율을 담는 **최소 면적** 영역을 피사체로 본다.
/// 밀도 문턱을 직접 정하는 방식은 사진마다 튜닝이 필요했다.
/// "잉크의 대부분이 어디 모여 있나"를 묻는 편이 스스로 정규화된다.
const KEEP_RATIO: f64 = 0.55;

/// 피사체 영역 주변에 남길 여백 (셀 단위)
const MARGIN_CELLS: i64 = 1;

/// 크롭 결과가 원본의 이 비율 이상이면 크롭하지 않는다.
/// 이미 피사체가 화면을 채운 사진에서 불필요한 재계산을 피한다.
const SKIP_CROP_AREA_RATIO: f64 = 0.85;

/// 크롭 결과가 원본 한 변의 이 비율보다 짧으면 중심 기준으로 넓힌다.
/// 지나치게 좁은 띠 모양 크롭을 막는다.
const MIN_SIDE_RATIO: f64 = 0.3;

/// 버리는 영역의 에지 밀도가 남기는 영역의 이 배율을 넘으면 크롭하지 않는다.
///
/// 버리는 쪽에도 내용이 있다는 뜻이므로, 이미 피사체가 화면을 채운 사진이다.
/// 이 가드가 없으면 인물 사진에서 가장 촘촘한 얼굴 부위로만 확대해
/// 머리가 잘려나간다.
const MAX_OUTSIDE_DENSITY_RATIO: f64 = 0.35;

pub struct CropRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl CropRegion {
    pub fn full(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    pub fn is_full(&self, width: u32, height: u32) -> bool {
        self.x == 0 && self.y == 0 && self.width == width && self.height == height
    }

    fn area(&self) -> f64 {
        self.width as f64 * self.height as f64
    }

    fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }

    /// 주어진 바운딩 박스를 모두 담도록 넓힌다.
    fn union(&self, bounds: (u32, u32, u32, u32)) -> Self {
        let (bx0, by0, bx1, by1) = bounds;
        let x0 = self.x.min(bx0);
        let y0 = self.y.min(by0);
        let x1 = (self.x + self.width).max(bx1);
        let y1 = (self.y + self.height).max(by1);

        Self {
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
        }
    }
}

pub fn find_dense_region(edges: &[bool], width: u32, height: u32) -> CropRegion {
    let full = CropRegion::full(width, height);

    if width < GRID || height < GRID {
        return full;
    }

    let counts = count_per_cell(edges, width, height);
    let total: u32 = counts.iter().sum();

    if total == 0 {
        return full;
    }

    let Some(cells) = smallest_covering_box(&counts, total) else {
        return full;
    };

    let Some(region) = to_pixel_region(cells, width, height) else {
        return full;
    };

    if region.area() / full.area() >= SKIP_CROP_AREA_RATIO {
        return full;
    }

    if !outside_is_empty(edges, &region, &full, total) {
        return full;
    }

    region
}

/// 가장 긴 윤곽선은 통째로 크롭 안에 들어가야 한다.
///
/// `find_dense_region`은 에지 **밀도**로 영역을 고른다. 비최대 억제와
/// 히스테리시스로 에지 맵이 촘촘해지자, 얼굴 중에서도 디테일이 가장 많은
/// 부위(안경·눈)가 주변보다 압도적으로 밀해져 그 띠만 남기고 머리를
/// 잘라내기 시작했다 (`MAX_OUTSIDE_DENSITY_RATIO` 가드를 통과해버린다).
///
/// 선화에서 가장 긴 윤곽선이 반토막 난 결과는 어떤 경우에도 옳지 않다.
/// 그 선의 바운딩 박스를 크롭에 합쳐 하한으로 쓴다. 긴 배경선이 1위인
/// 사진에서는 크롭이 전체로 넓어지는데, 잘못된 크롭보다 안전한 실패다.
pub fn extend_to_longest_contour(region: CropRegion, branches: &[Vec<Point>]) -> CropRegion {
    let longest = branches
        .iter()
        .max_by_key(|branch| branch.len())
        .filter(|branch| branch.len() >= 2);

    let Some(branch) = longest else {
        return region;
    };

    let bounds = branch.iter().fold(
        (u32::MAX, u32::MAX, 0_u32, 0_u32),
        |(x0, y0, x1, y1), point| {
            let (x, y) = (point.x as u32, point.y as u32);
            (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1))
        },
    );

    region.union(bounds)
}

/// 셀 단위 박스를 여백·최소 변 길이를 적용한 픽셀 영역으로 바꾼다.
/// 폭이나 높이가 0으로 뭉개지면 None.
fn to_pixel_region(
    (col0, row0, col1, row1): (u32, u32, u32, u32),
    width: u32,
    height: u32,
) -> Option<CropRegion> {
    let cell_w = (width as f64) / (GRID as f64);
    let cell_h = (height as f64) / (GRID as f64);

    let x0 = (with_margin(col0, -MARGIN_CELLS) as f64 * cell_w) as u32;
    let y0 = (with_margin(row0, -MARGIN_CELLS) as f64 * cell_h) as u32;
    let x1 = ((with_margin(col1, MARGIN_CELLS) + 1) as f64 * cell_w) as u32;
    let y1 = ((with_margin(row1, MARGIN_CELLS) + 1) as f64 * cell_h) as u32;

    let (x0, x1) = expand_to_min(x0, x1.min(width), width);
    let (y0, y1) = expand_to_min(y0, y1.min(height), height);

    let w = x1.saturating_sub(x0);
    let h = y1.saturating_sub(y0);

    match w == 0 || h == 0 {
        true => None,
        false => Some(CropRegion {
            x: x0,
            y: y0,
            width: w,
            height: h,
        }),
    }
}

/// 버리는 영역이 남기는 영역보다 충분히 비어 있는지
fn outside_is_empty(edges: &[bool], region: &CropRegion, full: &CropRegion, total: u32) -> bool {
    let outside_area = full.area() - region.area();
    if outside_area <= 0.0 {
        return false;
    }

    let inside = count_inside(edges, full.width, region);
    let outside = total.saturating_sub(inside);

    let inside_density = inside as f64 / region.area();
    let outside_density = outside as f64 / outside_area;

    if inside_density <= 0.0 {
        return false;
    }

    outside_density / inside_density <= MAX_OUTSIDE_DENSITY_RATIO
}

fn count_inside(edges: &[bool], width: u32, region: &CropRegion) -> u32 {
    let mut count = 0;

    for (i, &is_edge) in edges.iter().enumerate() {
        if !is_edge {
            continue;
        }

        let x = (i as u32) % width;
        let y = (i as u32) / width;

        if region.contains(x, y) {
            count += 1;
        }
    }

    count
}

fn with_margin(cell: u32, delta: i64) -> u32 {
    (cell as i64 + delta).clamp(0, GRID as i64 - 1) as u32
}

fn count_per_cell(edges: &[bool], width: u32, height: u32) -> Vec<u32> {
    let mut counts = vec![0_u32; (GRID * GRID) as usize];

    for (i, &is_edge) in edges.iter().enumerate() {
        if !is_edge {
            continue;
        }

        let x = (i as u32) % width;
        let y = (i as u32) / width;
        let col = (x * GRID / width).min(GRID - 1);
        let row = (y * GRID / height).min(GRID - 1);
        counts[(row * GRID + col) as usize] += 1;
    }

    counts
}

/// 에지의 `KEEP_RATIO` 이상을 담는 셀 박스 중 면적이 가장 작은 것.
/// 16x16 격자이므로 누적합 + 전수 탐색(약 1.7만 조합)으로 충분히 빠르다.
fn smallest_covering_box(counts: &[u32], total: u32) -> Option<(u32, u32, u32, u32)> {
    let g = GRID as usize;
    let needed = ((total as f64) * KEEP_RATIO).ceil() as u32;
    let sums = prefix_sums(counts, g);

    let box_sum = |r0: usize, c0: usize, r1: usize, c1: usize| -> u32 {
        sums[(r1 + 1) * (g + 1) + c1 + 1] + sums[r0 * (g + 1) + c0]
            - sums[r0 * (g + 1) + c1 + 1]
            - sums[(r1 + 1) * (g + 1) + c0]
    };

    let mut best: Option<(u32, u32, u32, u32)> = None;
    let mut best_area = usize::MAX;

    for r0 in 0..g {
        for r1 in r0..g {
            for c0 in 0..g {
                for c1 in c0..g {
                    let area = (r1 - r0 + 1) * (c1 - c0 + 1);
                    if area >= best_area {
                        continue;
                    }
                    if box_sum(r0, c0, r1, c1) < needed {
                        continue;
                    }
                    best_area = area;
                    best = Some((c0 as u32, r0 as u32, c1 as u32, r1 as u32));
                }
            }
        }
    }

    best
}

/// sums[r][c] = (0,0)~(r-1,c-1) 누적합
fn prefix_sums(counts: &[u32], g: usize) -> Vec<u32> {
    let mut sums = vec![0_u32; (g + 1) * (g + 1)];

    for r in 0..g {
        for c in 0..g {
            let above = sums[r * (g + 1) + c + 1];
            let left = sums[(r + 1) * (g + 1) + c];
            let diag = sums[r * (g + 1) + c];
            sums[(r + 1) * (g + 1) + c + 1] = counts[r * g + c] + above + left - diag;
        }
    }

    sums
}

fn expand_to_min(start: u32, end: u32, limit: u32) -> (u32, u32) {
    let min_len = ((limit as f64) * MIN_SIDE_RATIO) as u32;
    let len = end.saturating_sub(start);

    if len >= min_len {
        return (start, end);
    }

    let grow = (min_len - len) / 2 + 1;
    (start.saturating_sub(grow), (end + grow).min(limit))
}
