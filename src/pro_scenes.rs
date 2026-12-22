//! Layouts with an idea of their own, on the same readings and type as the clean collection:
//! skyline (a living sky and city), blocks (fields of color), heat (two minutes as a heat
//! map) and ticket (boarding passes).

use super::*;
use chrono::{Local, Timelike};
use crate::weather_icon::WeatherIcon;

const DARK: Rgb = (16, 16, 20);

fn lum(c: Rgb) -> f32 {
    0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32
}

/// Small repeatable noise in 0..1.
fn noise(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    (x % 10_007) as f32 / 10_007.0
}

/// Six readings, 3 x 2, sharing one value size.
#[allow(clippy::too_many_arguments)]
fn six(p: &mut Painter, s: &Sec, x: f32, y: f32, w: f32, h: f32, vcap: f32, ink: &Ink, k: f32) {
    let (cw, rh, lcap) = (w / 3.0, h / 2.0, 12.5 * k);
    for (i, c) in s.cells.iter().enumerate() {
        let cx = x + (i % 3) as f32 * cw;
        let cy = y + (i / 3) as f32 * rh + ((rh - kv_h(lcap, vcap, k)) / 2.0).round();
        // on colored fields only a warning keeps a color of its own
        let c = Cell { label: c.label, value: c.value.clone(), unit: c.unit.clone(), color: th().text, frac: c.frac };
        kv(p, cx, cy, cw - 12.0 * k, &c, lcap, vcap, ink, k);
    }
}

/// Clock, weather and song tiles in one column, as in Grid.
fn left_column(p: &mut Painter, d: &Data, v: &Vm, cover: Option<&Cover>, h: f32, ink: &Ink, k: f32) {
    let (x, w, g) = (M * k, 410.0 * k, G * k);
    let (h1, h3) = (172.0 * k, 104.0 * k);
    let h2 = h - 2.0 * M * k - 2.0 * g - h1 - h3;
    clock_tile(p, (x, M * k, w, h1), v, ink, k, 98.0 * k);
    weather_tile(p, (x, M * k + h1 + g, w, h2), v, ink, k);
    music_tile(p, (x, M * k + h1 + h2 + 2.0 * g, w, h3), d, cover, ink, k);
}

/// The three section columns to the right of `left_column`.
fn three(w: f32, h: f32, k: f32) -> [R; 3] {
    let (x0, g) = (M * k + 410.0 * k + G * k, G * k);
    let cw = ((w - M * k - x0 - 2.0 * g) / 3.0).floor();
    [0, 1, 2].map(|i| (x0 + i as f32 * (cw + g), M * k, cw, h - 2.0 * M * k))
}

// =================================================================== BLOCKS

/// Ink that reads on a field of color `c`.
fn ink_on(c: Rgb) -> Ink {
    let base = if lum(c) > 118.0 { DARK } else { WHITE };
    Ink { bg: c, text: base, muted: lerp_rgb(c, base, 0.78), dim: lerp_rgb(c, base, 0.66), line: (base, 60), card: c }
}

