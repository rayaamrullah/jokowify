use crate::app::SeedColor;
use crate::app::calculate;
use crate::app::calculate::SWAPS_PER_GENERATION_PER_PIXEL;
use crate::app::preset::UnprocessedPreset;

use std::error::Error;

use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::mpsc;

use super::ProgressMsg;

use super::GenerationSettings;

#[derive(Clone, Copy)]
pub struct PixelData {
    pub stroke_id: u32,
    pub last_edited: u32,
}
impl PixelData {
    pub(crate) fn init_canvas(frame_count: u32) -> Vec<PixelData> {
        vec![
            PixelData {
                stroke_id: 0,
                last_edited: frame_count
            };
            DRAWING_CANVAS_SIZE * DRAWING_CANVAS_SIZE
        ]
    }
}

pub const DRAWING_CANVAS_SIZE: usize = 128;

use super::heuristic;

#[derive(Clone, Copy)]
pub(crate) struct DrawingPixel {
    pub(crate) src_x: u16,
    pub(crate) src_y: u16,
    pub(crate) h: i64, // current heuristic value
}

impl DrawingPixel {
    pub(crate) fn new(src_x: u16, src_y: u16, h: i64) -> Self {
        Self { src_x, src_y, h }
    }

    pub(crate) fn update_heuristic(&mut self, new_h: i64) {
        self.h = new_h;
    }

    #[inline(always)]
    pub(crate) fn calc_drawing_heuristic(
        &self,
        target_pos: (u16, u16),
        target_col: (u8, u8, u8),
        weight: i64,
        colors: &[SeedColor],
        proximity_importance: i64,
    ) -> i64 {
        heuristic(
            (self.src_x, self.src_y),
            target_pos,
            {
                let rgba =
                    colors[self.src_y as usize * DRAWING_CANVAS_SIZE + self.src_x as usize].rgba;
                (
                    (rgba[0] * 256.0) as u8,
                    (rgba[1] * 256.0) as u8,
                    (rgba[2] * 256.0) as u8,
                )
            },
            target_col,
            weight,
            proximity_importance,
        )
    }
}

pub(crate) const STROKE_REWARD: i64 = -10000000000;

