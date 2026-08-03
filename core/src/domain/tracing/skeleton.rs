//! 세선화된 골격을 **가지(branch) 단위** 폴리라인으로 분해한다.
//!
//! 예전 방식(연결 영역 BFS + 최근접 이웃 추적)은 골격의 분기 구조를 무시했다.
//! 머리카락·안경테·얼굴 윤곽이 한 점에서 만나면 세 가지가 하나의 연결 영역이 되고,
//! 최근접 이웃으로 걸으면 가지 사이를 왕복하며 한 줄로 이어붙는다.
//! 그 지그재그를 RDP·Chaikin으로 다듬으면 눈·안경은 뭉개진 얼룩이 되고,
//! 남는 건 가장 긴 얼굴 윤곽뿐이었다.
//!
//! 골격을 픽셀 그래프로 보고 끝점·분기점 사이 구간을 각각 뽑으면
//! 눈 하나, 안경테 하나, 입 하나가 저마다의 선이 된다.

use crate::domain::point::Point;

/// 8이웃 방향. 4이웃을 앞에 두어 계단 패턴에서 직선 이웃이 먼저 연결된다.
const DIRS: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];

/// DIRS[k]의 반대 방향 인덱스
const OPPOSITE: [usize; 8] = [2, 3, 0, 1, 6, 7, 4, 5];

const NOT_SKELETON: usize = usize::MAX;

/// 골격 픽셀만 모아 만든 인접 그래프.
struct Skeleton {
    coords: Vec<(i32, i32)>,
    /// coords[i]에서 뻗은 링크의 DIRS 비트마스크
    links: Vec<u8>,
    /// (i * 8 + k) → 그 방향 이웃의 coords 인덱스
    targets: Vec<usize>,
}

/// 가지로 인정하는 최소 픽셀 수를 이미지 한 변의 비율로 정한다.
/// 고정값(예전 20px)은 크롭된 작은 영역에서 눈·콧구멍 같은
/// 짧은 특징까지 세선화 잡음과 함께 버렸다.
const MIN_BRANCH_RATIO: f64 = 0.01;
const MIN_BRANCH_FLOOR: usize = 4;

fn min_branch_pixels(width: u32, height: u32) -> usize {
    let dimension = width.max(height) as f64;
    ((dimension * MIN_BRANCH_RATIO) as usize).max(MIN_BRANCH_FLOOR)
}

/// 골격을 가지 단위 폴리라인으로 분해한다.
/// 세선화 잡음(spur)으로 볼 만큼 짧은 가지는 버린다 — 기준은 해상도에 비례한다.
pub fn trace_branches(edges: &[bool], width: u32, height: u32) -> Vec<Vec<Point>> {
    let min_pixels = min_branch_pixels(width, height);
    let skeleton = Skeleton::build(edges, width, height);
    let mut visited = vec![0_u8; skeleton.coords.len()];
    let mut paths: Vec<Vec<usize>> = Vec::new();

    // 1차: 끝점(degree 1)·분기점(degree 3+)에서 출발하는 가지.
    // 여기서 골격의 거의 모든 링크가 소비된다.
    for id in 0..skeleton.coords.len() {
        let degree = skeleton.degree(id);
        if degree == 0 || degree == 2 {
            continue;
        }
        skeleton.walk_all_from(id, &mut visited, &mut paths);
    }

    // 2차: 노드가 하나도 없는 닫힌 고리 — 전부 degree 2라 1차에서 걸러졌다.
    // 눈·콧구멍·안경테처럼 얼굴을 얼굴로 보이게 하는 특징들이 여기 속한다.
    for id in 0..skeleton.coords.len() {
        skeleton.walk_all_from(id, &mut visited, &mut paths);
    }

    paths
        .into_iter()
        .filter(|path| path.len() >= min_pixels.max(2))
        .map(|path| skeleton.to_points(&path))
        .collect()
}

