//! Two intentionally composed A3 landscape vector sheets from the accepted Rust model.
use crate::{Project, locale::grouped_integer, review, scene3d};
use pdf_writer::{
    Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr,
    types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap},
};
use ttf_parser::Face;

const PT_PER_MM: f32 = 72.0 / 25.4;
pub const A3_W: f32 = 420.0 * PT_PER_MM;
pub const A3_H: f32 = 297.0 * PT_PER_MM;
const INK: [f32; 3] = [0.075, 0.137, 0.204];
const SCALE_BAR: [f32; 3] = [0.125, 0.313, 0.266];
const SUB: [f32; 3] = [0.238, 0.338, 0.374];
const BORDER: [f32; 3] = [0.71, 0.77, 0.76];
const PAPER: [f32; 3] = [0.97, 0.978, 0.955];
const GREEN: [f32; 3] = [0.29, 0.46, 0.38];
const GOLD: [f32; 3] = [0.84, 0.73, 0.51];
const WHITE: [f32; 3] = [0.985, 0.989, 0.972];
const COLORS: [[f32; 3]; 4] = [
    [0.87, 0.92, 0.86],
    [0.57, 0.68, 0.60],
    [0.27, 0.42, 0.35],
    [0.35, 0.52, 0.44],
];
const REG: Name = Name(b"Regular");
const SEMI: Name = Name(b"Semibold");
const FONT_REG: &[u8] = include_bytes!("../assets/print/SourceSans3-Regular.ttf");
const FONT_SEMI: &[u8] = include_bytes!("../assets/print/SourceSans3-Semibold.ttf");

fn supported_characters() -> impl Iterator<Item = char> {
    (' '..='~').chain('¡'..='ž').chain(['–', '—', '₺'])
}

pub(crate) fn validate_note(note: &str) -> Result<(), &'static str> {
    if note.is_empty() {
        return Ok(());
    }
    let face = Face::parse(FONT_REG, 0).map_err(|_| "The bundled print font cannot be loaded.")?;
    if note.chars().count() > 92
        || !note.chars().all(|c| {
            supported_characters().any(|supported| c == supported) && face.glyph_index(c).is_some()
        })
    {
        return Err("Use at most 92 supported English or Turkish characters in the print note.");
    }
    Ok(())
}

fn embed(pdf: &mut Pdf, ids: [Ref; 6], name: Name, bytes: &[u8]) -> Result<(), &'static str> {
    let [font, cid_font, descriptor, stream, cid_map, unicode] = ids;
    let face = Face::parse(bytes, 0).map_err(|_| "The bundled print font cannot be loaded.")?;
    let unit = 1000.0 / f32::from(face.units_per_em());
    let box_ = face.global_bounding_box();
    let cmap_info = SystemInfo {
        registry: Str(b"Adobe"),
        ordering: Str(b"Identity"),
        supplement: 0,
    };
    let mut cmap = UnicodeCmap::new(Name(b"CRP445Unicode"), cmap_info);
    let mut gids = vec![0u8; (usize::from('₺' as u16) + 1) * 2];
    pdf.type0_font(font)
        .base_font(name)
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(cid_font)
        .to_unicode(unicode);
    {
        let mut font = pdf.cid_font(cid_font);
        font.subtype(CidFontType::Type2)
            .base_font(name)
            .system_info(cmap_info)
            .font_descriptor(descriptor)
            .cid_to_gid_map_stream(cid_map);
        let mut widths = font.widths();
        for character in supported_characters() {
            let Some(gid) = face.glyph_index(character) else {
                continue;
            };
            let cid = character as u16;
            let offset = usize::from(cid) * 2;
            gids[offset..offset + 2].copy_from_slice(&gid.0.to_be_bytes());
            cmap.pair(cid, character);
            widths.consecutive(
                cid,
                [f32::from(face.glyph_hor_advance(gid).unwrap_or(0)) * unit],
            );
        }
    }
    pdf.stream(cid_map, &gids);
    pdf.stream(unicode, cmap.finish().as_slice());
    pdf.font_descriptor(descriptor)
        .name(name)
        .flags(FontFlags::NON_SYMBOLIC)
        .bbox(Rect::new(
            f32::from(box_.x_min) * unit,
            f32::from(box_.y_min) * unit,
            f32::from(box_.x_max) * unit,
            f32::from(box_.y_max) * unit,
        ))
        .italic_angle(0.0)
        .ascent(f32::from(face.ascender()) * unit)
        .descent(f32::from(face.descender()) * unit)
        .cap_height(f32::from(face.capital_height().unwrap_or(face.ascender())) * unit)
        .stem_v(88.0)
        .font_file2(stream);
    pdf.stream(stream, bytes)
        .insert(Name(b"Length1"))
        .primitive(bytes.len() as i32);
    Ok(())
}

