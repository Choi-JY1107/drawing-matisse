//! 골든 회귀 테스트 — `process()` 출력이 예전과 같은지 확인한다.
//!
//! 이 프로젝트의 회귀는 「빌드는 되는데 그림이 미묘하게 달라짐」으로 나타난다.
//! 타입 검사도 clippy도 그걸 못 잡는다. 그래서 출력 문자열의 길이와 해시를
//! 박아두고 비교한다.
//!
//! 입력은 **코드에서 생성**한다 (픽스처 파일 없음). 두 전처리 경로를 모두
//! 타도록 만들어져 있고, `paths_are_covered`가 그 사실을 직접 검사한다.
//!
//! # 값이 안 맞으면
//!
//! 1. **동작을 바꾼 적이 없다면 회귀다.** 무엇이 달라졌는지 먼저 찾는다.
//! 2. 의도한 변경이라면 테스트가 찍어주는 블록을 `EXPECTED`에 붙여넣는다.
//!    그때 **변경 이유를 커밋 메시지에 남긴다** — 이 표의 diff가 「그림이
//!    달라졌다」는 유일한 기록이다.
//!
//! 디버그 빌드로는 느리다. `cargo test --release`로 돌린다.

use core::application::pipeline::{process, PipelineConfig};
use core::domain::preprocessing::{blur, edge, ink};
use image::{ImageFormat, Rgb, RgbImage};
use std::io::Cursor;

/// (이름, 출력 길이, FNV-1a 해시)
const EXPECTED: &[(&str, usize, u64)] = &[
    ("ink/step1", 1020, 0xf4722caf9b183640),
    ("ink/step2", 6645, 0x8a7f78e30dcac5c8),
    ("ink/step3-bw", 18507, 0x70b985e734d03e9c),
    ("ink/step3-pastel", 22280, 0x0f0f9da57fd09f78),
    ("ink/step3-nocrop", 23235, 0xb81dfd4f4b3b5070),
    ("ink/step3-thick", 3294, 0x8d97f420dde09d7a),
    ("edge/step1", 1832, 0xc14f05e4df7946bb),
    ("edge/step2", 22832, 0x7981db84a623c5e6),
    ("edge/step3-bw", 65702, 0xbca44b122c5266df),
    ("edge/step3-pastel", 69459, 0x12bf0cddcdd1ff56),
    ("edge/step3-nocrop", 30372, 0xc4e67f41dc33c930),
    ("edge/step3-lines4", 48632, 0x214714d2c8f2faa9),
    ("error/bad-bytes", 198, 0xdf07b78a73a39e0c),
];

