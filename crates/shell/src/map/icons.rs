//! A map's picture icons, cut from their sheets once per copy of the map, and My icons' pictures; the boards showing
//! that copy share them.

use std::{
    collections::hash_map::Entry,
    path::{Path, PathBuf},
    rc::Rc,
};

use anyhow::{Context as _, Result};
use blocking::unblock;
use client::{Registry, map, media};
use gpui_kit::{Context, Task};
use image::{RgbaImage, imageops};
use model::{Icon, Map};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use rustc_hash::FxHashMap as HashMap;

use crate::ui::art::{self, Router};

// A sheet is decoded whole: a larger one is refused.
const SHEET: u32 = 4096;
// An uploaded PNG at most this many pixels across.
const UPLOAD: u32 = 2048;
// Icons are drawn small: one is kept at most this many pixels across.
const KEPT: u32 = 64;

/// A group, by category and group index, and its cell of a sheet.
type Cells = Vec<((usize, usize), Option<[u32; 4]>)>;

pub struct Icons {
    cut: HashMap<(usize, usize), RgbaImage>,
    /// My icons by their file's name; `None`: on their way, or unusable.
    mine: HashMap<Rc<str>, Option<RgbaImage>>,
    // Dropped with the last copy that holds these icons: no sheet is fetched for a map no board shows.
    _cut: Task<()>,
    _loads: Vec<Task<()>>,
}

impl Icons {
    /// Starts cutting `map`'s picture icons from the sheets in `cache`; notifies as each sheet's are in.
    pub fn new(map: &Map, cache: PathBuf, cx: &mut Context<Self>) -> Self {
        let mut sheets: HashMap<String, Cells> = HashMap::default();
        for (category, groups) in map.categories.iter().enumerate() {
            for (group, at) in groups.groups.iter().enumerate() {
                if let Some(Icon::Image { url, cell }) = &at.icon {
                    sheets.entry(url.clone()).or_default().push(((category, group), *cell));
                }
            }
        }
        let registry = Router::registry(cx);
        let task = cx.spawn(async move |icons, cx| {
            for (url, cells) in sheets {
                let (cache, registry) = (cache.clone(), registry.clone());
                let cut = unblock(move || cut(&cache, &url, cells, &registry)).await;
                let added = icons.update(cx, |icons, cx| {
                    icons.cut.extend(cut);
                    cx.notify();
                });
                if added.is_err() {
                    return;
                }
            }
        });
        Self { cut: HashMap::default(), mine: HashMap::default(), _cut: task, _loads: Vec::new() }
    }

    pub fn get(&self, group: (usize, usize)) -> Option<&RgbaImage> {
        self.cut.get(&group)
    }

    pub fn mine(&self, name: &str) -> Option<&RgbaImage> {
        self.mine.get(name)?.as_ref()
    }

    /// Loads My icons `names` not asked for yet from `dir`, off the UI thread; notifies once they are in.
    pub fn want(&mut self, dir: &Path, names: impl IntoIterator<Item = Rc<str>>, cx: &mut Context<Self>) {
        let mut wanted = Vec::new();
        for name in names {
            if let Entry::Vacant(entry) = self.mine.entry(name) {
                wanted.push(entry.key().to_string());
                entry.insert(None);
            }
        }
        if wanted.is_empty() {
            return;
        }
        let dir = dir.to_owned();
        let load = move || -> Vec<(String, RgbaImage)> {
            let read = |name: &str| decode(&map::media::read(&dir, name)?);
            wanted
                .into_iter()
                .filter_map(|name| Some((read(&name).map_err(|e| log::warn!("icon {name}: {e:#}")).ok()?, name)))
                .map(|(icon, name)| (name, icon))
                .collect()
        };
        self._loads.push(cx.spawn(async move |icons, cx| {
            let loaded = unblock(load).await;
            icons
                .update(cx, |icons, cx| {
                    icons.mine.extend(loaded.into_iter().map(|(name, icon)| (name.into(), Some(icon))));
                    cx.notify();
                })
                .ok();
        }));
    }

    /// An icon just uploaded, decoded already.
    pub fn insert(&mut self, name: Rc<str>, icon: RgbaImage, cx: &mut Context<Self>) {
        self.mine.insert(name, Some(icon));
        cx.notify();
    }
}

