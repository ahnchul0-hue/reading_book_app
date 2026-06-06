//! PDF 텍스트 레이어 판정 + 추출 + 노이즈(머리말/꼬리말/페이지번호) 자동 감지.
//!
//! OCR 엔진은 두지 않는다. 텍스트 레이어가 없으면 [`ExtractResult::has_text_layer`] = false.
//! 위치(x/y/w/h) 기반 고도화는 Phase 1 에이전트 B 가 담당(현재는 줄 단위 기본 추출).

use std::collections::HashMap;

/// 추출된 한 줄.
#[derive(Debug, Clone)]
pub struct ExtractedLine {
    pub page: i64,
    pub line_idx: i64,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub is_noise: bool,
}

#[derive(Debug)]
pub struct ExtractResult {
    pub page_count: i64,
    pub has_text_layer: bool,
    pub lines: Vec<ExtractedLine>,
}

/// 텍스트 레이어로 인정할 페이지당 최소 문자 수.
const MIN_CHARS_PER_PAGE: f64 = 24.0;

/// PDF 바이트에서 페이지 수를 구한다(lopdf). 실패 시 1.
fn page_count(bytes: &[u8]) -> i64 {
    match lopdf::Document::load_mem(bytes) {
        Ok(doc) => doc.get_pages().len().max(1) as i64,
        Err(_) => 1,
    }
}

/// pdf-extract 는 일부 PDF 에서 panic 가능 → 격리 호출.
fn extract_text_safe(bytes: &[u8]) -> Option<String> {
    let owned = bytes.to_vec();
    std::panic::catch_unwind(move || pdf_extract::extract_text_from_mem(&owned).ok())
        .ok()
        .flatten()
}

/// 메인 추출. 텍스트 레이어 유무 판정 + 줄 분해 + 노이즈 플래그.
pub fn extract(bytes: &[u8]) -> ExtractResult {
    let pages = page_count(bytes);
    let raw = extract_text_safe(bytes).unwrap_or_default();

    let total_chars = raw.chars().filter(|c| !c.is_whitespace()).count() as f64;
    let has_text_layer = pages > 0 && total_chars / (pages as f64) >= MIN_CHARS_PER_PAGE;

    let mut lines: Vec<ExtractedLine> = Vec::new();
    if has_text_layer {
        // pdf-extract 는 폼피드('\u{0C}')로 페이지를 구분하는 경우가 많다.
        for (p_idx, page_text) in raw.split('\u{0C}').enumerate() {
            let mut line_idx: i64 = 0;
            for line in page_text.lines() {
                let t = line.trim();
                if t.is_empty() {
                    continue;
                }
                lines.push(ExtractedLine {
                    page: (p_idx as i64) + 1,
                    line_idx,
                    text: t.to_string(),
                    x: 0.0,
                    y: 0.0,
                    w: 0.0,
                    h: 0.0,
                    is_noise: false,
                });
                line_idx += 1;
            }
        }
        detect_noise(&mut lines);
    }

    ExtractResult {
        page_count: pages,
        has_text_layer,
        lines,
    }
}

/// 노이즈 자동 감지(휴리스틱):
///  1) 순수 페이지번호 패턴(숫자만 / "- 12 -" 류)
///  2) 여러 페이지에서 반복되는 첫/끝 줄(머리말·꼬리말)
pub fn detect_noise(lines: &mut [ExtractedLine]) {
    // 1) 페이지번호류
    for l in lines.iter_mut() {
        if is_page_number(&l.text) {
            l.is_noise = true;
        }
    }

    // 2) 페이지별 첫/끝 줄 수집 → 반복 빈도 카운트
    let mut by_page: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        by_page.entry(l.page).or_default().push(i);
    }
    let page_total = by_page.len();
    if page_total < 3 {
        return; // 페이지가 적으면 반복 판단 보류
    }

    let mut freq: HashMap<String, usize> = HashMap::new();
    let mut edge_indices: Vec<usize> = Vec::new();
    for idxs in by_page.values() {
        if let Some(&first) = idxs.first() {
            edge_indices.push(first);
            *freq.entry(normalize(&lines[first].text)).or_default() += 1;
        }
        if let Some(&last) = idxs.last() {
            if Some(&last) != idxs.first() {
                edge_indices.push(last);
                *freq.entry(normalize(&lines[last].text)).or_default() += 1;
            }
        }
    }

    // 절반 이상 페이지에서 반복되는 가장자리 줄 = 머리말/꼬리말
    let threshold = (page_total as f64 * 0.5).ceil() as usize;
    for i in edge_indices {
        let key = normalize(&lines[i].text);
        if key.len() >= 2 && freq.get(&key).copied().unwrap_or(0) >= threshold {
            lines[i].is_noise = true;
        }
    }
}

fn is_page_number(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.chars().count() > 12 {
        return false;
    }
    // 숫자, 공백, 하이픈, 점, 로마숫자 정도만으로 구성
    let stripped: String = t
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '·' | '–'))
        .collect();
    !stripped.is_empty()
        && (stripped.chars().all(|c| c.is_ascii_digit())
            || stripped.chars().all(|c| "ivxlcdmIVXLCDM".contains(c)))
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .filter(|c| !c.is_ascii_digit())
        .collect::<String>()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_page_numbers() {
        assert!(is_page_number("12"));
        assert!(is_page_number("- 7 -"));
        assert!(is_page_number("iv"));
        assert!(!is_page_number("Chapter 1 Introduction"));
    }

    #[test]
    fn flags_repeated_headers() {
        let mut lines: Vec<ExtractedLine> = (1..=4)
            .flat_map(|p| {
                vec![
                    line(p, 0, "어린 왕자"),
                    line(p, 1, &format!("본문 내용 {p}")),
                    line(p, 2, &format!("{p}")),
                ]
            })
            .collect();
        detect_noise(&mut lines);
        let header_noisy = lines.iter().filter(|l| l.line_idx == 0).all(|l| l.is_noise);
        assert!(header_noisy);
    }

    fn line(page: i64, idx: i64, text: &str) -> ExtractedLine {
        ExtractedLine {
            page,
            line_idx: idx,
            text: text.to_string(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            is_noise: false,
        }
    }

    #[test]
    fn extract_rejects_non_pdf() {
        // PDF 가 아닌 바이트 → 텍스트 레이어 없음
        let r = extract(b"this is plainly not a pdf file at all");
        assert!(!r.has_text_layer);
        assert!(r.lines.is_empty());
        assert!(r.page_count >= 1);
    }

    #[test]
    fn extract_reads_text_layer_pdf() {
        // 실제 텍스트 레이어가 있는 PDF 픽스처 → 추출 성공 + 줄 분해
        let bytes = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/sample_text.pdf"
        ));
        let r = extract(bytes);
        assert!(r.has_text_layer, "텍스트 레이어를 인식해야 함");
        assert!(!r.lines.is_empty(), "줄이 분해되어야 함");
        // 본문 일부 단어가 추출 결과에 포함되는지
        let joined = r
            .lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("Hello") || joined.to_lowercase().contains("hello"));
    }
}