fn blocks(p: &mut Painter, w: f32, h: f32, sc: &Scale, d: &Data, v: &Vm, hist: Hist, cover: Option<&Cover>) {
    let k = sc.k;
    let ink = dark_ink();
    rect(p, (0.0, 0.0, w, h), ink.bg, 255);
    left_column(p, d, v, cover, h, &ink, k);
    let secs = sections(d, v, hist);
    let same = th().cpu == th().gpu && th().gpu == th().ram;
    let iw = three(w, h, k)[0].2 - 48.0 * k;
    let cap = secs.iter().map(|s| hero_fit(p, &s.hero, s.hero_unit, 146.0 * k, iw * 0.62)).fold(146.0 * k, f32::min);
    for (i, (s, r)) in secs.iter().zip(three(w, h, k)).enumerate() {
        // one-accent palettes: three steps of the same color
        let c = if same { lerp_rgb(s.colors[0], ink.bg, [0.0, 0.16, 0.32][i]) } else { lerp_rgb(s.colors[0], s.colors[1], 0.25) };
        let hot = s.hero_color != th().text && s.hero_color != th().dim;
        let c = if hot { s.hero_color } else { c };
        let on = ink_on(c);
        let (x, y, cw, ch) = r;
        tile(p, r, RAD * k, c);
        let (ix, iw) = (x + 24.0 * k, cw - 48.0 * k);
        let head = y + PD * k + 15.0 * k;
        let nw = caps(p, ix, head, s.name, 15.0 * k, on.text, k);
        let dev = ellipsize(p, &s.device, 14.0 * k, W::Regular, iw - nw - 24.0 * k);
        text_r(p, ix + iw, head, &dev, 14.0 * k, W::Regular, on.muted);
        let hb = head + 24.0 * k + 146.0 * k;
        let vw = p.text(ix - cap * 0.04, hb, &s.hero, cap, W::Medium, on.text, 255);
        p.text(ix + vw + cap * 0.02, hb - cap + cap * 0.3, s.hero_unit, cap * 0.3, W::Medium, on.muted, 255);
        text_r(p, ix + iw, hb, &s.side, 17.0 * k, W::Regular, on.text);
        rect(p, (ix, (hb + 24.0 * k).round(), iw, (2.0 * k).round()), on.text, 70);
        six(p, s, ix, hb + 30.0 * k, iw, y + ch - 14.0 * k - hb - 30.0 * k, 31.0 * k, &on, k);
    }
}

// =================================================================== HEAT

/// Color of a heat cell: from the tile to the section color, white-hot at the top.
fn heat_c(base: Rgb, colors: [Rgb; 2], f: f32) -> Rgb {
    let f = f.clamp(0.0, 1.0);
    if f < 0.7 { lerp_rgb(base, colors[0], 0.10 + 0.90 * (f / 0.7)) } else { lerp_rgb(colors[0], lerp_rgb(colors[1], WHITE, 0.55), (f - 0.7) / 0.3) }
}

fn heat(p: &mut Painter, w: f32, h: f32, sc: &Scale, d: &Data, v: &Vm, hist: Hist, cover: Option<&Cover>) {
    let k = sc.k;
    let ink = dark_ink();
    rect(p, (0.0, 0.0, w, h), ink.bg, 255);
    left_column(p, d, v, cover, h, &ink, k);
    let secs = sections(d, v, hist);
    let net_max = hist.2.iter().cloned().fold(256.0f32, f32::max);
    let maps = [(hist.0, 100.0, "Load"), (hist.1, 100.0, "Load"), (hist.2, net_max, "Download")];
    for ((s, r), (hs, max, what)) in secs.iter().zip(three(w, h, k)).zip(maps) {
        let (x, y, cw, ch) = r;
        tile(p, r, RAD * k, card_c(&ink));
        let (ix, iw) = (x + PD * k, cw - 2.0 * PD * k);
        let head = y + PD * k + LC * k;
        sec_head(p, ix, head, iw, s, LC * k, &ink, k);
        let hcap = 88.0 * k;
        let hb = head + 18.0 * k + hcap;
        let cap = hero_fit(p, &s.hero, s.hero_unit, hcap, iw * 0.62);
        hero(p, ix, hb, &s.hero, s.hero_unit, cap, hero_c(s.hero_color, &ink), ink.muted);
        text_r(p, ix + iw, hb, &s.side, 17.0 * k, W::Regular, ink.muted);
        let lcap = 12.0 * k;
        let lw = spaced_width(p, &format!("{} \u{b7} 2 min", what).to_uppercase(), lcap, W::Medium, 1.5 * k);
        caps(p, ix + iw - lw, hb - 32.0 * k, &format!("{what} \u{b7} 2 min"), lcap, ink.dim, k);
        // 24 x 5 cells, one second each, oldest at the top left, newest at the bottom right
        let (cols, rows) = (24usize, 5usize);
        let pitch = iw / cols as f32;
        let cell = (pitch - 4.0 * k).floor();
        let (step, top) = (pitch.min(19.0 * k), hb + 24.0 * k);
        let empty = lerp_rgb(ink.bg, WHITE, 0.115);
        let n = hs.len();
        for i in 0..cols * rows {
            let (cx, cy) = (ix + (i / rows) as f32 * pitch, top + (i % rows) as f32 * step);
            let c = (i + n).checked_sub(cols * rows).and_then(|j| hs.get(j)).map_or(empty, |val| heat_c(empty, s.colors, val / max));
            p.layer.fill_rrect_solid((cx.round(), cy.round(), cell, cell.min(step - 3.0 * k).floor()), 4.0 * k, c, 255);
        }
        let below = top + rows as f32 * step + 4.0 * k;
        six(p, s, ix, below, iw, y + ch - 12.0 * k - below, 29.0 * k, &ink, k);
    }
}

