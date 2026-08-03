use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, crop, edge, ink, thinning};
use crate::domain::rendering::{bezier, color, stroke, svg};
use crate::domain::tracing::{join, selection, simplify, skeleton, smooth};
use crate::domain::weighting::Weighting;
use crate::infrastructure::{debug_output, decode};
use image::{DynamicImage, GenericImageView};

pub struct PipelineConfig {
    pub step: u32,
    pub blur_sigma: f64,
    pub edge_threshold: f64,
    pub simplify_epsilon: f64,
    pub max_line_count: u32,
    pub stroke_width: f64,
    pub max_dimension: u32,
    pub color_mode: u32,
    pub auto_crop: u32,
}

/// 전처리 결과 (세선화된 골격 + 굵기 근거)
struct Prepared {
    edges: Vec<bool>,
    weighting: Weighting,
}

/// 가지를 이어붙일 때 허용하는 끝점 간격(px).
///
/// 이미지 크기에 비례시키면 안 된다. 끊김의 크기는 에지 검출기가 정하는
/// 픽셀 단위 현상이라 800px 사진에서도 몇 px에 머문다. 비례시켰더니
/// 800px에서 간격이 16px까지 벌어져 좁은 얼굴 안의 무관한 선끼리 엉켰다.
/// 분기점에서 끊긴 조각은 1~2px, 임계값 잡음으로 끊긴 자리는 그보다 조금 더 멀다.
const JOIN_GAP: f64 = 5.0;