/// An icon file's picture at most `KEPT` across: a PNG decoded, else an SVG drawn. Blocking.
pub fn decode(bytes: &[u8]) -> Result<RgbaImage> {
    if image::guess_format(bytes).is_ok() {
        return Ok(small(art::picture(bytes, UPLOAD)?.into_rgba8()));
    }
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default())?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let scale = KEPT as f32 / width.max(height);
    let side = |length: f32| ((length * scale).round() as u32).max(1);
    let mut pixmap = Pixmap::new(side(width), side(height)).context("an SVG of no size")?;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let texels = (pixmap.pixels().iter())
        .flat_map(|texel| {
            let texel = texel.demultiply();
            [texel.red(), texel.green(), texel.blue(), texel.alpha()]
        })
        .collect();
    RgbaImage::from_raw(pixmap.width(), pixmap.height(), texels).context("an SVG drawn to no picture")
}

/// At most `KEPT` across.
fn small(icon: RgbaImage) -> RgbaImage {
    let (width, height) = icon.dimensions();
    let scale = f64::from(KEPT) / f64::from(width.max(height));
    let side = |length: u32| ((f64::from(length) * scale).round() as u32).max(1);
    if scale < 1. { imageops::resize(&icon, side(width), side(height), imageops::FilterType::Triangle) } else { icon }
}

/// `cells` of the sheet at `url` (blocking); a group whose sheet or cell is unusable keeps the default mark.
fn cut(cache: &Path, url: &str, cells: Cells, registry: &Registry) -> Vec<((usize, usize), RgbaImage)> {
    let sheet = match media::load(cache, url, registry).and_then(|bytes| art::picture(&bytes, SHEET)) {
        Ok(sheet) => sheet.into_rgba8(),
        Err(e) => {
            log::debug!("icon sheet {url}: {e:#}");
            return Vec::new();
        }
    };
    let within = |start: u32, length: u32, end: u32| length > 0 && start.checked_add(length).is_some_and(|stop| stop <= end);
    let cut = |[left, top, width, height]: [u32; 4]| small(imageops::crop_imm(&sheet, left, top, width, height).to_image());
    cells
        .into_iter()
        .map(|(group, cell)| (group, cell.unwrap_or([0, 0, sheet.width(), sheet.height()])))
        .filter(|(_, [left, top, width, height])| within(*left, *width, sheet.width()) && within(*top, *height, sheet.height()))
        .map(|(group, cell)| (group, cut(cell)))
        .collect()
}

#[cfg(test)]
mod tests {
    use client::Registry;
    use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};

    #[test]
    fn an_svg_icon_is_drawn_whole_within_the_kept_size() {
        let svg = |width: u32, height: u32| {
            let rect = format!(r##"<rect width="{width}" height="{height}" fill="#ff0000" fill-opacity="0.5"/>"##);
            super::decode(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{rect}</svg>"#).as_bytes())
                .unwrap()
        };
        assert_eq!((svg(128, 1).dimensions(), svg(1, 128).dimensions()), ((64, 1), (1, 64)));
        let [red, green, _, alpha] = svg(32, 32).get_pixel(10, 10).0;
        assert!(red > 250 && green == 0 && (126..=129).contains(&alpha), "RGBA, its alpha undone");
    }

    #[test]
    fn icons_are_cut_from_their_sheet_and_kept_small() {
        let cache = std::env::temp_dir().join(format!("impulse-icons-{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        // A 200 x 100 sheet: red on the left half, blue on the right.
        let texels: Vec<u8> = (0..200 * 100).flat_map(|at| if at % 200 < 100 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }).collect();
        let mut png = Vec::new();
        PngEncoder::new(&mut png).write_image(&texels, 200, 100, ExtendedColorType::Rgba8).unwrap();
        let url = "https://cdn/sheet.png";
        std::fs::write(client::media::file(&cache, url), png).unwrap();
        // Empty: the server lacks it, so nothing is downloaded.
        std::fs::write(client::media::file(&cache, "https://cdn/gone.png"), []).unwrap();
        let cells = vec![((0, 0), Some([100, 0, 100, 100])), ((0, 1), None), ((1, 0), Some([150, 0, 100, 100]))];
        let cut: Vec<_> = super::cut(&cache, url, cells, &Registry::default())
            .into_iter()
            .map(|(group, icon)| (group, icon.dimensions(), icon.get_pixel(10, 10).0))
            .collect();
        assert_eq!(cut, [((0, 0), (64, 64), [0, 0, 255, 255]), ((0, 1), (64, 32), [255, 0, 0, 255])], "a cell past the edge is left out");
        assert!(super::cut(&cache, "https://cdn/gone.png", vec![((1, 1), None)], &Registry::default()).is_empty(), "a sheet not there");
        let _ = std::fs::remove_dir_all(&cache);
    }
}