// =================================================================== TICKET

const CREAM: Rgb = (241, 236, 224);

/// A pass: rounded paper with a notch on both sides at `perf` and a dashed fold.
fn pass(p: &mut Painter, r: R, perf: f32, bg: Rgb, k: f32) {
    let (x, y, w, h) = (r.0.round(), r.1.round(), r.2.round(), r.3.round());
    p.layer.fill_rrect_solid((x, y, w, h), 18.0 * k, CREAM, 255);
    circle(p, x, perf, 11.0 * k, bg, 255);
    circle(p, x + w, perf, 11.0 * k, bg, 255);
    let mut dx = x + 22.0 * k;
    while dx < x + w - 24.0 * k {
        rect(p, (dx.round(), (perf - 1.0 * k).round(), (7.0 * k).round(), (2.0 * k).round()), (120, 114, 102), 150);
        dx += 14.0 * k;
    }
}

/// Bars of a barcode over the whole width; the part up to `frac` in color.
fn barcode(p: &mut Painter, r: R, frac: Option<f32>, c: Rgb, seed: u32, k: f32) {
    let (x, y, w, h) = r;
    let (mut bx, mut i) = (x, seed);
    while bx < x + w - 2.0 * k {
        let bw = ((1.0 + (noise(i) * 4.0).floor()) * 1.6 * k).round().max(1.0).min(x + w - bx);
        let on = frac.is_some_and(|f| (bx - x) / w < f);
        rect(p, (bx.round(), y.round(), bw, h.round()), if on { c } else { (52, 50, 46) }, if on { 255 } else { 120 });
        bx += bw + ((1.0 + (noise(i + 7919) * 3.0).floor()) * 1.6 * k).round().max(1.0);
        i += 1;
    }
}

