use crate::domain::point::Point;
use std::collections::VecDeque;

pub fn find_connected_components(
    edges: &[bool],
    width: u32,
    height: u32,
    min_size: usize,
) -> Vec<Vec<(u32, u32)>> {
    let w = width as i32;
    let h = height as i32;
    let mut visited = vec![false; edges.len()];
    let mut components = Vec::new();

    for start_idx in 0..edges.len() {
        if !edges[start_idx] || visited[start_idx] {
            continue;
        }

        let component = bfs_component(edges, &mut visited, start_idx, w, h);

        if component.len() >= min_size {
            components.push(component);
        }
    }

    components
}

fn bfs_component(
    edges: &[bool],
    visited: &mut [bool],
    start: usize,
    w: i32,
    h: i32,
) -> Vec<(u32, u32)> {
    let mut queue = VecDeque::new();
    let mut component = Vec::new();

    queue.push_back(start);
    visited[start] = true;

    let directions: [(i32, i32); 8] = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];

    while let Some(idx) = queue.pop_front() {
        let x = (idx as i32) % w;
        let y = (idx as i32) / w;
        component.push((x as u32, y as u32));

        for &(dx, dy) in &directions {
            let nx = x + dx;
            let ny = y + dy;

            if nx < 0 || nx >= w || ny < 0 || ny >= h {
                continue;
            }

            let nidx = (ny * w + nx) as usize;

            if edges[nidx] && !visited[nidx] {
                visited[nidx] = true;
                queue.push_back(nidx);
            }
        }
    }

    component
}

pub fn trace_with_split(component: &[(u32, u32)], max_jump: f64) -> Vec<Vec<Point>> {
    if component.is_empty() {
        return vec![];
    }

    let mut remaining: Vec<(u32, u32)> = component.to_vec();
    let mut polylines: Vec<Vec<Point>> = Vec::new();
    let mut current: Vec<(u32, u32)> = vec![remaining.remove(0)];

    while !remaining.is_empty() {
        let last = *current.last().unwrap();
        let (nearest_idx, dist) = find_nearest(&remaining, last);

        // 점프는 항상 폴리라인을 끊는다. 길이 1인 조각은 버려서
        // 먼 점과 이어붙은 가짜 직선이 생기지 않게 한다.
        if dist > max_jump {
            if current.len() >= 2 {
                polylines.push(to_points(&current));
            }
            current = Vec::new();
        }

        current.push(remaining.remove(nearest_idx));
    }

    if current.len() >= 2 {
        polylines.push(to_points(&current));
    }

    polylines
}

fn to_points(coords: &[(u32, u32)]) -> Vec<Point> {
    coords
        .iter()
        .map(|&(x, y)| Point::new(x as f64, y as f64))
        .collect()
}

fn find_nearest(points: &[(u32, u32)], from: (u32, u32)) -> (usize, f64) {
    let mut best_idx = 0;
    let mut best_dist = f64::MAX;

    for (i, &(x, y)) in points.iter().enumerate() {
        let dx = x as f64 - from.0 as f64;
        let dy = y as f64 - from.1 as f64;
        let dist = dx * dx + dy * dy;

        if dist < best_dist {
            best_dist = dist;
            best_idx = i;
        }
    }

    (best_idx, best_dist.sqrt())
}