pub(crate) fn stroke_reward(
    newpos: usize,
    oldpos: usize,
    pixel_data: &[PixelData],
    pixels: &[DrawingPixel],
    frame_count: u32,
) -> i64 {
    let x = (newpos % DRAWING_CANVAS_SIZE) as u16;
    let y = (newpos / DRAWING_CANVAS_SIZE) as u16;
    // look at 8-connected neighbors
    // if any has the same stroke_id, return true
    let data = pixel_data
        [pixels[oldpos].src_x as usize + pixels[oldpos].src_y as usize * DRAWING_CANVAS_SIZE];
    let stroke_id = data.stroke_id;
    let _age = frame_count - data.last_edited;

    for (dx, dy) in [
        //(-1, -1),
        (0, -1),
        //(1, -1),
        (-1, 0),
        (1, 0),
        //(-1, 1),
        (0, 1),
        //(1, 1),
    ] {
        let nx = x as i16 + dx;
        let ny = y as i16 + dy;
        if nx < 0 || nx >= DRAWING_CANVAS_SIZE as i16 || ny < 0 || ny >= DRAWING_CANVAS_SIZE as i16
        {
            continue;
        }
        let npos = ny as usize * DRAWING_CANVAS_SIZE + nx as usize;
        if pixel_data
            [pixels[npos].src_x as usize + pixels[npos].src_y as usize * DRAWING_CANVAS_SIZE]
            .stroke_id
            == stroke_id
        {
            return STROKE_REWARD;
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
pub fn drawing_process_genetic(
    source: UnprocessedPreset,
    settings: GenerationSettings,
    tx: mpsc::SyncSender<ProgressMsg>,
    colors: Arc<std::sync::RwLock<Vec<SeedColor>>>,
    pixel_data: Arc<std::sync::RwLock<Vec<PixelData>>>,
    frame_count: u32,
    my_id: u32,
    current_id: Arc<AtomicU32>,
) -> Result<(), Box<dyn Error>> {
    let source_img =
        image::ImageBuffer::from_raw(source.width, source.height, source.source_img.clone())
            .unwrap();
    let (source_pixels, target_pixels, weights) =
        calculate::util::get_images(source_img, &settings)?;

    let mut pixels = {
        let read_colors: Vec<SeedColor> = colors.read().unwrap().clone();
        //let read_pixel_data: Vec<PixelData> = pixel_data.read().unwrap().clone();

        source_pixels
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let x = (i as u32 % settings.sidelen) as u16;
                let y = (i as u32 / settings.sidelen) as u16;
                let mut p = DrawingPixel::new(x, y, 0);
                let h = p.calc_drawing_heuristic(
                    (x, y),
                    target_pixels[i],
                    weights[i],
                    &read_colors,
                    settings.proximity_importance,
                    // &read_pixel_data,
                ) + STROKE_REWARD;
                p.update_heuristic(h);
                p
            })
            .collect::<Vec<_>>()
    };

    let mut rng = frand::Rand::with_seed(12345);
    fn max_dist(age: u32) -> u32 {
        (((DRAWING_CANVAS_SIZE / 4) as f32) * (0.99f32).powi(age as i32 / 30)).round() as u32
    }

    // Painted cells may only shuffle a little: otherwise a stroke near the border
    // drifts inward until it matches the target photo.
    const PAINTED_MAX_DIST: u32 = 3;
    let allowed = |pd: &PixelData| -> u32 {
        if pd.stroke_id > 0 {
            PAINTED_MAX_DIST
        } else {
            max_dist(frame_count.saturating_sub(pd.last_edited))
        }
    };

    let swaps_per_generation = SWAPS_PER_GENERATION_PER_PIXEL * pixels.len();

    loop {
        let colors: Vec<SeedColor> = {
            let r = colors.read().unwrap();
            r.clone()
        };
        let pixel_data = {
            let r = pixel_data.read().unwrap();
            r.clone()
        };
        let mut swaps_made = 0;

        for _ in 0..swaps_per_generation {
            let apos = rng.gen_range(0..pixels.len() as u64) as usize;
            let ax = apos as u16 % settings.sidelen as u16;
            let ay = apos as u16 / settings.sidelen as u16;

            //let stroke_id = pixel_data[apos].stroke_id as usize;
            let max_dist_a = allowed(&pixel_data[apos]);

            let bx = (ax as i16 + rng.gen_range(-(max_dist_a as i16)..(max_dist_a as i16 + 1)))
                .clamp(0, settings.sidelen as i16 - 1) as u16;
            let by = (ay as i16 + rng.gen_range(-(max_dist_a as i16)..(max_dist_a as i16 + 1)))
                .clamp(0, settings.sidelen as i16 - 1) as u16;
            let bpos = by as usize * settings.sidelen as usize + bx as usize;

            let max_dist_b = allowed(&pixel_data[bpos]);
            if (bx as i32 - ax as i32).abs() > max_dist_b as i32
                || (by as i32 - ay as i32).abs() > max_dist_b as i32
            {
                continue;
            }

            let t_a = target_pixels[apos];
            let t_b = target_pixels[bpos];

            let a_on_b_h = pixels[apos].calc_drawing_heuristic(
                (bx, by),
                t_b,
                weights[bpos],
                &colors,
                settings.proximity_importance,
            ) + stroke_reward(bpos, apos, &pixel_data, &pixels, frame_count);

            let b_on_a_h = pixels[bpos].calc_drawing_heuristic(
                (ax, ay),
                t_a,
                weights[apos],
                &colors,
                settings.proximity_importance,
            ) + stroke_reward(apos, bpos, &pixel_data, &pixels, frame_count);

            let improvement_a = pixels[apos].h - b_on_a_h;
            let improvement_b = pixels[bpos].h - a_on_b_h;
            if improvement_a + improvement_b > 0 {
                // swap
                pixels.swap(apos, bpos);
                pixels[apos].update_heuristic(b_on_a_h);
                pixels[bpos].update_heuristic(a_on_b_h);
                swaps_made += 1;
            }
        }

        //println!("swaps made: {}", swaps_made);

        // let img = make_new_img(&source_pixels, &assignments, target.width());
        // if swaps_made < 10 || cancelled.load(std::sync::atomic::Ordering::Relaxed) {
        //     let dir_name = save_result(target, base_name, source, assignments, img)?;
        //     tx.send(ProgressMsg::Done(PathBuf::from(format!(
        //         "./presets/{}",
        //         dir_name
        //     ))))?;
        //     return Ok(());
        // }
        // tx.send(ProgressMsg::UpdatePreview(img))?;
        if swaps_made > 0 {
            let assignments = pixels
                .iter()
                .map(|p| p.src_y as usize * settings.sidelen as usize + p.src_x as usize)
                .collect::<Vec<_>>();
            tx.send(ProgressMsg::UpdateAssignments(assignments))?;
        }
        if my_id != current_id.load(std::sync::atomic::Ordering::Relaxed) {
            tx.send(ProgressMsg::Cancelled).unwrap();
            return Ok(());
        }

        //max_dist = (max_dist as f32 * 0.99).max(4.0) as u32;
    }
}

/// Incremental version of the refinement loop, for platforms without threads.
///
/// `drawing_process_genetic` runs a whole generation per iteration (128 swaps per
/// pixel), which is far too much for one browser frame. This keeps the same state
/// across calls and does a fixed number of swap attempts per `step`, so the caller
/// can spend a few milliseconds per frame and still get continuous motion.
pub struct DrawRefiner {
    pixels: Vec<DrawingPixel>,
    target_pixels: Vec<(u8, u8, u8)>,
    weights: Vec<i64>,
    rng: frand::Rand,
    sidelen: u32,
    proximity_importance: i64,
    /// Batches left before going quiet. Hill climbing on this objective cycles
    /// instead of converging, so refinement is bounded: it runs after a stroke,
    /// then stops.
    batches_left: u32,
}

impl DrawRefiner {
    pub fn new(
        source: UnprocessedPreset,
        settings: GenerationSettings,
        colors: &[SeedColor],
    ) -> Result<Self, Box<dyn Error>> {
        let source_img =
            image::ImageBuffer::from_raw(source.width, source.height, source.source_img.clone())
                .unwrap();
        let (source_pixels, target_pixels, weights) =
            calculate::util::get_images(source_img, &settings)?;

        let pixels = source_pixels
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let x = (i as u32 % settings.sidelen) as u16;
                let y = (i as u32 / settings.sidelen) as u16;
                let mut p = DrawingPixel::new(x, y, 0);
                let h = p.calc_drawing_heuristic(
                    (x, y),
                    target_pixels[i],
                    weights[i],
                    colors,
                    settings.proximity_importance,
                ) + STROKE_REWARD;
                p.update_heuristic(h);
                p
            })
            .collect::<Vec<_>>();

        Ok(Self {
            pixels,
            target_pixels,
            weights,
            rng: frand::Rand::with_seed(12345),
            sidelen: settings.sidelen,
            proximity_importance: settings.proximity_importance,
            batches_left: 0,
        })
    }

    /// Recompute every cached heuristic. Coloring a cell invalidates the score of
    /// the cell that sits there, and comparing stale scores to fresh ones makes the
    /// refiner accept swaps that are actually worse (visible as random thrashing).
    pub fn refresh(&mut self, colors: &[SeedColor], pixel_data: &[PixelData]) {
        let sidelen = self.sidelen;
        for apos in 0..self.pixels.len() {
            let x = (apos as u32 % sidelen) as u16;
            let y = (apos as u32 / sidelen) as u16;
            let h = self.pixels[apos].calc_drawing_heuristic(
                (x, y),
                self.target_pixels[apos],
                self.weights[apos],
                colors,
                self.proximity_importance,
            ) + stroke_reward(apos, apos, pixel_data, &self.pixels, 0);
            self.pixels[apos].update_heuristic(h);
        }
    }

    pub fn assignments(&self) -> Vec<usize> {
        self.pixels
            .iter()
            .map(|p| p.src_y as usize * self.sidelen as usize + p.src_x as usize)
            .collect()
    }

    /// Allow `batches` more refinement batches (called after a stroke).
    pub fn kick(&mut self, batches: u32) {
        self.batches_left = self.batches_left.saturating_add(batches);
    }

    /// Returns fresh assignments when anything moved.
    pub fn step(
        &mut self,
        budget: usize,
        colors: &[SeedColor],
        pixel_data: &[PixelData],
        frame_count: u32,
    ) -> Option<Vec<usize>> {
        fn max_dist(age: u32) -> u32 {
            (((DRAWING_CANVAS_SIZE / 4) as f32) * (0.99f32).powi(age as i32 / 30)).round() as u32
        }

        // Painted cells may only shuffle a little: without this a stroke near the
        // border drifts inward until it matches the target photo.
        const PAINTED_MAX_DIST: u32 = 3;
        let allowed = |pd: &PixelData| -> u32 {
            if pd.stroke_id > 0 {
                PAINTED_MAX_DIST
            } else {
                max_dist(frame_count.saturating_sub(pd.last_edited))
            }
        };

        if self.batches_left == 0 {
            return None;
        }
        self.batches_left -= 1;

        let sidelen = self.sidelen;
        let mut swaps_made = 0usize;

        for _ in 0..budget {
            let apos = self.rng.gen_range(0..self.pixels.len() as u64) as usize;
            let ax = apos as u16 % sidelen as u16;
            let ay = apos as u16 / sidelen as u16;

            let max_dist_a = allowed(&pixel_data[apos]);
            let bx = (ax as i16 + self.rng.gen_range(-(max_dist_a as i16)..(max_dist_a as i16 + 1)))
                .clamp(0, sidelen as i16 - 1) as u16;
            let by = (ay as i16 + self.rng.gen_range(-(max_dist_a as i16)..(max_dist_a as i16 + 1)))
                .clamp(0, sidelen as i16 - 1) as u16;
            let bpos = by as usize * sidelen as usize + bx as usize;

            let max_dist_b = allowed(&pixel_data[bpos]);
            if (bx as i32 - ax as i32).abs() > max_dist_b as i32
                || (by as i32 - ay as i32).abs() > max_dist_b as i32
            {
                continue;
            }

            let t_a = self.target_pixels[apos];
            let t_b = self.target_pixels[bpos];

            let a_on_b_h = self.pixels[apos].calc_drawing_heuristic(
                (bx, by),
                t_b,
                self.weights[bpos],
                colors,
                self.proximity_importance,
            ) + stroke_reward(bpos, apos, pixel_data, &self.pixels, frame_count);

            let b_on_a_h = self.pixels[bpos].calc_drawing_heuristic(
                (ax, ay),
                t_a,
                self.weights[apos],
                colors,
                self.proximity_importance,
            ) + stroke_reward(apos, bpos, pixel_data, &self.pixels, frame_count);

            // Score where the two pixels sit *right now*, freshly. Using the cached
            // `h` from an earlier colour snapshot makes good swaps look bad and vice
            // versa, which is what turned the canvas into permanent noise.
            let h_a_now = self.pixels[apos].calc_drawing_heuristic(
                (ax, ay),
                t_a,
                self.weights[apos],
                colors,
                self.proximity_importance,
            ) + stroke_reward(apos, apos, pixel_data, &self.pixels, frame_count);
            let h_b_now = self.pixels[bpos].calc_drawing_heuristic(
                (bx, by),
                t_b,
                self.weights[bpos],
                colors,
                self.proximity_importance,
            ) + stroke_reward(bpos, bpos, pixel_data, &self.pixels, frame_count);

            if (h_a_now - a_on_b_h) + (h_b_now - b_on_a_h) > 0 {
                self.pixels.swap(apos, bpos);
                self.pixels[apos].update_heuristic(a_on_b_h);
                self.pixels[bpos].update_heuristic(h_b_now);
                swaps_made += 1;
            }
        }

        if swaps_made > 0 {
            Some(self.assignments())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod refiner_tests {
    use super::*;

    #[test]
    fn refiner_stops_after_its_budget() {
        let n = DRAWING_CANVAS_SIZE;
        let img = vec![255u8; n * n * 3];
        let source = UnprocessedPreset {
            name: "t".into(),
            width: n as u32,
            height: n as u32,
            source_img: img,
        };
        let settings = GenerationSettings::default(uuid::Uuid::new_v4(), "t".into());
        let colors = vec![SeedColor::from_rgba([0.2, 0.4, 0.9, 1.0]); n * n];
        let pixel_data = PixelData::init_canvas(0);

        let mut refiner = DrawRefiner::new(source, settings, &colors).unwrap();
        refiner.kick(10);
        let mut ran = 0;
        for _ in 0..100 {
            if refiner.batches_left == 0 {
                break;
            }
            refiner.step(20_000, &colors, &pixel_data, 0);
            ran += 1;
        }
        assert_eq!(ran, 10, "expected exactly the requested batches");
        assert!(refiner.step(20_000, &colors, &pixel_data, 0).is_none());
    }

    #[test]
    fn refiner_moves_cells_towards_the_drawing() {
        let n = DRAWING_CANVAS_SIZE;
        // Blank white canvas, with a black square painted in the middle.
        let mut img = vec![255u8; n * n * 3];
        for y in 40..88 {
            for x in 40..88 {
                let i = (y * n + x) * 3;
                img[i] = 0;
                img[i + 1] = 0;
                img[i + 2] = 0;
            }
        }
        let source = UnprocessedPreset {
            name: "test".into(),
            width: n as u32,
            height: n as u32,
            source_img: img,
        };
        let settings = GenerationSettings::default(uuid::Uuid::new_v4(), "test".into());
        // A drawing: white canvas with a black square painted on it.
        let mut colors = vec![SeedColor::from_rgba([1.0, 1.0, 1.0, 1.0]); n * n];
        for y in 40..88 {
            for x in 20..60 {
                colors[y * n + x] = SeedColor::from_rgba([0.0, 0.0, 0.0, 1.0]);
            }
        }
        let pixel_data = PixelData::init_canvas(0);

        let mut refiner = DrawRefiner::new(source, settings, &colors).unwrap();
        refiner.kick(200);
        let before = refiner.assignments();
        let mut changed = false;
        for _ in 0..200 {
            if refiner.step(30_000, &colors, &pixel_data, 0).is_some() {
                changed = true;
            }
        }
        let after = refiner.assignments();
        assert!(changed, "refiner never produced new assignments");
        assert_ne!(before, after, "assignments did not change");
    }
}
