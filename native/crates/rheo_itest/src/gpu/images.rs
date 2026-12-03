//! Image tests: a fixed scene at a fixed time, captured and compared with a stored image.
//! The tests are the smoke scene and every example scene (TQ-22), found in `examples/`.
//!
//! Each test renders its scene into its own `SubViewport` of a fixed size, waits a fixed number
//! of frames, and compares the capture with `tests/gpu/reference/<test>.<backend>.png`.
//! There is exactly one reference per test and back end: `--bless` overwrites it in place.
//! A failed capture is written to the output folder as `<test>.<backend>.actual.png`,
//! overwritten on every run.

use godot::classes::image::Format;
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::{DirAccess, Image, Node, PackedScene, ProjectSettings, SubViewport};
use godot::obj::{NewAlloc, Singleton};
use godot::prelude::{GString, Gd, Vector2i};

use crate::gpu::report::TestResult;

/// One image test: its name and the scene it renders.
struct ImageTest {
    name: String,
    scene: String,
}

/// The image tests, in order: the smoke scene, then every example by number, named
/// `img_ex_<nnn>`.
fn tests() -> Vec<ImageTest> {
    let mut examples: Vec<(u32, String)> = Vec::new();
    for family in DirAccess::get_directories_at("res://examples")
        .as_slice()
        .iter()
        .map(GString::to_string)
    {
        // The family folders are the numbered ones.
        if family
            .split('_')
            .next()
            .is_none_or(|n| n.parse::<u32>().is_err())
        {
            continue;
        }
        let folder = format!("res://examples/{family}");
        for file in DirAccess::get_files_at(&folder)
            .as_slice()
            .iter()
            .map(GString::to_string)
        {
            if let Some(number) = example_number(&file) {
                examples.push((number, format!("{folder}/{file}")));
            }
        }
    }
    examples.sort_unstable();
    let smoke = ImageTest {
        name: "img_smoke".to_owned(),
        scene: "res://tests/gpu/images/img_smoke.tscn".to_owned(),
    };
    std::iter::once(smoke)
        .chain(examples.into_iter().map(|(number, scene)| ImageTest {
            name: format!("img_ex_{number}"),
            scene,
        }))
        .collect()
}

/// The number in an example scene's file name `ex_nnn_<slug>.tscn`.
fn example_number(file: &str) -> Option<u32> {
    let rest = file.strip_prefix("ex_")?.strip_suffix(".tscn")?;
    rest.split_once('_')?.0.parse().ok()
}

/// Capture size: small enough for software rasterising, large enough to see a regression.
const SIZE: Vector2i = Vector2i::new(320, 180);

/// Frames rendered before the capture. `gpu-test` runs the image suite with `--fixed-fps 60`, so
/// every frame advances the scene by exactly 1/60 s and the capture is at the same scene time
/// on every machine. Nothing in a test scene may depend on wall time or `TIME` (E15).
const SETTLE_FRAMES: u32 = 12;

/// Tolerance of one back end.
#[derive(Clone, Copy)]
pub struct Tolerance {
    /// Largest allowed mean absolute channel difference, in 0..255 units.
    pub mean: f64,
    /// Largest allowed fraction of pixels whose largest channel difference exceeds 8.
    pub over_8: f64,
}

/// The stated tolerance, the same on every back end. Each back end compares against its own
/// reference, so software rasterising needs no looser limit: the first CI run on GitHub's
/// lavapipe (run 47165304899, 2026-12-03) measured a mean difference of 0.000 and 0% of pixels
/// over 8 against references made on the Mac's emulated lavapipe. A looser 1% limit would have
/// missed the planted 0.2 m box move (1.0174%).
pub fn tolerance(_backend: &str) -> Tolerance {
    Tolerance {
        mean: 0.5,
        over_8: 0.001,
    }
}