/// 단일 파이프라인 진입점.
/// step: 1=preprocessing, 2=tracing, 3=rendering(기본)
/// color_mode: 0=흑백, 1=파스텔
pub fn process(buffer: &[u8], config: &PipelineConfig) -> String {
    let Some(img) = decode::decode_and_resize(buffer, config.max_dimension) else {
        return svg::create_svg_error("Failed to decode image");
    };

    let (full_width, full_height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let full = preprocess(&img, config.blur_sigma, config.edge_threshold, None);
    let is_line_art = full.weighting.is_ink();

    let region = subject_region(config.auto_crop == 1, &full.edges, full_width, full_height);
    let cropped = match region.is_full(full_width, full_height) {
        true => None,
        false => Some(img.crop_imm(region.x, region.y, region.width, region.height)),
    };

    let work_img = cropped.as_ref().unwrap_or(&img);
    let (width, height) = work_img.dimensions();

    // 크롭한 영역은 임계값 백분위가 피사체 기준으로 재계산되도록 다시 전처리한다.
    // 크롭이 없으면 1패스 결과를 그대로 쓴다.
    let prepared = match &cropped {
        Some(c) => preprocess(
            c,
            config.blur_sigma,
            config.edge_threshold,
            Some(is_line_art),
        ),
        None => full,
    };

    if config.step == 1 {
        return debug_output::edges_to_png_base64(&prepared.edges, width, height);
    }

    // Phase 2: Tracing (에지 맵 → 폴리라인)
    let polylines = trace(&prepared.edges, width, height, config.simplify_epsilon);
    let chosen = selection::select_distributed(
        &polylines,
        &prepared.weighting,
        config.max_line_count as usize,
        width,
        height,
    );
    let selected: Vec<&[Point]> = chosen.iter().map(|&i| polylines[i].as_slice()).collect();

    if config.step == 2 {
        let stroke_width = stroke::scaled_width(config.stroke_width, width, height);
        return svg::create_svg_polylines(&selected, width, height, stroke_width);
    }

    // Phase 3: Rendering (폴리라인 → SVG)
    render(
        &selected,
        &prepared.weighting,
        work_img,
        config,
        width,
        height,
    )
}

/// 전처리. 선화로 판정되면 잉크 골격을, 아니면 Sobel 에지 골격을 쓴다.
///
/// 판정을 자동으로 하는 이유: 두 경로는 서로의 입력에서 확실히 실패한다.
/// 에지 경로는 굵은 획을 평행한 두 선으로 만들고(눈이 속 빈 고리가 된다),
/// 잉크 경로는 사진의 머리·옷 같은 큰 덩어리를 척추 모양 골격으로 만든다.
/// 다행히 "잉크가 획처럼 얇은가"는 실측으로 한 자릿수 배율만큼 갈린다.
/// `line_art`가 `None`이면 스스로 판정하고, `Some`이면 그 판정을 따른다.
///
/// 자동 크롭 때문에 전처리가 2패스인데, **판정은 1패스에서 한 번만** 해야 한다.
/// 선화인지 아닌지는 입력의 성질이라 잘라낸다고 바뀌지 않는다. 크롭마다 다시
/// 재면 같은 그림이 패스마다 다른 경로로 가버린다 — 마티스 원화가 전체에서는
/// 선화(평탄 57.2%)였다가 종이 여백을 잘라내면 사진으로 판정됐다.
fn preprocess(
    img: &DynamicImage,
    blur_sigma: f64,
    edge_threshold: f64,
    line_art: Option<bool>,
) -> Prepared {
    let (width, height) = img.dimensions();
    let gray = blur::to_grayscale(img);
    let blurred = blur::apply_gaussian_blur(&gray, blur_sigma);
    let (edges, magnitudes) = edge::compute_sobel_edges(&blurred, edge_threshold);

    // 평탄한 단색 면이 넓으면 선화다. 판정을 먼저 해서, 사진에서는
    // 잉크 마스크와 거리 변환을 아예 계산하지 않는다.
    let treat_as_line_art = line_art.unwrap_or_else(|| ink::looks_like_line_art(&magnitudes));

    if treat_as_line_art {
        let ink = ink::extract(&gray);

        if ink::has_plausible_amount(&ink) {
            return Prepared {
                edges: thinning::zhang_suen(&ink.mask, width, height),
                weighting: Weighting::InkRadius(ink.radius),
            };
        }
    }

    Prepared {
        edges: thinning::zhang_suen(&edges, width, height),
        weighting: Weighting::EdgeStrength(magnitudes),
    }
}

/// 피사체가 화면의 일부만 차지하면 그 영역만 잘라 쓴다.
/// 자동 크롭이 꺼져 있으면 전체 영역이다.
fn subject_region(auto_crop: bool, edges: &[bool], width: u32, height: u32) -> crop::CropRegion {
    if !auto_crop {
        return crop::CropRegion::full(width, height);
    }

    let branches = skeleton::trace_branches(edges, width, height);
    let dense = crop::find_dense_region(edges, width, height);

    crop::extend_to_longest_contour(dense, &branches)
}

/// 골격 → 폴리라인: 가지 추적 → 끊긴 가지 잇기 → RDP 단순화 → Chaikin
fn trace(edges: &[bool], width: u32, height: u32, simplify_epsilon: f64) -> Vec<Vec<Point>> {
    let branches = skeleton::trace_branches(edges, width, height);
    let joined = join::join_strokes(&branches, JOIN_GAP);
    let epsilon = simplify::scaled_epsilon(simplify_epsilon, width, height);

    joined
        .iter()
        .map(|p| simplify::rdp_simplify(p, epsilon))
        .filter(|p| p.len() >= 2)
        .map(|p| smooth::chaikin_smooth(&p))
        .collect()
}

/// 선택된 폴리라인을 Bézier 경로로 바꿔 SVG로 만든다.
fn render(
    selected: &[&[Point]],
    weighting: &Weighting,
    img: &DynamicImage,
    config: &PipelineConfig,
    width: u32,
    height: u32,
) -> String {
    let weights = stroke::weights(selected, weighting, width, height, config.stroke_width);

    let paths: Vec<(String, f64)> = selected
        .iter()
        .zip(weights.iter())
        .filter_map(|(polyline, &stroke_width)| {
            let path = bezier::catmull_rom_to_bezier_path(polyline);
            if path.is_empty() {
                return None;
            }
            Some((path, stroke_width))
        })
        .collect();

    if config.color_mode == 1 {
        let cells = color::sample_grid_colors(img);
        return svg::create_svg_pastel(&paths, &cells, width, height);
    }

    svg::create_svg_bw(&paths, width, height)
}