fn y(top: f32) -> f32 {
    A3_H - top
}

fn fill(c: &mut Content, color: [f32; 3]) {
    c.set_fill_rgb(color[0], color[1], color[2]);
}
fn stroke(c: &mut Content, color: [f32; 3]) {
    c.set_stroke_rgb(color[0], color[1], color[2]);
}

fn box_(c: &mut Content, frame: [f32; 4], color: [f32; 3]) {
    let [x, t, w, h] = frame;
    fill(c, color);
    c.rect(x, y(t + h), w, h).fill_nonzero();
}

fn rule(c: &mut Content, a: [f32; 2], b: [f32; 2], color: [f32; 3], width: f32) {
    stroke(c, color);
    c.set_line_width(width)
        .move_to(a[0], y(a[1]))
        .line_to(b[0], y(b[1]))
        .stroke();
}

fn tick(c: &mut Content, x: f32, top: f32) {
    rule(c, [x - 2., top + 2.], [x + 2., top - 2.], INK, 0.8);
}

fn text(c: &mut Content, x: f32, t: f32, size: f32, heavy: bool, color: [f32; 3], value: &str) {
    let encoded: Vec<u8> = value.encode_utf16().flat_map(u16::to_be_bytes).collect();
    fill(c, color);
    c.begin_text()
        .set_font(if heavy { SEMI } else { REG }, size)
        .next_line(x, y(t))
        .show(Str(&encoded))
        .end_text();
}

fn metric(value: f64, decimals: usize) -> String {
    let rendered = format!("{value:.decimals$}");
    let (whole, fraction) = rendered.split_once('.').unwrap_or((&rendered, ""));
    if fraction.is_empty() {
        return grouped_integer(whole);
    }
    format!("{},{fraction}", grouped_integer(whole))
}

fn face(c: &mut Content, points: impl IntoIterator<Item = [f32; 2]>, role: usize) {
    let mut points = points.into_iter();
    if let Some([x, t]) = points.next() {
        fill(c, COLORS[role]);
        stroke(c, GREEN);
        c.set_line_width(0.55).move_to(x, y(t));
        for [x, t] in points {
            c.line_to(x, y(t));
        }
        c.close_fill_nonzero_and_stroke();
    }
}

fn base(c: &mut Content, page: &str, title: &str, subtitle: &str) {
    box_(c, [0., 0., A3_W, A3_H], WHITE);
    box_(c, [0., 0., A3_W, 157.], INK);
    box_(c, [48., 27., 42., 2.], GOLD);
    text(
        c,
        48.,
        51.,
        11.,
        true,
        GOLD,
        "CRP445  /  RUST DESIGN STUDIO",
    );
    text(c, 48., 108., 46., true, WHITE, title);
    text(c, 50., 134., 13., false, WHITE, subtitle);
    rule(c, [48., 793.], [A3_W - 48., 793.], BORDER, 0.8);
    text(
        c,
        48.,
        815.,
        10.,
        true,
        SUB,
        "A3 LANDSCAPE  /  420 x 297 mm  /  Print at actual size",
    );
    text(c, A3_W - 128., 815., 10., true, SUB, page);
}

