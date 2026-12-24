use std::path::Path;

use audio2midi::score::{
    diatonic_position, events_in_units, measure_count, total_units, MEASURE_UNITS,
};
use audio2midi::Note;

const PAGE_W: f64 = 842.0;
const PAGE_H: f64 = 595.0; // A4 landscape, points
const MEASURES_PER_SYSTEM: usize = 4;
const SYSTEMS_PER_PAGE: usize = 3;
const LINE_SPACING: f64 = 12.0;
const DIATONIC_PER_LINE: f64 = 2.0;
const TREBLE_TOP_DIATONIC: f64 = 38.0;
const STEM_LEN: f64 = 42.0;

fn step_px() -> f64 {
    LINE_SPACING / DIATONIC_PER_LINE
}

fn segments(events: &[(i64, i64, u8)]) -> Vec<(i64, i64, u8)> {
    let mut out = Vec::new();
    for &(s, e, m) in events {
        let mut cur = s;
        while cur < e {
            let meas_end = (cur / MEASURE_UNITS as i64 + 1) * MEASURE_UNITS as i64;
            let seg_end = e.min(meas_end);
            out.push((cur, seg_end, m));
            cur = seg_end;
        }
    }
    out
}

fn esc_text(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '(' => o.push_str("\\("),
            ')' => o.push_str("\\)"),
            '\\' => o.push_str("\\\\"),
            _ => o.push(c),
        }
    }
    o
}

fn rect_fill(x: f64, y: f64, w: f64, h: f64) -> String {
    format!("{x:.2} {y:.2} {w:.2} {h:.2} re f\n")
}

fn stroke_line(x1: f64, y1: f64, x2: f64, y2: f64, w: f64) -> String {
    format!("{x1:.2} {y1:.2} m {x2:.2} {y2:.2} l {w:.2} w S\n")
}

fn text(x: f64, y: f64, size: f64, s: &str) -> String {
    format!(
        "BT /F1 {size:.1} Tf 1 0 0 1 {x:.2} {y:.2} Tm ({}) Tj ET\n",
        esc_text(s)
    )
}

/// Filled ellipse with rotation, PDF coordinates (origin bottom-left, y up).
fn ellipse_fill(cx: f64, cy: f64, rx: f64, ry: f64, rot_deg: f64) -> String {
    let (sin, cos) = rot_deg.to_radians().sin_cos();
    let a = rx * cos;
    let b = rx * sin;
    let c = -ry * sin;
    let d = ry * cos;
    let k = 0.5523;
    format!(
        "q\n{a:.4} {b:.4} {c:.4} {d:.4} {cx:.2} {cy:.2} cm\n\
         1 0 m\n\
         1 {k:.4} {k:.4} 1 0 1 c\n\
         -{k:.4} 1 -1 {k:.4} -1 0 c\n\
         -1 -{k:.4} -{k:.4} -1 0 -1 c\n\
         {k:.4} -1 1 -{k:.4} 1 0 c\n\
         f\nQ\n"
    )
}

fn render_page(events: &[(i64, i64, u8)], first_meas: usize, count: usize) -> Vec<u8> {
    let margin_l = 64.0;
    let margin_r = 40.0;
    let margin_t = 70.0;
    let margin_b = 40.0;
    let content_w = PAGE_W - margin_l - margin_r;
    let measure_w = content_w / MEASURES_PER_SYSTEM as f64;
    let step = step_px();
    let _systems = ((count + MEASURES_PER_SYSTEM - 1) / MEASURES_PER_SYSTEM).max(1);
    let system_area_h = PAGE_H - margin_t - margin_b;
    let system_h = system_area_h / SYSTEMS_PER_PAGE as f64;
    let system_tops: Vec<f64> = (0..SYSTEMS_PER_PAGE)
        .map(|s| {
            margin_t + (s as f64) * system_h
                + (system_h - (STAFF_LINES - 1) as f64 * LINE_SPACING) / 2.0
        })
        .collect();

    let segs = segments(events);

    let mut ops = String::new();
    // white background
    ops.push_str(&format!("1 1 1 rg 0 0 {PAGE_W:.0} {PAGE_H:.0} re f\n"));
    // title
    ops.push_str(&format!("0 0 0 rg\n"));
    ops.push_str(&text(margin_l, PAGE_H - 40.0, 18.0, "MidiNote - Partition"));

    for s in 0..SYSTEMS_PER_PAGE {
        let top = system_tops[s];
        let bottom = top + (STAFF_LINES - 1) as f64 * LINE_SPACING;
        // staff lines
        for i in 0..STAFF_LINES {
            let y_down = top + i as f64 * LINE_SPACING;
            let y = PAGE_H - y_down;
            ops.push_str(&stroke_line(margin_l, y, PAGE_W - margin_r, y, 0.8));
        }
        // clef-ish + time signature text
        ops.push_str(&format!("0 0 0 rg\n"));
        ops.push_str(&text(14.0, PAGE_H - (top + 26.0), 22.0, "Sol"));
        ops.push_str(&text(54.0, PAGE_H - (top + 14.0), 14.0, "4/4"));
        // bar lines
        let base_local = s * MEASURES_PER_SYSTEM;
        let in_system = (count - base_local).min(MEASURES_PER_SYSTEM);
        for c in 0..=in_system {
            let x = margin_l + c as f64 * measure_w;
            let y1 = PAGE_H - top;
            let y2 = PAGE_H - bottom;
            ops.push_str(&stroke_line(x, y1, x, y2, 1.4));
        }
    }

    // notes
    for &(su, _eu, midi) in &segs {
        let measure_index = (su / MEASURE_UNITS as i64) as usize;
        if measure_index < first_meas || measure_index >= first_meas + count {
            continue;
        }
        let local = measure_index - first_meas;
        let s = local / MEASURES_PER_SYSTEM;
        let col = local % MEASURES_PER_SYSTEM;
        if s >= SYSTEMS_PER_PAGE {
            continue;
        }
        let top = system_tops[s];
        let offset = (su % MEASURE_UNITS as i64) as f64;
        let x_down = margin_l + col as f64 * measure_w + offset / MEASURE_UNITS as f64 * measure_w;
        let d = diatonic_position(midi);
        let y_down = top + (TREBLE_TOP_DIATONIC - d) * step;
        let x_pdf = x_down;
        let y_pdf = PAGE_H - y_down;
        let stem_down = d > 34.0;
        ops.push_str("0 0 0 RG\n");
        if stem_down {
            ops.push_str(&stroke_line(x_pdf, y_pdf - 4.0, x_pdf, y_pdf - STEM_LEN, 1.6));
        } else {
            ops.push_str(&stroke_line(x_pdf, y_pdf + 4.0, x_pdf, y_pdf + STEM_LEN, 1.6));
        }
        ops.push_str("0 0 0 rg\n");
        ops.push_str(&ellipse_fill(x_pdf, y_pdf, 8.0, 5.5, -20.0));
    }

    ops.into_bytes()
}

