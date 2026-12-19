# Changelog

## 1.1.0

### Added

- Added an opt-in `parallel` feature for large monochrome, RGB and CMYK
  halftones. The default build remains serial.
- Added tested examples showing how grid offsets, ordered map offsets and
  sampling affect output. All 1.0 methods remain available.

### Performance

- Accelerated dominant colour sampling, palette matching, source palette
  reduction and polygon selections. On the local 128×128 fixture, ordered
  dominant colour sampling with 4×4 cells fell from 967 µs to 111 µs.
- Reduced work on rectangular Riemersma traversals and reused repeating
  halftone tiles. Riemersma fell from 49.52 ms to 27.82 ms at 1024×1024.
- Reduced working memory for fully covered, default 1×1 diffusion.
  Floyd-Steinberg fell from 23.29 ms to 17.65 ms at 1024×1024.
- At 1024×1024, enabling `parallel` reduced CMYK rendering time from
  27.17 ms to 6.94 ms. Small monochrome renders took 17 to 18% longer
  with the feature enabled. Two serial cases, RGB and negative-phase
  monochrome, took about 3% longer in the final optimisation pass.

These local measurements compare individual optimisation passes. See
[benchmark results](BENCHMARKS.md) for fixtures and comparison methods.
The 1.1.0 implementation matched 1.0.0 byte for byte across all 314
benchmark cases and 690 additional renders.

## 1.0.0

### Added

- Added `SourceImage::from_rgba8` for validated in-memory RGBA8 sources.
- Added custom-mask selections through `Selection::Mask`.
- Added `PipelineStep::new` and public effect inspection through
  `PipelineStep::effect`.
- Added a focused eight-example suite covering first render, ordered dithering,
  diffusion, halftones, palettes, selections, pipelines, and algorithm
  comparison.
- Added a comprehensive Criterion benchmark suite with deterministic fixtures,
  HTML reports, multiple resolutions, and coverage of every effect and option
  family.
- Added Apache 2.0 licensing, a documented Rust 1.88 MSRV, expanded CI release
  gates, and a manual crates.io release procedure.

### Changed

- Organised effects into family-specific module paths such as
  `effects::dither::diffusion::ErrorDiffusion`; common imports remain available
  through `ditherlib::prelude`.
- Required `Effect` implementations to be `Send + Sync`, and allowed
  `Renderer::render` to accept trait objects through `&dyn Effect`.
- Renamed `Polygon::centered_square` to `Polygon::centred_square`.
- Reorganised the README around installation and common workflows, with
  versioned reproducible artwork and links to focused examples and benchmarks.

### Removed

- Removed the unused `DotShape`, `ChannelMode`, and `ColourChannel` aliases.

## 0.9.1

### Added

- Added Ostromoukhov variable-coefficient error diffusion with the published
  8-bit coefficient table, serpentine scanning, and width-bounded working
  memory.
- Added palette, logical-pixel, sampling, grid-offset, and polygon-selection
  support to adaptive diffusion.
- Added an adaptive and fixed-kernel diffusion comparison example.

## 0.9.0

### Added

- Added deterministic Riemersma error diffusion along a Hilbert curve with
  configurable history length and exponential decay.
- Added palette, logical-pixel, sampling, grid-offset, and polygon-selection
  support to Riemersma dithering.
- Added a Riemersma and serpentine error-diffusion comparison example.

## 0.8.2

### Added

- Added independent logical pixel width and height, signed grid offsets, and
  average, centre, darkest, lightest, and dominant-colour sampling to threshold,
  ordered, noise, and error-diffusion effects.
- Added a sampling and logical pixel-shape comparison example.

### Changed

- `with_pixel_size` now accepts width and height, and `pixel_size` returns both
  dimensions.

## 0.8.1

### Added

- Added deterministic palette derivation from every visible source colour or
  a limited set of frequency-weighted median-cut representatives.

## 0.8.0

### Added

- Added RGB, linear RGB, and Oklab palette matching.
- Added full-colour and luminance-only palette matching plus independent-channel
  and luminance-only error diffusion.
- Added a palette-matching comparison example.

## 0.7.1

### Added

- Added deterministic colour halftoning with independent RGB and CMYK channel
  screens.
- Added traditional and moiré-resistant CMYK angle presets plus per-channel
  angle and offset controls.
- Added a source, RGB, and CMYK colour-print comparison example.

## 0.7.0

### Added

- Added image-origin-anchored halftone screens with circle, square, diamond,
  ellipse, line, and cross shapes.