fn compare_page(project: &Project, active: usize, azimuth: f64) -> Result<Content, &'static str> {
    let a = scene3d::model(project, 0, true)?;
    let b = scene3d::model(project, 1, true)?;
    let draws = [
        scene3d::project_faces(&a, azimuth)?,
        scene3d::project_faces(&b, azimuth)?,
    ];
    let checks = review(project, active)?.assessments;
    let names = ["A", "B"];
    let mut content = Content::new();
    base(
        &mut content,
        "01 / 02",
        "Two schemes, one site",
        "Matched orthographic studies / Türkiye classroom geometry",
    );
    let margin = 48.;
    let gap = 22.;
    let panel = (A3_W - margin * 2.0 - gap) / 2.0;
    let [ax, ay, bx, by_] = scene3d::bounds(&draws[0]);
    let [cx, cy, dx, dy] = scene3d::bounds(&draws[1]);
    let (left, bottom, right, top) = (ax.min(cx), ay.min(cy), bx.max(dx), by_.max(dy));
    let k = ((panel - 44.0) / ((right - left) as f32)).min(318.0 / ((top - bottom) as f32));
    for i in 0..2 {
        let x = margin + i as f32 * (panel + gap);
        let mid_y = 398.;
        box_(&mut content, [x, 184., panel, 434.], PAPER);
        box_(
            &mut content,
            [x, 184., panel, 3.],
            if i == active { GREEN } else { BORDER },
        );
        text(
            &mut content,
            x + 18.,
            217.,
            17.,
            true,
            INK,
            &format!("VARIANT {}", names[i]),
        );
        text(
            &mut content,
            x + 18.,
            238.,
            10.,
            false,
            SUB,
            if i == active {
                "Selected scheme"
            } else {
                "Comparison scheme"
            },
        );
        let u0 = x + panel / 2.0;
        let uc = (left + right) / 2.0;
        let vc = (top + bottom) / 2.0;
        for surface in &draws[i] {
            face(
                &mut content,
                surface
                    .points
                    .iter()
                    .map(|[u, v]| [u0 + (*u - uc) as f32 * k, mid_y - (*v - vc) as f32 * k]),
                surface.role,
            );
        }
        rule(
            &mut content,
            [x + 18., 563.],
            [x + panel - 18., 563.],
            BORDER,
            0.6,
        );
        text(&mut content, x + 18., 588., 11., false, SUB, "FOOTPRINT");
        text(
            &mut content,
            x + 105.,
            588.,
            17.,
            true,
            INK,
            &format!(
                "{} m²",
                metric(checks[i].total_footprint_m2.unwrap_or(0.0), 1)
            ),
        );
        text(
            &mut content,
            x + panel / 2.,
            588.,
            11.,
            false,
            SUB,
            "GROSS FLOOR AREA",
        );
        text(
            &mut content,
            x + panel / 2. + 117.,
            588.,
            17.,
            true,
            INK,
            &format!(
                "{} m²",
                metric(checks[i].total_floor_area_m2.unwrap_or(0.0), 1)
            ),
        );
    }
    text(
        &mut content,
        48.,
        666.,
        14.,
        true,
        GREEN,
        "Matched orthographic camera",
    );
    text(
        &mut content,
        48.,
        690.,
        12.,
        false,
        SUB,
        &format!(
            "Azimuth {:.0} degrees. Tilt 32 degrees. Camera scale held constant between A and B.",
            azimuth
        ),
    );
    text(
        &mut content,
        48.,
        714.,
        12.,
        false,
        SUB,
        "Both scenes passed the rectangular site boundary and overlap checks.",
    );
    text(
        &mut content,
        48.,
        738.,
        12.,
        false,
        SUB,
        "Classroom assumption: 3,1 m floor-to-floor. Grid and datum are local to the study.",
    );
    Ok(content)
}

