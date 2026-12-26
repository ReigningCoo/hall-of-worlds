//! Writes the game's real gates, runes and planets out for Blender.
#![allow(dead_code)]
// The client's own colours for planets, from its source.
#[path = "../../../../crates/client/src/surface_style/mod.rs"]
mod style;
use serde_json::json;
use shared::celestial::Celestial;
use shared::climate::Climate;
use shared::hall::*;
use shared::surface::Surface;
use shared::vegetation::Vegetation;
use shared::world::WorldParams;
use style::{SurfaceKind, SurfaceStyle};

struct Planet { p: WorldParams, s: Surface, c: Climate, v: Vegetation }
impl Planet {
    fn of(place: GatePlace) -> Self {
        let p = WorldParams::from_seed(place.address().world().terrain());
        Self { s: Surface::new(&p), c: Climate::new(&p), v: Vegetation::new(&p), p }
    }
    /// As View Planet colours it: colour and metres above the sea.
    fn at(&self, st: &SurfaceStyle, x: i64, y: i64, broad: bool) -> ([u8; 3], u16) {
        let mut sample = self.s.sample(x, y);
        if broad { sample.height = self.s.broad_height(x, y); sample.jitter = 0.0; }
        let w = self.p.sea_level;
        let cl = self.c.sample(x, y, sample.height);
        let c = st.ground_colour(sample, cl, w, self.s.floor());
        let mut k = 1.0;
        if st.kind(sample, cl, w) == SurfaceKind::Land {
            k -= 0.3 * self.v.cover(x, y, sample.height, cl).trees.clamp(0.0, 1.0);
        }
        let sea = sample.height <= w;
        let m = if sea { 0 } else { self.s.metres(sample.height).clamp(1, 12000) as u16 };
        ([0, 1, 2].map(|i| (c[i] as f32 * k) as u8), m)
    }
    fn map(&self, wide: u32) -> (image::RgbImage, image::ImageBuffer<image::Luma<u16>, Vec<u16>>) {
        let high = wide / 2;
        let round = self.s.width();
        let broad = round >= 1024 * 4;
        let threads = 10;
        let rows: Vec<Vec<(u32, Vec<([u8; 3], u16)>)>> = std::thread::scope(|t| {
            let hs: Vec<_> = (0..threads).map(|n| t.spawn(move || {
                let st = SurfaceStyle::default();
                (n..high).step_by(threads as usize).map(|r| (r, (0..wide).map(|c| {
                    let x = ((c as f64 + 0.5) / wide as f64 * round as f64) as i64;
                    let y = (((r as f64 + 0.5) / high as f64 - 0.5) * round as f64 / 2.0) as i64;
                    self.at(&st, x, y, broad)
                }).collect())).collect()
            })).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut col = image::RgbImage::new(wide, high);
        let mut hgt = image::ImageBuffer::new(wide, high);
        for (r, row) in rows.into_iter().flatten() {
            for (c, (rgb, m)) in row.into_iter().enumerate() {
                col.put_pixel(c as u32, r, image::Rgb(rgb));
                hgt.put_pixel(c as u32, r, image::Luma([m]));
            }
        }
        (col, hgt)
    }
}

fn about(place: GatePlace) -> serde_json::Value {
    let world = place.address().world();
    let p = WorldParams::from_seed(world.terrain());
    let sky = Celestial::from_seed(world.terrain());
    json!({
        "number": place.number(), "design": format!("{:?}", place.design()),
        "code": place.code().0, "runes": place.code().to_string(),
        "generator": format!("{:?}", p.generator), "width": Surface::new(&p).width(),
        "suns": sky.sun_count(), "moons": sky.moon_count(),
        "bodies": format!("{:?}", sky.bodies()),
    })
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = &a[1];
    let numbers: Vec<u32> = a[2..].iter().map(|n| n.parse().unwrap()).collect();
    match a[0].as_str() {
        // sheet <out> <count>: thumbnails of planets behind gates picked by hash.
        "sheet" => {
            let mut all = Vec::new();
            let (tw, th, across) = (256u32, 128u32, 8u32);
            let mut sheet = image::RgbImage::new(tw * across, th * numbers[0].div_ceil(across));
            for i in 0..numbers[0] {
                let place = GatePlace::from_number(i.wrapping_mul(2654435761).wrapping_add(97));
                let (col, _) = Planet::of(place).map(tw);
                image::imageops::replace(&mut sheet, &col, ((i % across) * tw) as i64, ((i / across) * th) as i64);
                all.push(about(place));
            }
            sheet.save(format!("{out}/sheet.png")).unwrap();
            std::fs::write(format!("{out}/sheet.json"), serde_json::to_string_pretty(&all).unwrap()).unwrap();
        }
        // maps <out> <width> <gate numbers>
        "maps" => for &n in &numbers[1..] {
            let (col, hgt) = Planet::of(GatePlace::from_number(n)).map(numbers[0]);
            col.save(format!("{out}/{n}-colour.png")).unwrap();
            hgt.save(format!("{out}/{n}-height.png")).unwrap();
        },
        // gates <out> <gate numbers>: their designs, codes and every rune's strokes.
        "gates" => {
            let v = json!({
                "gates": numbers.iter().map(|&n| about(GatePlace::from_number(n))).collect::<Vec<_>>(),
                "glyph": [GLYPH_WIDTH, GLYPH_HEIGHT],
                "strokes": RUNE_STROKES.iter().map(|s| s.to_vec()).collect::<Vec<_>>(),
                "separator": SEPARATOR_STROKES.to_vec(),
                "names": RUNES.iter().map(|c| c.to_string()).collect::<Vec<_>>(),
            });
            std::fs::write(format!("{out}/gates.json"), serde_json::to_string(&v).unwrap()).unwrap();
        }
        _ => panic!("sheet, maps or gates"),
    }
}