fn ticket(p: &mut Painter, w: f32, h: f32, sc: &Scale, d: &Data, v: &Vm, hist: Hist, cover: Option<&Cover>) {
    let k = sc.k;
    let bg = lerp_rgb(th().bg, (0, 0, 0), 0.2);
    rect(p, (0.0, 0.0, w, h), bg, 255);
    let ink = Ink { bg: CREAM, text: (26, 25, 24), muted: (92, 88, 80), dim: (128, 122, 110), line: ((0, 0, 0), 46), card: (228, 222, 208) };
    let (m, g) = (M * k, G * k);
    let lw = 410.0 * k;
    let ch = h - 2.0 * m;
    let band = 44.0 * k;
    let perf = m + band + 166.0 * k;
    // a dark enough version of the accent to carry white or dark text on the paper
    let deep = |c: Rgb| if lum(c) > 200.0 { lerp_rgb(c, (0, 0, 0), 0.25) } else { c };
    let header = |p: &mut Painter, x: f32, cw: f32, name: &str, right: &str, c: Rgb| {
        let on = ink_on(c);
        p.layer.fill_rrect_solid((x.round(), m.round(), cw.round(), (band + 18.0 * k).round()), 18.0 * k, c, 255);
        rect(p, (x.round(), (m + band).round(), cw.round(), (18.0 * k).round()), CREAM, 255);
        let nw = caps(p, x + 24.0 * k, m + band / 2.0 + 7.5 * k, name, 15.0 * k, on.text, k);
        let t = ellipsize(p, right, 14.0 * k, W::Regular, cw - nw - 72.0 * k);
        text_r(p, x + cw - 24.0 * k, m + band / 2.0 + 7.0 * k, &t, 14.0 * k, W::Regular, on.muted);
    };
    // ---- the traveller's pass: time, weather, song
    let x = m;
    pass(p, (x, m, lw, ch), perf, bg, k);
    header(p, x, lw, &v.wd, &v.date, lerp_rgb(th().text, th().muted, 0.15));
    let (ix, iw) = (x + 24.0 * k, lw - 48.0 * k);
    let tb = m + band + 26.0 * k + 96.0 * k;
    let tcap = p.fit(&v.hhmm, 96.0 * k, iw, W::Medium);
    p.text(ix - 4.0 * k, tb, &v.hhmm, tcap, W::Medium, ink.text, 255);
    if let Some(wx) = &v.wx {
        let line = format!("{} \u{b7} {}", wx.cond, wx.city);
        let tw = p.width(&wx.temp, 20.0 * k, W::Medium);
        p.text(ix, tb + 32.0 * k, &wx.temp, 20.0 * k, W::Medium, ink.text, 255);
        let line = ellipsize(p, line.trim_end_matches([' ', '\u{b7}']), 15.0 * k, W::Regular, iw - tw - 14.0 * k);
        p.text(ix + tw + 14.0 * k, tb + 31.0 * k, &line, 15.0 * k, W::Regular, ink.muted, 255);
        wx_days_plain(p, ix, perf + 20.0 * k, iw, &wx.days, &ink, k);
    }
    music(p, d, cover, (ix, m + ch - 24.0 * k - 82.0 * k, iw, 82.0 * k), 18.0 * k, &ink, k, true);
    // ---- one pass per section
    let secs = sections(d, v, hist);
    let x0 = m + lw + g;
    let cw = ((w - m - x0 - 2.0 * g) / 3.0).floor();
    let cap = secs.iter().map(|s| hero_fit(p, &s.hero, s.hero_unit, 106.0 * k, (cw - 48.0 * k) * 0.6)).fold(106.0 * k, f32::min);
    let loads = [Some(v.cpu_frac), v.gpu_frac, Some(v.ram_frac)];
    for (i, s) in secs.iter().enumerate() {
        let x = x0 + i as f32 * (cw + g);
        let c = deep(s.colors[0]);
        pass(p, (x, m, cw, ch), perf, bg, k);
        header(p, x, cw, s.name, &s.device, c);
        let (ix, iw) = (x + 24.0 * k, cw - 48.0 * k);
        let hb = m + band + 30.0 * k + 106.0 * k;
        let hot = s.hero_color != th().text && s.hero_color != th().dim;
        let hc = if hot { (200, 40, 36) } else { ink.text };
        let vw = p.text(ix - cap * 0.04, hb, &s.hero, cap, W::Medium, hc, 255);
        p.text(ix + vw + cap * 0.02, hb - cap + cap * 0.3, s.hero_unit, cap * 0.3, W::Medium, ink.muted, 255);
        if !s.side.is_empty() {
            text_r(p, ix + iw, hb, &s.side, 17.0 * k, W::Regular, ink.muted);
        }
        let bar_h = 40.0 * k;
        let by = m + ch - 24.0 * k - bar_h;
        six(p, s, ix, perf + 8.0 * k, iw, by - 10.0 * k - perf - 8.0 * k, 29.0 * k, &ink, k);
        barcode(p, (ix, by, iw, bar_h), loads[i], c, 97 * (i as u32 + 1), k);
    }
}

/// The three days as dark text on paper (the weather pictures are drawn for dark screens).
fn wx_days_plain(p: &mut Painter, x: f32, top: f32, w: f32, days: &[DayFc], ink: &Ink, k: f32) {
    let cw = w / 3.0;
    for (i, DayFc { name, hi, lo, .. }) in days.iter().take(3).enumerate() {
        let cx = x + i as f32 * cw;
        caps(p, cx, top + 12.5 * k, name, 12.5 * k, ink.dim, k);
        let hw = p.text(cx, top + 12.5 * k + 9.0 * k + 26.0 * k, hi, 26.0 * k, W::Regular, ink.text, 255);
        p.text(cx + hw + 6.0 * k, top + 12.5 * k + 9.0 * k + 26.0 * k, lo, 17.0 * k, W::Regular, ink.muted, 255);
    }
}