fn technical_page(project: &Project, active: usize) -> Result<Content, &'static str> {
    let scene = scene3d::model(project, active, true)?;
    let elevations = scene
        .objects
        .iter()
        .flat_map(|mesh| mesh.faces.iter().flatten().map(|&i| mesh.vertices[i][2]));
    let (z_min, z_max) = elevations.fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), z| {
        (min.min(z), max.max(z))
    });
    let variant = &project.variants[active];
    let w = project.site.width_m as f32;
    let d = project.site.depth_m as f32;
    let section_y = (variant.blocks[0].y_m + variant.blocks[0].depth_m / 2.0) as f32;
    let height = variant.blocks.iter().map(|b| b.floors).max().unwrap_or(1) as f32
        * scene3d::FLOOR_HEIGHT_M as f32;
    let denominator = [50, 100, 200, 250, 500, 1000, 1250, 2000, 2500, 5000]
        .into_iter()
        .find(|n| {
            let k = 1000.0 * PT_PER_MM / (*n as f32);
            w * k <= 408.0 && d * k <= 307.0 && height * k <= 246.0
        })
        .ok_or("No supported A3 geometry scale.")?;
    let k = 1000.0 * PT_PER_MM / denominator as f32;
    let mut c = Content::new();
    base(
        &mut c,
        "02 / 02",
        "Measured drawings",
        &format!(
            "Variant {} / Türkiye classroom grid / Units: m",
            scene.variant_id
        ),
    );
    let margin = 48.;
    let gap = 22.;
    let panel = (A3_W - margin * 2.0 - gap) / 2.0;
    let right = margin + panel + gap;
    box_(&mut c, [margin, 184., panel, 434.], PAPER);
    box_(&mut c, [right, 184., panel, 434.], PAPER);
    text(
        &mut c,
        margin + 18.,
        217.,
        17.,
        true,
        INK,
        "SITE PLAN / SECTION TRACE",
    );
    text(
        &mut c,
        right + 18.,
        217.,
        17.,
        true,
        INK,
        "SECTION S1 / MODEL HEIGHT",
    );
    let x = margin + (panel - w * k) / 2.;
    let plan_top = 249. + (309. - d * k) / 2.;
    box_(&mut c, [x, plan_top, w * k, d * k], COLORS[0]);
    stroke(&mut c, GREEN);
    c.set_line_width(0.7)
        .rect(x, y(plan_top + d * k), w * k, d * k)
        .stroke();
    let width_top = plan_top - 12.;
    for edge in [x, x + w * k] {
        rule(
            &mut c,
            [edge, plan_top - 2.],
            [edge, width_top - 4.],
            SUB,
            0.5,
        );
        tick(&mut c, edge, width_top);
    }
    rule(&mut c, [x, width_top], [x + w * k, width_top], SUB, 0.65);
    text(
        &mut c,
        x + w * k * 0.5 - 16.,
        width_top - 5.,
        10.,
        true,
        INK,
        &format!("{} m", metric(f64::from(w), 1)),
    );
    let depth_x = x + w * k + 13.;
    for edge in [plan_top, plan_top + d * k] {
        rule(
            &mut c,
            [x + w * k + 2., edge],
            [depth_x + 4., edge],
            SUB,
            0.5,
        );
        tick(&mut c, depth_x, edge);
    }
    rule(
        &mut c,
        [depth_x, plan_top],
        [depth_x, plan_top + d * k],
        SUB,
        0.65,
    );
    text(
        &mut c,
        depth_x + 5.,
        plan_top + d * k * 0.5,
        10.,
        true,
        INK,
        &format!("{} m", metric(f64::from(d), 1)),
    );
    for block in &variant.blocks {
        let bx = x + block.x_m as f32 * k;
        let bt = plan_top + block.y_m as f32 * k;
        box_(
            &mut c,
            [bx, bt, block.width_m as f32 * k, block.depth_m as f32 * k],
            GREEN,
        );
    }
    let trace = plan_top + section_y * k;
    c.set_dash_pattern([4., 2.], 0.);
    rule(&mut c, [x - 12., trace], [x + w * k + 12., trace], INK, 1.1);
    c.set_dash_pattern([], 0.);
    for end in [x - 12., x + w * k + 12.] {
        rule(&mut c, [end - 4., trace + 5.], [end, trace], INK, 1.0);
        rule(&mut c, [end + 4., trace + 5.], [end, trace], INK, 1.0);
    }
    text(&mut c, x - 33., trace - 4., 10., true, INK, "S1");
    let sx = right + (panel - w * k) / 2.;
    let ground = 522.;
    let first = &variant.blocks[0];
    rule(&mut c, [sx, ground], [sx + w * k, ground], INK, 1.2);
    for block in &variant.blocks {
        if section_y >= block.y_m as f32 && section_y <= (block.y_m + block.depth_m) as f32 {
            let bx = sx + block.x_m as f32 * k;
            let ht = block.floors as f32 * scene3d::FLOOR_HEIGHT_M as f32;
            box_(
                &mut c,
                [bx, ground - ht * k, block.width_m as f32 * k, ht * k],
                GREEN,
            );
            let label_y = ground - ht * k - 6.;
            text(
                &mut c,
                bx,
                label_y,
                10.,
                true,
                INK,
                &format!("M{} / {} m", block.id, metric(f64::from(ht), 1)),
            );
        }
    }
    // Put the independent height dimension outside the silhouette.
    let roof = ground - first.floors as f32 * scene3d::FLOOR_HEIGHT_M as f32 * k;
    let block_left = sx + first.x_m as f32 * k;
    let dim = sx - 14.;
    for station in [roof, ground] {
        rule(
            &mut c,
            [dim - 3., station],
            [block_left, station],
            SUB,
            0.45,
        );
        tick(&mut c, dim, station);
    }
    c.begin_marked_content(Name(b"CRP445SectionHeight"));
    rule(&mut c, [dim, roof], [dim, ground], SUB, 0.65);
    c.end_marked_content();
    text(&mut c, sx, ground + 19., 10., false, SUB, "Datum +0,0 m");
    let metres = if w >= 100. {
        20.
    } else if w >= 20. {
        10.
    } else {
        1.
    };
    for px in [margin + 18., right + 18.] {
        let t = 575.;
        c.begin_marked_content(Name(b"CRP445ScaleBar"));
        rule(&mut c, [px, t], [px + metres * k, t], SCALE_BAR, 1.2);
        c.end_marked_content();
        rule(&mut c, [px, t - 4.], [px, t + 4.], INK, 0.8);
        rule(
            &mut c,
            [px + metres * k, t - 4.],
            [px + metres * k, t + 4.],
            INK,
            0.8,
        );
        text(
            &mut c,
            px,
            t + 17.,
            10.,
            false,
            SUB,
            &format!("{metres:.0} m scale bar"),
        );
        text(
            &mut c,
            px + 90.,
            t + 17.,
            11.,
            true,
            INK,
            &format!("Scale 1:{denominator}"),
        );
    }
    text(
        &mut c,
        48.,
        665.,
        14.,
        true,
        GREEN,
        "Read the datum before reading the section",
    );
    text(
        &mut c,
        48.,
        690.,
        12.,
        false,
        SUB,
        "S1 cuts the first block midpoint, looking towards decreasing Y. Base levels use the local +0,0 m datum.",
    );
    text(
        &mut c,
        48.,
        714.,
        12.,
        false,
        SUB,
        &format!(
            "Study extent {} × {} m. XYZ Z range: {} to {} m.",
            metric(f64::from(w), 2),
            metric(f64::from(d), 2),
            metric(z_min, 2),
            metric(z_max, 2)
        ),
    );
    text(
        &mut c,
        48.,
        738.,
        12.,
        false,
        SUB,
        if project.study_note.is_empty() {
            "Source: CRP445 synthetic classroom grid. Verify one dimension against the selected XYZ export."
        } else {
            &project.study_note
        },
    );
    Ok(c)
}