const STAFF_LINES: usize = 5;

/// Validation structurelle légère d'un PDF écrit par ce crate.
pub fn check_structure(bytes: &[u8]) -> anyhow::Result<usize> {
    if !bytes.starts_with(b"%PDF-") {
        anyhow::bail!("pas un en-tête PDF");
    }
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("%%EOF") {
        anyhow::bail!("marqueur %%EOF absent");
    }
    let all = text.matches("/Type /Page").count();
    let pages_only = text.matches("/Type /Pages").count();
    let page_count = all - pages_only;
    if page_count == 0 {
        anyhow::bail!("aucune page trouvée");
    }
    Ok(page_count)
}

/// Write a multi-page PDF (landscape A4) with the partition.
pub fn write_pdf(notes: &[Note], path: &Path) -> anyhow::Result<()> {
    let events = events_in_units(notes);
    let total = total_units(&events);
    let mcount = measure_count(total) as usize;
    let per_page = MEASURES_PER_SYSTEM * SYSTEMS_PER_PAGE;
    let pages = (mcount + per_page - 1) / per_page;

    let mut page_contents: Vec<Vec<u8>> = Vec::new();
    for p in 0..pages {
        let first = p * per_page;
        let count = per_page.min(mcount - first);
        page_contents.push(render_page(&events, first, count));
    }

    let bytes = assemble_pdf(&page_contents, PAGE_W, PAGE_H);
    std::fs::write(path, bytes).map_err(|e| anyhow::anyhow!("écriture PDF {}: {e}", path.display()))?;
    Ok(())
}

fn assemble_pdf(pages: &[Vec<u8>], w: f64, h: f64) -> Vec<u8> {
    let n_pages = pages.len();
    let font_obj = 1u32;
    let catalog_obj = 2u32;
    let pages_obj = 3u32;
    let page_base = 4u32;
    let content_base = 5u32;
    let total = 3 + 2 * n_pages;

    let mut objects: Vec<Vec<u8>> = vec![Vec::new(); (total + 1) as usize];
    objects[font_obj as usize] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec();
    objects[catalog_obj as usize] = format!("<< /Type /Catalog /Pages {pages_obj} 0 R >>").into_bytes();
    let kids: Vec<String> = (0..n_pages)
        .map(|i| format!("{} 0 R", page_base + 2 * (i as u32)))
        .collect();
    objects[pages_obj as usize] =
        format!("<< /Type /Pages /Kids [{}] /Count {n_pages} >>", kids.join(" ")).into_bytes();

    for (i, content) in pages.iter().enumerate() {
        let page_obj = page_base + 2 * (i as u32);
        let content_obj = content_base + 2 * (i as u32);
        let mut stream = Vec::new();
        stream.extend_from_slice(format!("<< /Length {} >>\nstream\n", content.len()).as_bytes());
        stream.extend_from_slice(content);
        stream.extend_from_slice(b"\nendstream");
        objects[content_obj as usize] = stream;
        objects[page_obj as usize] = format!(
            "<< /Type /Page /Parent {pages_obj} 0 R /MediaBox [0 0 {w:.0} {h:.0}] /Resources << /Font << /F1 {font_obj} 0 R >> >> /Contents {content_obj} 0 R >>"
        )
        .into_bytes();
    }

    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n");
    let mut offsets: Vec<u64> = vec![0; (total + 1) as usize];
    for num in 1..=total {
        offsets[num as usize] = out.len() as u64;
        out.extend_from_slice(format!("{num} 0 obj\n").as_bytes());
        out.extend_from_slice(&objects[num as usize]);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref_pos = out.len() as u64;
    let mut xref = format!("xref\n0 {}\n", total + 1).into_bytes();
    xref.extend_from_slice(b"0000000000 65535 f \n");
    for num in 1..=total {
        xref.extend_from_slice(format!("{:010} 00000 n \n", offsets[num as usize]).as_bytes());
    }
    out.extend_from_slice(&xref);
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root {catalog_obj} 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            total + 1
        )
        .as_bytes(),
    );
    out
}