/// Runs the image tests one after another, one step per frame.
pub struct ImageRunner {
    backend: String,
    bless: bool,
    out_dir: String,
    tests: Vec<ImageTest>,
    index: usize,
    frame: u32,
    viewport: Option<Gd<SubViewport>>,
    results: Vec<TestResult>,
}

impl ImageRunner {
    /// A runner for `backend`, writing failed captures to `out_dir`.
    pub fn new(backend: String, bless: bool, out_dir: String) -> Self {
        Self {
            backend,
            bless,
            out_dir,
            tests: tests(),
            index: 0,
            frame: 0,
            viewport: None,
            results: Vec::new(),
        }
    }

    /// Advances by one frame. Returns the results once every test has run.
    pub fn step(&mut self, host: &mut Gd<Node>) -> Option<Vec<TestResult>> {
        let test = self.tests.get(self.index)?;
        match self.viewport.take() {
            None => match open(host, &test.scene) {
                Ok(viewport) => {
                    self.viewport = Some(viewport);
                    self.frame = 0;
                }
                Err(message) => {
                    let result = TestResult::fail("images", &test.name, message);
                    self.finish_one(result);
                }
            },
            Some(viewport) if self.frame < SETTLE_FRAMES => {
                self.frame += 1;
                self.viewport = Some(viewport);
            }
            Some(mut viewport) => {
                let result = self.capture_and_compare(test, &viewport);
                viewport.queue_free();
                self.finish_one(result);
            }
        }
        if self.index >= self.tests.len() {
            Some(std::mem::take(&mut self.results))
        } else {
            None
        }
    }

    fn finish_one(&mut self, result: TestResult) {
        self.results.push(result);
        self.index += 1;
    }

    fn capture_and_compare(&self, test: &ImageTest, viewport: &Gd<SubViewport>) -> TestResult {
        let Some(mut actual) = viewport.get_texture().and_then(|t| t.get_image()) else {
            return TestResult::fail("images", &test.name, "no image from the viewport".into());
        };
        actual.convert(Format::RGBA8);
        let file = format!("{}.{}.png", test.name, self.backend);
        let reference_path = ProjectSettings::singleton()
            .globalize_path(&format!("res://tests/gpu/reference/{file}"))
            .to_string();
        if self.bless {
            return match actual.save_png(&reference_path) {
                godot::global::Error::OK => TestResult::blessed(
                    "images",
                    &test.name,
                    format!("wrote {reference_path}; review it before committing"),
                ),
                e => TestResult::fail(
                    "images",
                    &test.name,
                    format!("cannot write {reference_path}: {e:?}"),
                ),
            };
        }
        let Some(mut reference) = Image::load_from_file(&reference_path) else {
            let hint = if is_lfs_pointer(&reference_path) {
                "it is a Git LFS pointer, not an image: run `git lfs pull` (and only if that \
                 brings no image, `cargo xtask gpu-test --bless` and review it)"
            } else {
                "run `cargo xtask gpu-test --bless` and review it"
            };
            return TestResult::fail(
                "images",
                &test.name,
                format!("cannot load the reference {reference_path}; {hint}"),
            );
        };
        reference.convert(Format::RGBA8);
        let tol = tolerance(&self.backend);
        let (mean, over_8) = match difference(&actual, &reference) {
            Ok(d) => d,
            Err(message) => return TestResult::fail("images", &test.name, message),
        };
        let detail = format!(
            "{file}: mean abs diff {mean:.3} (max {}), pixels over 8: {:.4}% (max {:.4}%)",
            tol.mean,
            over_8 * 100.0,
            tol.over_8 * 100.0
        );
        let mut result = if mean <= tol.mean && over_8 <= tol.over_8 {
            TestResult::pass("images", &test.name, detail)
        } else {
            let actual_path = format!("{}/{}.{}.actual.png", self.out_dir, test.name, self.backend);
            let saved = match actual.save_png(&actual_path) {
                godot::global::Error::OK => format!("capture: {actual_path}"),
                e => format!("the capture could not be written to {actual_path}: {e:?}"),
            };
            TestResult::fail("images", &test.name, format!("{detail}; {saved}"))
        };
        result.number("mean_abs_diff", mean);
        result.number("fraction_over_8", over_8);
        result.number("tolerance_mean", tol.mean);
        result.number("tolerance_over_8", tol.over_8);
        result
    }
}

