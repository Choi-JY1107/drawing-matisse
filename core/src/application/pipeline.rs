use crate::domain::point::Point;
use crate::domain::preprocessing::{blur, crop, edge, ink, thinning};
use crate::domain::rendering::{bezier, color, svg};
use crate::domain::tracing::{join, selection, simplify, skeleton, smooth};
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

/// 선 굵기와 선 선택 점수를 정하는 근거. 경로마다 뜻이 다르다.
enum Weighting {
    /// 사진: gradient magnitude. 강한 에지를 굵게.
    EdgeStrength(Vec<f64>),
    /// 선화: 원본 획 두께의 절반(px). 굵은 획을 굵게 — 원본을 그대로 따른다.
    InkRadius(Vec<f64>),
}

impl Weighting {
    fn field(&self) -> &[f64] {
        match self {
            Weighting::EdgeStrength(values) => values,
            Weighting::InkRadius(values) => values,
        }
    }
}

/// 전처리 결과 (세선화된 골격 + 굵기 근거)
struct Prepared {
    edges: Vec<bool>,
    weighting: Weighting,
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

/// 가지로 인정하는 최소 픽셀 수를 이미지 한 변의 비율로 정한다.
/// 고정값(예전 20px)은 크롭된 작은 영역에서 눈·콧구멍 같은
/// 짧은 특징까지 세선화 잡음과 함께 버렸다.
const MIN_BRANCH_RATIO: f64 = 0.01;
const MIN_BRANCH_FLOOR: usize = 4;

fn min_branch_pixels(width: u32, height: u32) -> usize {
    let dimension = width.max(height) as f64;
    ((dimension * MIN_BRANCH_RATIO) as usize).max(MIN_BRANCH_FLOOR)
}

/// `simplify_epsilon`의 기준 해상도. UI가 넘기는 값은 이 크기에서의 값으로 보고
/// 실제 작업 이미지 크기에 비례해 줄인다.
///
/// 고정 epsilon은 크롭된 작은 영역에서 치명적이었다. 3.0은 800px 사진에서
/// 잔떨림만 걷어내지만, 300px 영역의 30px짜리 입·눈썹에서는 곡률을 통째로
/// 펴서 직선 조각으로 만들었다 — 얼굴이 부스러기처럼 보이던 이유다.
const EPSILON_REFERENCE_DIMENSION: f64 = 800.0;
const MIN_EPSILON: f64 = 0.5;

fn scaled_epsilon(base: f64, width: u32, height: u32) -> f64 {
    let dimension = width.max(height) as f64;
    (base * dimension / EPSILON_REFERENCE_DIMENSION).max(MIN_EPSILON)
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
fn keep_longest_contour(
    region: crop::CropRegion,
    edges: &[bool],
    width: u32,
    height: u32,
) -> crop::CropRegion {
    let branches = skeleton::trace_branches(edges, width, height, min_branch_pixels(width, height));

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
    let img = match decode::decode_and_resize(buffer, config.max_dimension) {
        Some(i) => i,
        None => return create_error_svg("Failed to decode image"),
    };

    let (full_width, full_height) = img.dimensions();

    // Phase 1: Preprocessing (이미지 → 에지 맵)
    let full = preprocess(&img, config.blur_sigma, config.edge_threshold, None);
    let is_line_art = matches!(full.weighting, Weighting::InkRadius(_));

    // 피사체가 화면의 일부만 차지하면 그 영역만 잘라 다시 전처리한다.
    // 임계값 백분위가 피사체 기준으로 재계산되어 디테일이 살아난다.
    let region = match config.auto_crop == 1 {
        true => keep_longest_contour(
            crop::find_dense_region(&full.edges, full_width, full_height),
            &full.edges,
            full_width,
            full_height,
        ),
        false => crop::CropRegion::full(full_width, full_height),
    };

    let cropped = match region.is_full(full_width, full_height) {
        true => None,
        false => Some(img.crop_imm(region.x, region.y, region.width, region.height)),
    };

    let work_img = cropped.as_ref().unwrap_or(&img);
    let (width, height) = work_img.dimensions();
    let prepared = match &cropped {
        Some(c) => preprocess(
            c,
            config.blur_sigma,
            config.edge_threshold,
            Some(is_line_art),
        ),
        None => full,
    };
    let (thinned, weighting) = (prepared.edges, prepared.weighting);

    if config.step == 1 {
        return debug_output::edges_to_png_base64(&thinned, width, height);
    }

    // Phase 2: Tracing (에지 맵 → 폴리라인)
    let branches =
        skeleton::trace_branches(&thinned, width, height, min_branch_pixels(width, height));
    let polylines = join::join_strokes(&branches, JOIN_GAP);
    let epsilon = scaled_epsilon(config.simplify_epsilon, width, height);
    let simplified: Vec<Vec<Point>> = polylines
        .iter()
        .map(|p| simplify::rdp_simplify(p, epsilon))
        .filter(|p| p.len() >= 2)
        .map(|p| smooth::chaikin_smooth(&p))
        .collect();
    let selected_indices = selection::select_distributed(
        &simplified,
        weighting.field(),
        config.max_line_count as usize,
        width,
        height,
    );

    if config.step == 2 {
        let selected_lines: Vec<Vec<Point>> = selected_indices
            .iter()
            .map(|&i| simplified[i].clone())
            .collect();
        return debug_output::polylines_to_svg_lines(
            &selected_lines,
            width,
            height,
            scaled_stroke_width(config.stroke_width, width, height),
        );
    }

    // Phase 3: Rendering (폴리라인 → SVG)
    let stroke_weights = compute_stroke_weights(
        &simplified,
        &selected_indices,
        &weighting,
        width,
        height,
        config.stroke_width,
    );

    let paths: Vec<(String, f64)> = selected_indices
        .iter()
        .zip(stroke_weights.iter())
        .filter_map(|(&i, &sw)| {
            let path = bezier::catmull_rom_to_bezier_path(&simplified[i]);
            if path.is_empty() {
                return None;
            }
            Some((path, sw))
        })
        .collect();

    if config.color_mode == 1 {
        let cells = color::sample_grid_colors(work_img);
        return svg::create_svg_pastel(&paths, &cells, width, height);
    }

    svg::create_svg_bw(&paths, width, height)
}

/// 가장 약한 에지가 받는 stroke 두께 비율.
///
/// 예전 값 0.4는 **이목구비를 안 보이게 만들었다.** 정규화가 min..max 구간이라
/// 가장 약한 선은 magnitude가 실제로 얼마나 비슷하든 항상 최소값에 고정된다.
/// 그리고 가장 약한 선은 늘 눈·코·입이다 — 실측하면 눈이 0.80px, 머리 윤곽이
/// 2.00px로 잉크량이 2.5배 차이났다. 일러스트에서도 눈은 0.80px, 몸통 윤곽은
/// 1.80px였다.
///
/// "강한 에지는 굵게"는 사진의 논리다. 선화에서 눈·코·입은 대비가 약해도
/// 그림의 초점이라 윤곽선과 비슷한 무게로 그려야 한다 (마티스 원화도 그렇다).
/// 강약 표현(개선 B·I)은 유지하되 폭을 좁혀 사라지지 않게 한다.
const MIN_STROKE_SCALE: f64 = 0.75;

/// `stroke_width`의 기준 해상도.
///
/// stroke-width는 **viewBox 단위**라 그림에 대한 상대적 굵기가 작업 이미지
/// 크기에 따라 달라진다. 자동 크롭이 걸린 인물은 viewBox가 243, 크롭이 없는
/// 일러스트는 800이었는데, 같은 "2.0"이 각각 그림 폭의 0.82%와 0.25%였다.
/// 실측 잉크 커버리지도 5.56% 대 2.22%로 2.5배 차이났다 — 일러스트가
/// 철사처럼 얇게 보인 이유다.
///
/// 다른 기준값(`min_branch_pixels`·`scaled_epsilon`·`min_length`)과 같은 규칙을
/// 적용해, 슬라이더 값이 "그림 대비 상대 굵기"를 뜻하게 만든다.
const STROKE_REFERENCE_DIMENSION: f64 = 300.0;

fn scaled_stroke_width(base: f64, width: u32, height: u32) -> f64 {
    let dimension = width.max(height) as f64;
    base * dimension / STROKE_REFERENCE_DIMENSION
}

/// Stroke 슬라이더의 기준값. 선화 경로에서 이 값이면 원본 획 두께를 그대로 쓴다.
const STROKE_SLIDER_NEUTRAL: f64 = 2.0;

/// 선화 경로에서 허용하는 최소 굵기(px). 아주 얇은 획도 보이게 한다.
const MIN_INK_STROKE: f64 = 1.0;

fn compute_stroke_weights(
    polylines: &[Vec<Point>],
    indices: &[usize],
    weighting: &Weighting,
    width: u32,
    height: u32,
    slider: f64,
) -> Vec<f64> {
    let averages: Vec<f64> = indices
        .iter()
        .map(|&i| edge::average_magnitude(&polylines[i], weighting.field(), width))
        .collect();

    // 선화 경로에서는 값이 이미 '획 두께의 절반(px)'이다. 정규화하면 그 정보가
    // 날아가므로 그대로 굵기로 쓴다 — 원본의 굵은 획은 굵게, 얇은 획은 얇게.
    if let Weighting::InkRadius(_) = weighting {
        let boost = slider / STROKE_SLIDER_NEUTRAL;
        return averages
            .iter()
            .map(|&radius| (2.0 * radius * boost).max(MIN_INK_STROKE))
            .collect();
    }

    let base_stroke = scaled_stroke_width(slider, width, height);

    // 임계값을 넘은 에지들만 남아 magnitude가 서로 비슷하므로
    // 0..max가 아니라 min..max 구간으로 정규화해야 강약이 드러난다.
    let min_mag = averages.iter().cloned().fold(f64::MAX, f64::min);
    let max_mag = averages.iter().cloned().fold(0.0_f64, f64::max);
    let range = max_mag - min_mag;

    if range < 1e-10 {
        return vec![base_stroke; indices.len()];
    }

    averages
        .iter()
        .map(|&m| {
            let normalized = (m - min_mag) / range;
            base_stroke * (MIN_STROKE_SCALE + (1.0 - MIN_STROKE_SCALE) * normalized)
        })
        .collect()
}

fn create_error_svg(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
        <text x=\"200\" y=\"100\" text-anchor=\"middle\" fill=\"red\">{}</text>\
        </svg>",
        message
    )
}
