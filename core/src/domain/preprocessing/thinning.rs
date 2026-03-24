/// Apply thinning strategy to edge map
/// strategy: 0 = None, 1 = Zhang-Suen, 2 = NMS, 3 = Erosion
pub fn apply_thinning(
    edges: &[bool],
    magnitudes: &[f64],
    directions: &[f64],
    width: u32,
    height: u32,
    strategy: u32,
) -> Vec<bool> {
    match strategy {
        1 => zhang_suen_thin(edges, width, height),
        2 => non_max_suppression(edges, magnitudes, directions, width, height),
        3 => erode(edges, width, height),
        _ => edges.to_vec(), // 0 = None
    }
}

// ========== Option A: Zhang-Suen Thinning ==========

fn zhang_suen_thin(edges: &[bool], width: u32, height: u32) -> Vec<bool> {
    let w = width as i32;
    let h = height as i32;
    let mut result = edges.to_vec();

    loop {
        let removed1 = zhang_suen_pass(&mut result, w, h, true);
        let removed2 = zhang_suen_pass(&mut result, w, h, false);

        if removed1 + removed2 == 0 {
            break;
        }
    }

    result
}

fn zhang_suen_pass(edges: &mut [bool], w: i32, h: i32, first_pass: bool) -> usize {
    let mut to_remove = Vec::new();

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = (y * w + x) as usize;

            if !edges[idx] {
                continue;
            }

            // Get 8 neighbors (P2..P9 in clockwise order starting from top)
            let p2 = edges[((y - 1) * w + x) as usize] as u8;
            let p3 = edges[((y - 1) * w + x + 1) as usize] as u8;
            let p4 = edges[(y * w + x + 1) as usize] as u8;
            let p5 = edges[((y + 1) * w + x + 1) as usize] as u8;
            let p6 = edges[((y + 1) * w + x) as usize] as u8;
            let p7 = edges[((y + 1) * w + x - 1) as usize] as u8;
            let p8 = edges[(y * w + x - 1) as usize] as u8;
            let p9 = edges[((y - 1) * w + x - 1) as usize] as u8;

            let neighbors = [p2, p3, p4, p5, p6, p7, p8, p9];

            // B(P1) = number of non-zero neighbors
            let b: u8 = neighbors.iter().sum();

            // A(P1) = number of 0-1 transitions in clockwise order
            let a = count_transitions(&neighbors);

            // Conditions for both passes
            if !(2..=6).contains(&b) || a != 1 {
                continue;
            }

            if first_pass {
                // First pass: P2 * P4 * P6 = 0 AND P4 * P6 * P8 = 0
                if p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0 {
                    to_remove.push(idx);
                }
            } else {
                // Second pass: P2 * P4 * P8 = 0 AND P2 * P6 * P8 = 0
                if p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0 {
                    to_remove.push(idx);
                }
            }
        }
    }

    let removed = to_remove.len();
    for idx in to_remove {
        edges[idx] = false;
    }

    removed
}

fn count_transitions(neighbors: &[u8; 8]) -> u8 {
    let mut count = 0;
    for i in 0..8 {
        if neighbors[i] == 0 && neighbors[(i + 1) % 8] == 1 {
            count += 1;
        }
    }
    count
}

// ========== Option B: Non-Maximum Suppression ==========

fn non_max_suppression(
    edges: &[bool],
    magnitudes: &[f64],
    directions: &[f64],
    width: u32,
    height: u32,
) -> Vec<bool> {
    let w = width as i32;
    let h = height as i32;
    let mut result = vec![false; edges.len()];

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = (y * w + x) as usize;

            if !edges[idx] {
                continue;
            }

            let mag = magnitudes[idx];
            let dir = directions[idx];

            // Quantize direction to 0, 45, 90, 135 degrees
            let (dx1, dy1, dx2, dy2) = quantize_direction(dir);

            let n1_idx = ((y + dy1) * w + (x + dx1)) as usize;
            let n2_idx = ((y + dy2) * w + (x + dx2)) as usize;

            let n1_mag = magnitudes[n1_idx];
            let n2_mag = magnitudes[n2_idx];

            // Keep only if local maximum along gradient direction
            if mag >= n1_mag && mag >= n2_mag {
                result[idx] = true;
            }
        }
    }

    result
}

fn quantize_direction(angle: f64) -> (i32, i32, i32, i32) {
    // angle in radians, convert to 0-180 range
    let deg = (angle.to_degrees() + 180.0) % 180.0;

    if !(22.5..157.5).contains(&deg) {
        // Horizontal edge, check vertical neighbors
        (0, -1, 0, 1)
    } else if deg < 67.5 {
        // 45 degree edge
        (1, -1, -1, 1)
    } else if deg < 112.5 {
        // Vertical edge, check horizontal neighbors
        (-1, 0, 1, 0)
    } else {
        // 135 degree edge
        (-1, -1, 1, 1)
    }
}

// ========== Option C: Morphological Erosion ==========

fn erode(edges: &[bool], width: u32, height: u32) -> Vec<bool> {
    let w = width as i32;
    let h = height as i32;
    let mut result = vec![false; edges.len()];

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = (y * w + x) as usize;

            if !edges[idx] {
                continue;
            }

            // Count edge neighbors
            let mut edge_neighbors = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nidx = ((y + dy) * w + (x + dx)) as usize;
                    if edges[nidx] {
                        edge_neighbors += 1;
                    }
                }
            }

            // Keep only if surrounded by enough edges (less aggressive than full erosion)
            if edge_neighbors >= 3 {
                result[idx] = true;
            }
        }
    }

    result
}
