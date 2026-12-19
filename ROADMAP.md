# Ditherlib roadmap

## 1.1.0 · Optimisation and API clarity

The goal for 1.1.0 is to reduce rendering time while preserving deterministic,
pixel-identical output and compatibility with the 1.0 public API.

### Performance targets

These are proposed targets for the machine that ran the September 17, 2026
Criterion suite. The baselines are medians from that run. Use a fresh local
baseline when comparing results on another machine.

| Benchmark | Baseline | Target |
| --- | ---: | ---: |
| Colour halftone, CMYK, 1024×1024 | 95.82 ms | < 45 ms |
| Riemersma, history 16, 1024×1024 | 49.70 ms | < 30 ms |
| Halftone, 1024×1024 | 23.87 ms | < 12 ms |
| Floyd-Steinberg, 1024×1024 | 23.40 ms | < 18 ms |
| Ordered, dominant colour, 4×4 pixels, 128×128 | 941 µs | < 250 µs |
| PICO-8, Oklab colour matching, 16,384 lookups | 2.80 ms | < 1.50 ms |
| Threshold, PICO-8, polygon selection, 128×128 | 795 µs | < 400 µs |

### P0 · Shared rendering costs

- [x] **Dominant colour sampling.** Count colours on the stack for cells of up
  to 16 pixels and reuse a hash map for larger cells. Preserve coverage weights
  and first-seen tie-breaking across all six effects.
- [x] **Palette matching.** Compute each candidate distance once, cache palette
  luminance and compute input luminance once per lookup. Use a 256-entry sRGB
  lookup table and preserve palette order on ties.
- [x] **Halftoning.** Precompute screen rotations, accelerate wrapping for
  power-of-two cells and skip invisible CMYK inks. Keep direct coordinate
  evaluation to avoid accumulating rounding errors at screen boundaries.

### P1 · Algorithm-specific improvements

- [x] **Hilbert traversal.** Skip padded quadrants recursively and preserve
  the original visit order. Cover narrow, rectangular and non-power-of-two
  images in the benchmark suite.
- [x] **Riemersma history.** Mirror the error history in a contiguous buffer
  and preserve the order of weighted additions and history resets. Measure
  history lengths 1, 16 and 64.
- [x] **Source palette reduction.** Partition around the weighted median,
  cache bucket ranges and population, and handle single-colour requests
  separately. Benchmark 128×128 and 512×512 sources.
- [x] **Polygon rasterisation.** Fill interior spans directly and limit
  supersampling to edges. Verify coverage against the per-sample reference.

### P2 · Follow-up experiments

- [x] **Diffusion.** Benchmark all 14 presets in both scan orders and keep
  only the rows that can still receive error for fully covered 1×1 grids.
- [x] **SIMD.** Batch RGB palette distances for compiler vectorisation.
  Keep scalar screen calculations after measuring slower batched variants.
  Reuse exact repeating tiles for small, unrotated, power-of-two cells
  with zero phase.
- [x] **Parallel processing.** Offer opt-in parallel rows for large halftone
  selections. Keep small selections and the default build serial.

### Public API clarity

- [x] Document when settings leave output unchanged. At 1×1, all sampling
  modes use the same source pixel. Threshold grid offsets also leave output
  unchanged. Show how a one-pixel shift affects a 4×4 grid and how a
  four-pixel shift restores the original Threshold cell boundaries.
- [x] Explain offset units. Ordered dithering uses `with_grid_offset()` to
  move the grid in image pixels and `with_offset()` to move the threshold
  map in logical pixels. Show both on the same image with a 4×4 grid.
- [x] Add output comparisons for all six grid-based effects. Cover partial
  cells, negative offsets, repeating patterns and vertical shifts that
  reverse serpentine scan direction.
- [x] Document and test other parameter interactions, including zero noise
  strength and seed, Riemersma history length one and decay, and the unused
  horizontal screen coordinate in line halftones.
- [x] Consolidate repeated configuration logic around the internal
  `PixelGrid` while retaining all 1.0 public methods.

### Verification

1. Follow [the benchmark guide](BENCHMARKS.md) to save a 1.0 baseline before
   changing the implementation. Profile the relevant cases to confirm the cost.
2. Compare output bytes with 1.0 across fixtures, masks, offsets, partial cells
   and pipelines. Add regression tests for any uncovered edge cases.
3. Measure each change independently, then rerun the full suite on the same
   machine. Repeat noisy cases and investigate regressions in adjacent options.
4. Run the test suite and check public API compatibility before release.
   Record measured gains and remaining gaps in the release notes.

## 2.0.0 · Public API simplification

Reduce duplicate configuration methods while keeping distinct rendering
controls accessible. Evaluate these changes together before finalising the API.

- [ ] **Dimensions.** Replace separate width and height builders and getters
  with paired size methods. Keep rectangular dimensions and add a matching
  `cell_size()` getter for both halftone effects.
- [ ] **Shared grid.** Consider exposing `PixelGrid` so callers can reuse
  dimensions, sampling and offsets across all six grid-based effects.
  Evaluate whether `with_grid()` can replace the per-effect grid builders.
- [ ] **Naming and units.** Standardise dimension and offset names. Give the
  ordered map offset an explicit name such as `with_map_offset()`. Preserve
  independent control of the grid origin and pattern position.
- [ ] **Palette representations.** Review `nearest()` and `nearest_colour()`
  alongside `iter()` and `colours()`. Check how callers use typed `Colour`
  values and raw RGB arrays before consolidating methods.
- [ ] **Migration.** Remove redundant methods only where the replacement
  covers their useful behaviour. Publish a migration guide with before and
  after examples, update bundled examples and verify equivalent output.