// =================================================================== SKYLINE

/// Sky colors (top, middle, horizon) through the day, kept dark enough for white text.
fn sky_at(hour: f32) -> [Rgb; 3] {
    const KEYS: [(f32, [Rgb; 3]); 9] = [
        (0.0, [(5, 8, 22), (12, 18, 44), (30, 36, 74)]),
        (5.0, [(10, 14, 38), (38, 34, 84), (112, 64, 104)]),
        (6.8, [(28, 44, 96), (104, 78, 126), (226, 132, 96)]),
        (9.0, [(22, 74, 138), (44, 108, 170), (112, 158, 190)]),
        (13.0, [(16, 74, 148), (34, 104, 178), (92, 150, 200)]),
        (16.5, [(20, 66, 134), (54, 98, 160), (150, 142, 156)]),
        (18.6, [(28, 32, 88), (120, 56, 108), (240, 122, 74)]),
        (20.2, [(10, 14, 40), (34, 30, 80), (98, 54, 98)]),
        (24.0, [(5, 8, 22), (12, 18, 44), (30, 36, 74)]),
    ];
    let i = KEYS.iter().rposition(|key| key.0 <= hour).unwrap_or(0).min(KEYS.len() - 2);
    let t = ((hour - KEYS[i].0) / (KEYS[i + 1].0 - KEYS[i].0)).clamp(0.0, 1.0);
    [0, 1, 2].map(|j| lerp_rgb(KEYS[i].1[j], KEYS[i + 1].1[j], t))
}

/// How dark it is outside, 0 (day) to 1 (night).
fn darkness(hour: f32) -> f32 {
    let (rise, set) = ((hour - 5.2) / 2.0, (20.4 - hour) / 2.0);
    1.0 - rise.min(set).clamp(0.0, 1.0)
}