#[test]
fn golden_outputs_unchanged() {
    let actual: Vec<(&str, usize, u64)> = cases()
        .into_iter()
        .map(|(name, input, config)| {
            let out = process(&input, &config);
            (name, out.len(), fnv1a(out.as_bytes()))
        })
        .collect();

    let mismatched: Vec<&(&str, usize, u64)> = actual
        .iter()
        .zip(EXPECTED.iter())
        .filter(|(a, e)| a != e)
        .map(|(a, _)| a)
        .collect();

    assert_eq!(
        actual.len(),
        EXPECTED.len(),
        "케이스 수와 EXPECTED 줄 수가 다르다"
    );

    if mismatched.is_empty() {
        return;
    }

    panic!(
        "출력이 달라졌다 ({}/{} 케이스). 의도한 변경이면 아래를 EXPECTED에 붙여넣는다:\n\n{}\n",
        mismatched.len(),
        actual.len(),
        actual
            .iter()
            .map(|(name, len, hash)| format!("    (\"{}\", {}, {:#018x}),", name, len, hash))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// 두 전처리 경로가 모두 테스트되고 있는지.
///
/// 이게 깨지면 골든 값이 아무리 맞아도 **한쪽 경로는 검사되지 않는다.**
/// 선화 경로와 사진 경로는 굵기·점수의 의미가 달라서 따로 덮어야 한다.
#[test]
fn paths_are_covered() {
    assert!(
        is_line_art(&line_art_input()),
        "선화 입력이 잉크 경로를 타지 않는다 — 골든 케이스의 절반이 무의미해진다"
    );
    assert!(
        !is_line_art(&photo_like_input()),
        "사진 입력이 잉크 경로를 탄다 — 에지 경로가 검사되지 않는다"
    );
}

/// 자동 크롭이 실제로 걸리는 케이스가 있는지.
///
/// 크롭이 아무 입력에서도 발동하지 않으면 2패스 전처리 전체가 검사되지 않는다.
#[test]
fn crop_branch_is_exercised() {
    let input = photo_like_input();
    let cropped = view_box(&process(&input, &config(3, 1, 0)));
    let full = view_box(&process(&input, &config(3, 0, 0)));

    assert_ne!(
        cropped, full,
        "자동 크롭이 걸리지 않아 2패스 전처리가 검사되지 않는다 (viewBox {cropped:?})"
    );
}

/// 잘못된 입력은 패닉이 아니라 에러 SVG로 끝나야 한다 (WASM에서 패닉은 복구 불가).
#[test]
fn bad_input_returns_error_svg() {
    let out = process(b"not an image at all", &config(3, 1, 0));

    assert!(out.starts_with("<svg"), "에러도 SVG로 돌려줘야 한다: {out}");
    assert!(out.contains("Failed to decode image"));
}

/// 골든 값이 깨졌을 때 「무엇이」 달라졌는지 보기 위한 진단.
/// 해시는 차이를 알려주지만 원인을 말해주지 않는다.
///
/// ```bash
/// cargo test --release -- --ignored --nocapture
/// ```
#[test]
#[ignore = "진단용 — 값을 찍기만 한다"]
fn diagnostic() {
    for (label, input) in [("ink", line_art_input()), ("edge", photo_like_input())] {
        let crop = process(&input, &config(3, 1, 0));
        println!(
            "DIAG {label}: viewBox crop={} full={} step3paths={} step2paths={}",
            view_box(&crop),
            view_box(&process(&input, &config(3, 0, 0))),
            crop.matches("<path").count(),
            process(&input, &config(2, 1, 0)).matches("<path").count(),
        );
    }
}

// ---------- 케이스 ----------

fn cases() -> Vec<(&'static str, Vec<u8>, PipelineConfig)> {
    let ink = line_art_input();
    let photo = photo_like_input();

    vec![
        ("ink/step1", ink.clone(), config(1, 1, 0)),
        ("ink/step2", ink.clone(), config(2, 1, 0)),
        ("ink/step3-bw", ink.clone(), config(3, 1, 0)),
        ("ink/step3-pastel", ink.clone(), config(3, 1, 1)),
        ("ink/step3-nocrop", ink.clone(), config(3, 0, 0)),
        ("ink/step3-thick", ink, thick_stroke_config()),
        ("edge/step1", photo.clone(), config(1, 1, 0)),
        ("edge/step2", photo.clone(), config(2, 1, 0)),
        ("edge/step3-bw", photo.clone(), config(3, 1, 0)),
        ("edge/step3-pastel", photo.clone(), config(3, 1, 1)),
        ("edge/step3-nocrop", photo.clone(), config(3, 0, 0)),
        ("edge/step3-lines4", photo, few_lines_config()),
        ("error/bad-bytes", b"not an image".to_vec(), config(3, 1, 0)),
    ]
}

/// UI 기본값 기준 설정. 실제 슬라이더 기본값과 같게 둔다.
fn config(step: u32, auto_crop: u32, color_mode: u32) -> PipelineConfig {
    PipelineConfig {
        step,
        blur_sigma: 1.5,
        edge_threshold: 90.0,
        simplify_epsilon: 3.0,
        max_line_count: 60,
        stroke_width: 2.0,
        max_dimension: 0,
        color_mode,
        auto_crop,
    }
}

/// 굵기·해상도 상한을 함께 흔든다 (stroke 비례 계산 경로)
fn thick_stroke_config() -> PipelineConfig {
    PipelineConfig {
        stroke_width: 5.0,
        max_dimension: 160,
        ..config(3, 1, 0)
    }
}

/// 슬롯이 후보보다 적은 경우. 후보가 11개이므로 4로 둬야 점수 순위와
/// 셀당 상한이 실제로 결과를 가른다 (60이면 전부 그려져 선택 로직이 검사되지 않는다).
fn few_lines_config() -> PipelineConfig {
    PipelineConfig {
        max_line_count: 4,
        ..config(3, 1, 0)
    }
}

// ---------- 입력 생성 ----------

const WIDTH: u32 = 220;
const HEIGHT: u32 = 170;

/// 평탄한 단색 면 + 굵은 어두운 획 → **잉크 경로**.
///
/// 획 밝기를 한 값으로 두면 Otsu 문턱이 그 값 자체가 되고 `< threshold`가
/// 획을 전부 제외해 잉크량 0이 된다. 실제 스캔처럼 밝기가 조금씩 흔들리게 둔다.
/// 그림을 화면 일부에만 두는 이유: **선화 경로에서도 자동 크롭이 걸려야** 한다.
/// 크롭이 걸릴 때만 「선화 판정을 1패스에서 한 번만 한다」는 불변식이 검사된다
/// (2패스에서 다시 재면 같은 그림이 사진으로 넘어가는 회귀가 있었다).
fn line_art_input() -> Vec<u8> {
    let mut img = RgbImage::from_pixel(WIDTH, HEIGHT, Rgb([250, 246, 238]));

    let mut stroke = |x0: u32, y0: u32, x1: u32, y1: u32| {
        for y in y0..y1.min(HEIGHT) {
            for x in x0..x1.min(WIDTH) {
                let shade = 14 + ((x + y) % 18) as u8;
                img.put_pixel(x, y, Rgb([shade, shade, shade + 4]));
            }
        }
    };

    // 얼굴 윤곽 대신 굵은 고리 하나 + 안쪽에 눈·눈썹·코·입
    stroke(58, 40, 162, 45);
    stroke(58, 123, 162, 128);
    stroke(58, 40, 63, 128);
    stroke(157, 40, 162, 128);
    stroke(78, 66, 100, 70); // 왼쪽 눈 (닫힌 고리)
    stroke(78, 66, 82, 84);
    stroke(96, 66, 100, 84);
    stroke(78, 80, 100, 84);
    stroke(120, 66, 142, 70); // 오른쪽 눈
    stroke(120, 66, 124, 84);
    stroke(138, 66, 142, 84);
    stroke(120, 80, 142, 84);
    stroke(76, 56, 102, 59); // 눈썹 (열린 선)
    stroke(118, 56, 144, 59);
    stroke(108, 88, 112, 102); // 코
    stroke(92, 108, 128, 112); // 입

    encode(img)
}

/// 매끈한 명암 변화 + 가운데에 몰린 디테일 → **에지 경로 + 자동 크롭 발동**.
///
/// 사진에는 gradient가 정확히 0인 넓은 면이 없다. 전면 그라디언트로 그 성질을
/// 만들고, 피사체처럼 가운데에만 디테일을 몰아 크롭이 걸리게 한다.
fn photo_like_input() -> Vec<u8> {
    let mut img = RgbImage::new(WIDTH, HEIGHT);

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            // 부드러운 배경 그라디언트 (평탄 비율을 0에 가깝게 만든다)
            let base = 90 + (x * 60 / WIDTH) + (y * 40 / HEIGHT);
            img.put_pixel(x, y, Rgb([base as u8, (base + 8) as u8, (base + 16) as u8]));
        }
    }

    // 가운데 피사체: 촘촘한 명암 대비
    for y in 50..120 {
        for x in 70..150 {
            let ring = ((x as i32 - 110).pow(2) + (y as i32 - 85).pow(2)) as f64;
            let value = match ring.sqrt() as u32 % 12 < 6 {
                true => 40,
                false => 215,
            };
            img.put_pixel(x, y, Rgb([value, value, value]));
        }
    }

    encode(img)
}

fn encode(img: RgbImage) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).unwrap();
    buf.into_inner()
}

// ---------- 도우미 ----------

/// 파이프라인이 이 입력을 선화로 보고 잉크 골격을 쓰는지.
/// `preprocess()`의 판정과 같은 조건이다.
fn is_line_art(buffer: &[u8]) -> bool {
    let img = image::load_from_memory(buffer).unwrap();
    let gray = blur::to_grayscale(&img);
    let blurred = blur::apply_gaussian_blur(&gray, 1.5);
    let (_, magnitudes) = edge::compute_sobel_edges(&blurred, 90.0);

    ink::looks_like_line_art(&magnitudes) && ink::has_plausible_amount(&ink::extract(&gray))
}

fn view_box(svg: &str) -> String {
    svg.split("viewBox=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or("없음")
        .to_string()
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;

    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }

    hash
}
