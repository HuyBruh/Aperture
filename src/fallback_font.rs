//! Characters missing from the embedded fonts, taken from the system's fonts: opened only
//! when such a character appears, one glyph at a time.

use ab_glyph::{Font, FontVec, PxScale};
use std::cell::RefCell;

pub struct Bitmap {
    pub w: usize,
    pub h: usize,
    pub xmin: i32,
    pub ymin: i32,
    pub advance: f32,
    pub cov: Vec<u8>,
}

#[cfg(windows)]
fn candidates(bold: bool) -> Vec<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into())).join("Fonts");
    let latin: &[&str] = if bold { &["seguisb.ttf", "segoeui.ttf"] } else { &["segoeui.ttf"] };
    latin
        .iter()
        .chain(&["arial.ttf", "YuGothM.ttc", "meiryo.ttc", "malgun.ttf", "msyh.ttc", "msjh.ttc", "msgothic.ttc", "LeelawUI.ttf", "Nirmala.ttc", "Nirmala.ttf", "seguisym.ttf", "seguiemj.ttf"])
        .map(|n| dir.join(n))
        .collect()
}

#[cfg(not(windows))]
fn candidates(bold: bool) -> Vec<std::path::PathBuf> {
    use std::path::{Path, PathBuf};
    fn walk(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if depth > 0 {
                    walk(&p, depth - 1, out);
                }
            } else if p.extension().is_some_and(|x| ["ttf", "otf", "ttc", "otc"].iter().any(|k| x.eq_ignore_ascii_case(k))) {
                out.push(p);
            }
        }
    }
    let mut all = Vec::new();
    let home = std::env::var("HOME").unwrap_or_default();
    for d in ["/usr/share/fonts".to_string(), "/usr/local/share/fonts".into(), format!("{home}/.local/share/fonts")] {
        walk(Path::new(&d), 4, &mut all);
    }
    // the plain upright fonts first, wide coverage before the rest
    let rank = |p: &PathBuf| {
        let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let family = ["notosans-", "notosans[", "dejavusans", "liberationsans", "notosanscjk", "sourcehansans", "wqy", "droidsansfallback", "unifont"]
            .iter()
            .position(|f| n.starts_with(f))
            .unwrap_or(20);
        let odd = ["italic", "oblique", "mono", "condensed", "serif", "emoji"].iter().any(|s| n.contains(s));
        let weight = if bold { !(n.contains("medium") || n.contains("semibold")) } else { !(n.contains("regular") || n == "dejavusans.ttf") };
        (odd, family, weight, n)
    };
    all.sort_by_key(rank);
    all.truncate(400);
    all
}

struct Set {
    todo: Vec<std::path::PathBuf>,
    open: Vec<FontVec>,
    /// Characters no font of the system has.
    missing: std::collections::HashSet<char>,
}

thread_local! {
    static SETS: RefCell<[Option<Set>; 2]> = const { RefCell::new([None, None]) };
}

/// `px` = em size, as everywhere in the renderer.
pub fn glyph(c: char, px: f32, bold: bool) -> Option<Bitmap> {
    SETS.with(|s| {
        let mut sets = s.borrow_mut();
        let set = sets[bold as usize].get_or_insert_with(|| {
            let mut todo = candidates(bold);
            todo.reverse();
            Set { todo, open: Vec::new(), missing: Default::default() }
        });
        if set.missing.contains(&c) {
            return None;
        }
        if let Some(b) = set.open.iter().find_map(|f| raster(f, c, px)) {
            return Some(b);
        }
        let mut todo = std::mem::take(&mut set.todo);
        let mut skipped = Vec::new();
        let mut found = None;
        while let Some(p) = todo.pop() {
            let font = std::fs::read(&p).ok().and_then(|b| FontVec::try_from_vec_and_index(b, 0).ok());
            let Some(font) = font else { continue };
            found = raster(&font, c, px);
            if found.is_some() {
                set.open.push(font);
                break;
            }
            // not needed for this character: do not keep it in memory
            skipped.push(p);
        }
        todo.extend(skipped.into_iter().rev());
        set.todo = todo;
        if found.is_none() {
            set.missing.insert(c);
        }
        found
    })
}

fn raster(font: &FontVec, c: char, px: f32) -> Option<Bitmap> {
    let id = font.glyph_id(c);
    if id.0 == 0 {
        return None;
    }
    let upem = font.units_per_em()?;
    // ab_glyph scales by the line height, the renderer by the em
    let scale = PxScale::from(px * font.height_unscaled() / upem);
    let advance = font.h_advance_unscaled(id) * px / upem;
    let Some(outline) = font.outline_glyph(id.with_scale(scale)) else {
        return Some(Bitmap { w: 0, h: 0, xmin: 0, ymin: 0, advance, cov: Vec::new() });
    };
    let b = outline.px_bounds();
    let (w, h) = (b.width().ceil() as usize, b.height().ceil() as usize);
    let mut cov = vec![0u8; w * h];
    outline.draw(|x, y, v| {
        if let Some(d) = cov.get_mut(y as usize * w + x as usize) {
            *d = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
    });
    Some(Bitmap { w, h, xmin: b.min.x as i32, ymin: -(b.min.y as i32 + h as i32), advance, cov })
}
