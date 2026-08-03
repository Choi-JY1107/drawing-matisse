/// Zhang-Suen 세선화: 에지 밴드를 1픽셀 폭 골격으로 축소.
///
/// Sobel 결과는 경계마다 여러 픽셀 두께의 밴드를 만들고,
/// 그 밴드를 최근접 이웃으로 추적하면 밴드 양쪽을 지그재그로 왕복하며
/// 선이 털처럼 흔들린다. 세선화로 밴드를 골격만 남겨 추적을 안정화한다.
const MAX_ITERATIONS: usize = 32;

pub fn zhang_suen(edges: &[bool], width: u32, height: u32) -> Vec<bool> {
    let w = width as usize;
    let h = height as usize;

    if w < 3 || h < 3 {
        return edges.to_vec();
    }

    let mut current = edges.to_vec();

    for _ in 0..MAX_ITERATIONS {
        let removed_first = thin_pass(&mut current, w, h, Subiteration::First);
        let removed_second = thin_pass(&mut current, w, h, Subiteration::Second);

        if removed_first + removed_second == 0 {
            break;
        }
    }

    current
}

#[derive(Clone, Copy)]
enum Subiteration {
    First,
    Second,
}

/// 한 서브패스: 삭제 후보를 모두 표시한 뒤 일괄 제거 (동시 삭제 보장)
fn thin_pass(pixels: &mut [bool], w: usize, h: usize, sub: Subiteration) -> usize {
    let mut doomed: Vec<usize> = Vec::new();

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = y * w + x;

            if !pixels[idx] {
                continue;
            }

            let n = neighbors(pixels, w, x, y);

            if is_removable(&n, sub) {
                doomed.push(idx);
            }
        }
    }

    for &idx in &doomed {
        pixels[idx] = false;
    }

    doomed.len()
}

/// p2..p9 — 북쪽부터 시계방향 8이웃
fn neighbors(pixels: &[bool], w: usize, x: usize, y: usize) -> [bool; 8] {
    [
        pixels[(y - 1) * w + x],     // p2 N
        pixels[(y - 1) * w + x + 1], // p3 NE
        pixels[y * w + x + 1],       // p4 E
        pixels[(y + 1) * w + x + 1], // p5 SE
        pixels[(y + 1) * w + x],     // p6 S
        pixels[(y + 1) * w + x - 1], // p7 SW
        pixels[y * w + x - 1],       // p8 W
        pixels[(y - 1) * w + x - 1], // p9 NW
    ]
}

fn is_removable(n: &[bool; 8], sub: Subiteration) -> bool {
    let filled = n.iter().filter(|&&p| p).count();

    // 조건 1: 이웃이 2~6개 (끝점·내부점 보호)
    if !(2..=6).contains(&filled) {
        return false;
    }

    // 조건 2: 0→1 전이가 정확히 1회 (연결성 보존)
    if transitions(n) != 1 {
        return false;
    }

    // 조건 3·4: 서브패스마다 다른 방향 쌍을 검사해 한쪽 경계만 깎는다
    let (a, b, c, d) = match sub {
        Subiteration::First => (n[0], n[2], n[4], n[6]), // p2 p4 p6 / p4 p6 p8
        Subiteration::Second => (n[2], n[0], n[6], n[4]), // p2 p4 p8 / p2 p6 p8
    };

    // 조건 3: a·b·c = 0
    if a && b && c {
        return false;
    }

    // 조건 4: b·c·d = 0
    if b && c && d {
        return false;
    }

    true
}

fn transitions(n: &[bool; 8]) -> usize {
    (0..8).filter(|&i| !n[i] && n[(i + 1) % 8]).count()
}