fn skyline(p: &mut Painter, w: f32, h: f32, sc: &Scale, d: &Data, v: &Vm, hist: Hist, cover: Option<&Cover>) {
    let k = sc.k;
    let now = Local::now();
    let hour = std::env::var("APERTURE_PREVIEW_HOUR").ok().and_then(|s| s.parse().ok()).unwrap_or(now.hour() as f32 + now.minute() as f32 / 60.0);
    let icon = v.wx.as_ref().map(|x| x.icon);
    let grey: f32 = match icon {
        Some(WeatherIcon::Cloudy | WeatherIcon::Fog | WeatherIcon::Drizzle) => 0.45,
        Some(WeatherIcon::Rain | WeatherIcon::Thunder | WeatherIcon::Snow) => 0.6,
        Some(WeatherIcon::PartlyCloudy) => 0.12,
        _ => 0.0,
    };
    let night = darkness(hour);
    let key = format!("skyline-{}-{icon:?}-{w}x{h}", (hour * 12.0) as i32);
    cached_bg(p, key, &|q: &mut Painter| sky(q, w, h, k, hour, night, grey, icon));

    // ---- the city: two rows of buildings, one per two seconds; height = load
    let ground = h;
    let n = 60usize;
    let bw = w / n as f32;
    let sky_low = sky_at(hour)[2];
    let far = lerp_rgb(lerp_rgb(sky_low, (90, 96, 110), grey), (8, 10, 22), 0.55);
    let near = lerp_rgb(lerp_rgb(sky_low, (60, 64, 76), grey), (5, 6, 14), 0.86);
    let pair = |hs: &VecDeque<f32>, i: usize| -> Option<f32> {
        let j = (hs.len() + i * 2).checked_sub(n * 2)?;
        Some(hs.get(j)?.max(*hs.get(j + 1).unwrap_or(&0.0)) / 100.0)
    };
    for i in 0..n {
        // GPU behind, shifted by half a building
        let f = pair(hist.1, i).unwrap_or(0.0).clamp(0.0, 1.0);
        let bh = ((34.0 + 12.0 * noise(i as u32 + 400) + 118.0 * f) * k).round();
        let x = (i as f32 - 0.5) * bw;
        rect(p, (x.round(), ground - bh, (bw * (0.8 + 0.25 * noise(i as u32 + 90))).round(), bh), far, 255);
    }
    let lit = lerp_rgb((255, 214, 140), th().cpu[1], 0.25);
    for i in 0..n {
        let f = pair(hist.0, i).unwrap_or(0.0).clamp(0.0, 1.0);
        let bh = ((22.0 + 14.0 * noise(i as u32) + 96.0 * f) * k).round();
        let x = (i as f32 * bw).round();
        let bwi = (bw * (0.72 + 0.3 * noise(i as u32 + 31))).round();
        let y = ground - bh;
        rect(p, (x, y, bwi, bh), near, 255);
        if noise(i as u32 + 7) > 0.8 {
            rect(p, ((x + bwi / 2.0).round(), y - 9.0 * k, (2.0 * k).max(1.0).round(), 9.0 * k), near, 255);
        }
        // windows: lit after dark, more of them the busier the CPU was
        if night > 0.25 {
            let (mut wy, mut r) = (y + 7.0 * k, 0u32);
            while wy < h - 6.0 * k {
                for c in 0..3u32 {
                    let wx = x + bwi * (0.2 + 0.25 * c as f32);
                    if noise(i as u32 * 131 + r * 17 + c * 7 + 5) < 0.22 + 0.55 * f {
                        rect(p, (wx.round(), wy.round(), (3.0 * k).round(), (4.0 * k).round()), lit, (210.0 * night) as u8);
                    }
                }
                wy += 10.0 * k;
                r += 1;
            }
        }
    }

    // ---- readings, white on the sky
    let ink = Ink { bg: (0, 0, 0), text: WHITE, muted: (226, 230, 240), dim: (198, 205, 220), line: (WHITE, 50), card: (0, 0, 0) };
    let secs = sections(d, v, hist);
    let m = 32.0 * k;
    let (xs, sw) = columns(w, m, 400.0 * k, 34.0 * k);
    let head = 30.0 * k + LC * k;
    let hcap = 92.0 * k;
    let hb = head + 18.0 * k + hcap;
    date_line(p, xs[0], head, v, p_fit_caps(p, &format!("{}  \u{b7}  {}", v.wd, v.date), LC * k, 400.0 * k, k), ink.muted, k);
    let ccap = p.fit(&v.hhmm, hcap, 400.0 * k, W::Light);
    p.text(xs[0] - ccap * 0.05, hb, &v.hhmm, ccap, W::Light, ink.text, 255);
    if let Some(wx) = &v.wx {
        let y = hb + 24.0 * k;
        let tw = p.text(xs[0], y + 30.0 * k, &wx.temp, 30.0 * k, W::Regular, ink.text, 255);
        let c = ellipsize(p, &wx.cond, 16.0 * k, W::Medium, 400.0 * k - tw - 18.0 * k);
        p.text(xs[0] + tw + 18.0 * k, y + 12.0 * k, &c, 15.0 * k, W::Medium, ink.text, 255);
        let c = ellipsize(p, &wx.city, 14.0 * k, W::Regular, 400.0 * k - tw - 18.0 * k);
        p.text(xs[0] + tw + 18.0 * k, y + 33.0 * k, &c, 14.0 * k, W::Regular, ink.muted, 255);
        wx_days(p, xs[0], hb + 18.0 * k + 65.0 * k + 8.0 * k, 400.0 * k, v, 12.5 * k, 28.0 * k, &ink, k);
    }
    for (s, x) in secs.iter().zip(&xs[1..]) {
        caps(p, *x, head, s.name, LC * k, ink.text, k);
        let nw = spaced_width(p, &s.name.to_uppercase(), LC * k, W::Medium, 1.5 * k);
        let dev = ellipsize(p, &s.device, LC * k, W::Regular, sw - nw - 20.0 * k);
        text_r(p, x + sw, head, &dev, LC * k, W::Regular, ink.muted);
        let cap = hero_fit(p, &s.hero, s.hero_unit, hcap, sw * 0.6);
        hero(p, *x, hb, &s.hero, s.hero_unit, cap, hero_c(s.hero_color, &ink), ink.muted);
        text_r(p, x + sw, hb, &s.side, 17.0 * k, W::Regular, ink.muted);
        rect(p, (x.round(), (hb + 16.0 * k).round(), sw, 1.0), WHITE, 60);
        six(p, s, *x, hb + 18.0 * k, sw, 130.0 * k, 28.0 * k, &ink, k);
    }
    // ---- the song on a glass strip above the roofs, only while something plays
    if d.track.is_some() {
        let (mx, my, mw, mh) = ((xs[0] - 14.0 * k).round(), (h - 22.0 * k - 92.0 * k).round(), (428.0 * k).round(), (92.0 * k).round());
        p.layer.fill_rrect_solid((mx, my, mw, mh), 18.0 * k, (8, 10, 20), 190);
        p.layer.stroke_rrect((mx, my, mw, mh), 18.0 * k, 1.0, WHITE, 40);
        music(p, d, cover, (mx + 14.0 * k, my + 14.0 * k, mw - 30.0 * k, mh - 28.0 * k), 17.0 * k, &ink, k, false);
    }
}