/// Whether `path` is a Git LFS pointer file (the image was never pulled).
fn is_lfs_pointer(path: &str) -> bool {
    std::fs::read(path).is_ok_and(|bytes| bytes.starts_with(b"version https://git-lfs"))
}

/// Opens `scene` in a new fixed-size `SubViewport` with its own 3D world under `host`.
fn open(host: &mut Gd<Node>, scene: &str) -> Result<Gd<SubViewport>, String> {
    let packed = godot::tools::try_load::<PackedScene>(scene)
        .map_err(|e| format!("cannot load {scene}: {e}"))?;
    let instance = packed
        .instantiate()
        .ok_or_else(|| format!("cannot instantiate {scene}"))?;
    let mut viewport = SubViewport::new_alloc();
    viewport.set_size(SIZE);
    viewport.set_update_mode(UpdateMode::ALWAYS);
    viewport.set_use_own_world_3d(true);
    viewport.add_child(&instance);
    host.add_child(&viewport);
    Ok(viewport)
}

/// Mean absolute channel difference (RGB, 0..255) and the fraction of pixels whose largest
/// channel difference exceeds 8.
fn difference(a: &Gd<Image>, b: &Gd<Image>) -> Result<(f64, f64), String> {
    if a.get_size() != b.get_size() {
        return Err(format!(
            "size {:?} differs from the reference {:?}",
            a.get_size(),
            b.get_size()
        ));
    }
    let (da, db) = (a.get_data(), b.get_data());
    Ok(compare_rgba(da.as_slice(), db.as_slice()))
}

/// The comparison on raw RGBA8 bytes; alpha is ignored.
pub fn compare_rgba(a: &[u8], b: &[u8]) -> (f64, f64) {
    let mut sum = 0_u64;
    let mut over = 0_u64;
    let mut pixels = 0_u64;
    for (pa, pb) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        let mut worst = 0_u8;
        for (ca, cb) in pa.iter().zip(pb).take(3) {
            let d = ca.abs_diff(*cb);
            sum += u64::from(d);
            worst = worst.max(d);
        }
        if worst > 8 {
            over += 1;
        }
        pixels += 1;
    }
    if pixels == 0 {
        return (f64::INFINITY, 1.0);
    }
    (ratio(sum, pixels * 3), ratio(over, pixels))
}

#[expect(
    clippy::cast_precision_loss,
    reason = "counts of pixels stay far below 2^52"
)]
fn ratio(a: u64, b: u64) -> f64 {
    a as f64 / b as f64
}

#[cfg(test)]
mod tests {
    use super::{compare_rgba, example_number};

    #[test]
    fn example_scenes_are_recognised() {
        assert_eq!(example_number("ex_101_day.tscn"), Some(101));
        assert_eq!(example_number("ex_1001_draw.tscn"), Some(1001));
        assert_eq!(example_number("ex_101_day.tscn.uid"), None);
        assert_eq!(example_number("helper.tscn"), None);
    }

    #[test]
    fn identical_images_have_no_difference() {
        let a = [10, 20, 30, 255, 40, 50, 60, 255];
        assert_eq!(compare_rgba(&a, &a), (0.0, 0.0));
    }

    #[test]
    fn one_bad_pixel_counts() {
        let a = [0, 0, 0, 255, 0, 0, 0, 255];
        let b = [0, 0, 30, 0, 0, 0, 0, 255];
        let (mean, over) = compare_rgba(&a, &b);
        assert!((mean - 5.0).abs() < 1e-9);
        assert!((over - 0.5).abs() < 1e-9);
    }
}