pub mod type14;

pub fn export(project: &Project, active: usize, azimuth: f64) -> Result<Vec<u8>, &'static str> {
    finish_atlas(
        compare_page(project, active, azimuth)?,
        technical_page(project, active)?,
    )
}

fn finish_atlas(first: Content, second: Content) -> Result<Vec<u8>, &'static str> {
    let mut pdf = Pdf::new();
    let r = Ref::new;
    pdf.catalog(r(1)).pages(r(2));
    pdf.pages(r(2)).kids([r(3), r(4)]).count(2);
    for (page, content) in [(r(3), r(5)), (r(4), r(6))] {
        let mut obj = pdf.page(page);
        obj.parent(r(2))
            .media_box(Rect::new(0.0, 0.0, A3_W, A3_H))
            .contents(content);
        let mut resources = obj.resources();
        resources.fonts().pair(REG, r(7)).pair(SEMI, r(13));
        resources.finish();
        obj.finish();
    }
    pdf.stream(r(5), &first.finish());
    pdf.stream(r(6), &second.finish());
    embed(
        &mut pdf,
        [r(7), r(8), r(9), r(10), r(11), r(12)],
        Name(b"SourceSans3-Regular"),
        FONT_REG,
    )?;
    embed(
        &mut pdf,
        [r(13), r(14), r(15), r(16), r(17), r(18)],
        Name(b"SourceSans3-Semibold"),
        FONT_SEMI,
    )?;
    pdf.document_info(r(19))
        .title(TextStr("CRP445 - Comparative 3D atlas"));
    Ok(pdf.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn print_is_vector_and_depends_on_state() {
        let mut model = Project::default();
        let a = export(&model, 0, 35.0).expect("the board");
        assert!(a.starts_with(b"%PDF-"));
        assert!(a.windows(10).any(|x| x == b"/FontFile2"));
        model.variants[0].blocks[0].floors += 1;
        let b = export(&model, 0, 35.0).expect("changed board");
        assert_ne!(a, b);
    }
    #[test]
    fn inactive_draft_also_blocks_a_matched_print() {
        let mut model = Project::default();
        model.variants[1].blocks[0].x_m = 50.0;
        assert!(export(&model, 0, 35.0).is_err());
    }
}