/// Largest cap at which a spaced label fits.
fn p_fit_caps(p: &Painter, text: &str, cap: f32, max: f32, k: f32) -> f32 {
    let w = spaced_width(p, &text.to_uppercase(), cap, W::Medium, 1.5 * k);
    if w > max { (cap * max / w).floor() } else { cap }
}

#[allow(clippy::too_many_arguments)]
fn sky(p: &mut Painter, w: f32, h: f32, k: f32, hour: f32, night: f32, grey: f32, icon: Option<WeatherIcon>) {
    let c = sky_at(hour).map(|c| {
        let g = lerp_rgb((92, 100, 116), (16, 19, 28), night);
        lerp_rgb(c, g, grey)
    });
    for y in 0..h as i32 {
        let t = (y as f32 / h).powf(1.25);
        p.layer.span_over(y, 0, w as i32, gradient_at(&c, t), 255);
    }
    let clear = 1.0 - grey;
    if night > 0.2 {
        for i in 0..170u32 {
            let (x, y) = (noise(i * 3 + 1) * w, noise(i * 3 + 2).powf(1.4) * h * 0.7);
            let a = night * clear * (0.25 + 0.75 * noise(i * 3 + 3));
            // faint behind the figures: a star must not look like a decimal point
            let a = if y < 300.0 * k { a * 0.45 } else { a };
            circle(p, x, y, (0.6 + 0.8 * noise(i + 999)) * k, WHITE, (200.0 * a) as u8);
        }
    }
    // sun from 6 to 20 h, moon the rest, along an arc
    let day = (6.0..20.0).contains(&hour);
    let f = if day { (hour - 6.0) / 14.0 } else { ((hour - 20.0).rem_euclid(24.0)) / 10.0 };
    // it stands in the free places between the figures; low over the roofs when it rises / sets
    let (sx, sy) = match f {
        f if f < 0.13 => (0.315 * w, 322.0 * k),
        f if f > 0.87 => (0.735 * w, 322.0 * k),
        f => ([0.37, 0.627, 0.627, 0.885][((f - 0.13) / 0.74 * 4.0).min(3.0) as usize] * w, 84.0 * k),
    };
    let a = clear.powi(2);
    if day {
        let warm = lerp_rgb((255, 238, 200), (255, 176, 104), ((f - 0.5).abs() * 2.0).powi(2));
        glow(p, sx, sy, 190.0 * k, warm, 0.42 * a);
        circle(p, sx, sy, 26.0 * k, warm, (235.0 * a) as u8);
    } else {
        glow(p, sx, sy, 120.0 * k, (196, 208, 240), 0.30 * a);
        circle(p, sx, sy, 21.0 * k, (232, 236, 248), (240.0 * a) as u8);
        for (dx, dy, r) in [(-6.0, -4.0, 4.5), (6.0, 5.0, 3.5), (3.0, -9.0, 2.5)] {
            circle(p, sx + dx * k, sy + dy * k, r * k, (196, 203, 222), (200.0 * a) as u8);
        }
    }
    // clouds: soft banks across the upper half
    let banks = match icon {
        Some(WeatherIcon::Clear) | None => 0,
        Some(WeatherIcon::PartlyCloudy) => 4,
        _ => 11,
    };
    let cc = lerp_rgb((214, 222, 236), (70, 76, 98), night.max(grey * 0.6));
    for i in 0..banks {
        let (x, y) = (noise(i * 5 + 40) * w, (0.10 + 0.52 * noise(i * 5 + 41)) * h);
        let size = (70.0 + 80.0 * noise(i * 5 + 42)) * k;
        for j in 0..7u32 {
            let t = j as f32 / 6.0 - 0.5;
            let r = size * (0.42 + 0.35 * (1.0 - (2.0 * t).powi(2)) * (0.7 + 0.5 * noise(i * 31 + j)));
            glow_flat(p, x + t * size * 3.0, y + size * 0.18 * noise(i * 17 + j), r * 1.5, r * 0.62, cc, 0.20);
        }
    }
    match icon {
        Some(WeatherIcon::Rain | WeatherIcon::Drizzle | WeatherIcon::Thunder) => {
            for i in 0..260u32 {
                let (x, y, l) = (noise(i * 2 + 5) * w, noise(i * 2 + 6) * h, (9.0 + 16.0 * noise(i + 77)) * k);
                capsule(p, (x, y), (x - l * 0.22, y + l), 0.7 * k, (200, 214, 240), 74);
            }
        }
        Some(WeatherIcon::Snow) => {
            for i in 0..210u32 {
                let y = noise(i * 2 + 6) * h;
                let a = (90.0 + 110.0 * noise(i + 13)) * if y < 300.0 * k { 0.38 } else { 1.0 };
                circle(p, noise(i * 2 + 5) * w, y, (1.2 + 2.0 * noise(i + 77)) * k, WHITE, a as u8);
            }
        }
        Some(WeatherIcon::Fog) => {
            for y in (h * 0.45) as i32..h as i32 {
                let t = (y as f32 / h - 0.45) / 0.55;
                p.layer.span_over(y, 0, w as i32, lerp_rgb((206, 212, 224), (60, 66, 84), night), (84.0 * t) as u8);
            }
        }
        _ => {}
    }
    // quieter behind the readings
    for y in 0..(h * 0.9) as i32 {
        let t = 1.0 - (y as f32 / (h * 0.9)).powi(3);
        p.layer.span_over(y, 0, w as i32, (4, 8, 24), (74.0 * t * (1.0 - night * 0.6)) as u8);
    }
}