impl Skeleton {
    fn build(edges: &[bool], width: u32, height: u32) -> Self {
        let w = width as i32;
        let h = height as i32;
        let mut id_of = vec![NOT_SKELETON; edges.len()];
        let mut coords: Vec<(i32, i32)> = Vec::new();

        for (i, &is_edge) in edges.iter().enumerate() {
            if !is_edge {
                continue;
            }
            id_of[i] = coords.len();
            coords.push(((i as i32) % w, (i as i32) / w));
        }

        let id_at = |x: i32, y: i32| -> usize {
            let inside = x >= 0 && y >= 0 && x < w && y < h;
            match inside {
                true => id_of[(y * w + x) as usize],
                false => NOT_SKELETON,
            }
        };

        let count = coords.len();
        let mut links = vec![0_u8; count];
        let mut targets = vec![NOT_SKELETON; count * 8];

        for (id, &(x, y)) in coords.iter().enumerate() {
            for (k, &(dx, dy)) in DIRS.iter().enumerate() {
                let target = id_at(x + dx, y + dy);
                if target == NOT_SKELETON {
                    continue;
                }

                // 대각 링크는 두 모서리 중 하나라도 골격이면 중복이다.
                // 남겨두면 삼각형이 생겨 degree가 3으로 부풀고,
                // 곧게 이어진 계단 선이 가짜 분기점으로 잘린다.
                if is_redundant_diagonal(dx, dy, x, y, &id_at) {
                    continue;
                }

                links[id] |= 1 << k;
                targets[id * 8 + k] = target;
            }
        }

        Self {
            coords,
            links,
            targets,
        }
    }

    /// id에서 아직 지나지 않은 모든 링크를 각각 하나의 가지로 걷는다.
    fn walk_all_from(&self, id: usize, visited: &mut [u8], paths: &mut Vec<Vec<usize>>) {
        for k in 0..8 {
            if !self.has_link(id, k) || is_visited(visited, id, k) {
                continue;
            }
            paths.push(self.walk(visited, id, k));
        }
    }

    /// start에서 k 방향으로 출발해 다음 노드(끝점·분기점)까지, 또는
    /// 닫힌 고리를 한 바퀴 돌아 제자리로 올 때까지 걷는다.
    fn walk(&self, visited: &mut [u8], start: usize, k: usize) -> Vec<usize> {
        let mut path = vec![start];
        let mut current = start;
        let mut direction = k;

        loop {
            self.mark_visited(visited, current, direction);
            let next = self.target(current, direction);
            path.push(next);

            // 노드에 닿으면 가지 하나가 끝난다
            if self.degree(next) != 2 {
                return path;
            }

            let back = OPPOSITE[direction];
            let Some(onward) = self.other_link(next, back) else {
                return path;
            };

            // 이미 지난 링크 = 닫힌 고리를 한 바퀴 돌아 시작점에 복귀
            if is_visited(visited, next, onward) {
                return path;
            }

            current = next;
            direction = onward;
        }
    }

    fn degree(&self, id: usize) -> u32 {
        self.links[id].count_ones()
    }

    fn has_link(&self, id: usize, k: usize) -> bool {
        self.links[id] & (1 << k) != 0
    }

    fn target(&self, id: usize, k: usize) -> usize {
        self.targets[id * 8 + k]
    }

    /// `back`을 제외한 나머지 링크 방향 (degree 2 픽셀 전용이라 유일하다)
    fn other_link(&self, id: usize, back: usize) -> Option<usize> {
        (0..8).find(|&k| k != back && self.has_link(id, k))
    }

    fn mark_visited(&self, visited: &mut [u8], id: usize, k: usize) {
        visited[id] |= 1 << k;
        let target = self.target(id, k);
        if target != NOT_SKELETON {
            visited[target] |= 1 << OPPOSITE[k];
        }
    }

    fn to_points(&self, path: &[usize]) -> Vec<Point> {
        path.iter()
            .map(|&id| {
                let (x, y) = self.coords[id];
                Point::new(x as f64, y as f64)
            })
            .collect()
    }
}

fn is_redundant_diagonal(
    dx: i32,
    dy: i32,
    x: i32,
    y: i32,
    id_at: &impl Fn(i32, i32) -> usize,
) -> bool {
    if dx == 0 || dy == 0 {
        return false;
    }

    id_at(x + dx, y) != NOT_SKELETON || id_at(x, y + dy) != NOT_SKELETON
}

fn is_visited(visited: &[u8], id: usize, k: usize) -> bool {
    visited[id] & (1 << k) != 0
}