- Added cell width, cell height, angle, phase, and dot-scale controls.
- Added monochrome and custom-palette halftone output and a six-shape contact
  sheet example.

## 0.6.0

### Added

- Added deterministic white-noise and blue-noise threshold dithering with
  configurable seeds, strength, and logical pixel size.
- Added a built-in 16x16 blue-noise threshold map.
- Added a white-noise and blue-noise comparison example.

## 0.5.1

### Added

- Added clustered-dot, horizontal-line, vertical-line, diagonal-line,
  crosshatch, checkerboard, and 3x3 and 5x5 dispersed-dot threshold maps.
- Added a labelled pattern-sheet example covering every artistic map.

## 0.5.0

### Added

- Added validated custom rectangular threshold maps and Bayer 2x2, 4x4, and
  8x8 map constructors.
- Added ordered-dither strength, x/y offset, clockwise rotation, and horizontal
  and vertical mirroring.
- Added a comparison example for Bayer size, strength, and rotation.

### Changed

- `OrderedDither::new` now accepts a `ThresholdMap`; the superseded numeric
  Bayer matrix-size API has been removed.

## 0.4.3

### Added

- Added False Floyd-Steinberg, Fan, Shiau-Fan, Shiau-Fan 2,
  Stevenson-Arce, and Two-dimensional Knuth error-diffusion presets.
- Expanded the diffusion comparison to seven evenly divided images, giving
  every built-in preset half of a full-size input image.
- Documented the visual character of every built-in diffusion preset.

## 0.4.2

### Fixed

- Excluded image assets and test fixtures from the published crate package.

## 0.4.1

### Added

- Added rectangle, centred-square, and regular-polygon convenience constructors.
- Added an attributed sample image and README showcase.

## 0.4.0

### Added

- Added validated custom error-diffusion kernels with public taps, weights,
  offsets, and divisors.
- Added configurable diffusion strength from zero through double strength.
- Added optional per-channel error clamping.
- Added a two-image comparison example for diffusion strength and clamping.

### Changed

- `ErrorDiffusion::new` now accepts either a `DiffusionAlgorithm` preset or a
  custom `DiffusionKernel` and is no longer a `const` function.
- `ErrorDiffusion::algorithm` now returns `Option<DiffusionAlgorithm>` because
  custom kernels do not have a built-in preset name.
- Preset defaults retain their 0.3.1 rendered output and optimised path.

## 0.3.1

### Added

- Added the `Colour` RGB type, its `Color` spelling alias, common colour
  constants, array conversions, palette iteration, and structured nearest
  colour matching.
- Added eight-level greyscale, Game Boy, CGA, and PICO-8 palette presets.
- Allowed custom and monochrome palettes to be created from `Colour` values or
  RGB byte arrays.
- Added a four-quadrant example comparing every prefab palette under the same
  diffusion settings.

## 0.3.0

### Added

- Added configurable error diffusion with Floyd-Steinberg, Atkinson,
  Jarvis-Judice-Ninke, Stucki, Burkes, Sierra, Two-Row Sierra, and Sierra Lite
  presets.
- Added raster and serpentine scan modes for configurable error diffusion.
- Added a two-image comparison example covering every diffusion preset in
  equal-sized polygon quadrants.

### Removed

- Replaced the standalone `FloydSteinberg` and `Atkinson` effects with their
  `DiffusionAlgorithm` presets on `ErrorDiffusion`.

## 0.2.0

### Performance

- Cached polygon scanline calculations, reducing 1920×1080 polygon mask
  rasterisation from 160.2 ms to 68.4 ms, a 2.34× speedup.
- Precomputed Bayer adjustments, improving 1920×1080 ordered dithering by
  3.78× with a 4×4 matrix and 5.55× with an 8×8 matrix.
- Added an exact fast path for black-and-white palettes, improving threshold
  dithering by 1.41×, Floyd–Steinberg by 1.32×, and Atkinson by 1.28× at
  1920×1080.
- Blurred RGB data without processing discarded alpha values, reducing blur
  time by 1.23× and its internal image buffers by 25%.
- Reduced the measured 1920×1080 whole-image pipeline from 74.0 ms to 47.3 ms
  and the polygon pipeline from 528.6 ms to 237.4 ms.

Measurements are 15-sample medians from an Apple M2 using Rust 1.98.1. The
optimisations preserve the public API, rendered output, selection edge rules,
and source alpha values.