/// Round glow fading to nothing at `r`.
fn glow(p: &mut Painter, cx: f32, cy: f32, r: f32, c: Rgb, strength: f32) {
    glow_flat(p, cx, cy, r, r, c, strength);
}

fn glow_flat(p: &mut Painter, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb, strength: f32) {
    for py in (cy - ry) as i32..(cy + ry) as i32 {
        for px in (cx - rx) as i32..(cx + rx) as i32 {
            let q = ((px as f32 + 0.5 - cx) / rx).powi(2) + ((py as f32 + 0.5 - cy) / ry).powi(2);
            if q < 1.0 {
                let f = (1.0 - q).powi(2);
                p.layer.over(px, py, c, (255.0 * strength * f) as u8);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(layout: Layout, p: &mut Painter, w: f32, h: f32, sc: &Scale, d: &Data, v: &Vm, hist: Hist, cover: Option<&Cover>) -> bool {
    match layout {
        Layout::Skyline => skyline(p, w, h, sc, d, v, hist, cover),
        Layout::Blocks => blocks(p, w, h, sc, d, v, hist, cover),
        Layout::Heat => heat(p, w, h, sc, d, v, hist, cover),
        Layout::Ticket => ticket(p, w, h, sc, d, v, hist, cover),
        _ => return false,
    }
    true
}
