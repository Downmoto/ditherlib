use std::collections::HashMap;

use super::colour::{Colour, ColourSpace, colour_components, colour_distance, colour_luminance};
use crate::{DitherError, ErrorKind, Result, SourceImage};

/// The components considered while matching a colour to a palette.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum PaletteMatchMode {
    /// Compares every component in the selected [`ColourSpace`].
    #[default]
    Colour,
    /// Compares luminance only, retaining the palette's ordering for ties.
    Luminance,
}

/// The number of source colours retained by [`Palette::from_source`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum PaletteSize {
    /// Retains every distinct visible source colour.
    #[default]
    All,
    /// Reduces the source colours to at most this many representatives.
    Limited(usize),
}

#[derive(Clone, Debug)]
pub(super) enum Components {
    Colour(Box<[[f32; 3]]>),
    Luminance(Box<[f32]>),
}

/// A non-empty collection of RGB colours available to a dithering effect.
#[derive(Clone, Debug)]
pub struct Palette {
    colours: Box<[[u8; 3]]>,
    pub(super) components: Option<Components>,
    pub(super) exact_colours: Option<Box<[u64]>>,
    pub(super) colour_space: ColourSpace,
    pub(super) matching_mode: PaletteMatchMode,
}

impl PartialEq for Palette {
    fn eq(&self, other: &Self) -> bool {
        self.colours == other.colours
            && self.colour_space == other.colour_space
            && self.matching_mode == other.matching_mode
    }
}

impl Eq for Palette {}

impl Palette {
    /// Creates a palette from at least one RGB colour.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::InvalidParameter`] when `colours` is empty.
    pub fn new<C>(colours: impl IntoIterator<Item = C>) -> Result<Self>
    where
        C: Into<Colour>,
    {
        let colours = colours
            .into_iter()
            .map(|colour| colour.into().rgb())
            .collect::<Vec<_>>()
            .into_boxed_slice();

        if colours.is_empty() {
            return Err(DitherError::new(
                ErrorKind::InvalidParameter,
                "a palette requires at least one colour",
            ));
        }

        Ok(Self::from_colours(colours))
    }

    /// Derives a palette from the visible colours in `source`.
    ///
    /// [`PaletteSize::All`] retains distinct colours in first-seen order.
    /// [`PaletteSize::Limited`] uses deterministic frequency-weighted median
    /// cut and selects representatives that occur in the source. Pixels with
    /// zero alpha are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::InvalidParameter`] when the requested limit is zero
    /// or the source has no visible pixels.
    pub fn from_source(source: &SourceImage, size: PaletteSize) -> Result<Self> {
        if size == PaletteSize::Limited(0) {
            return Err(DitherError::new(
                ErrorKind::InvalidParameter,
                "derived palette size must be greater than zero",
            ));
        }
        if size == PaletteSize::All {
            return Self::from_all_source_colours(source);
        }

        if size == PaletteSize::Limited(1) {
            let colour = single_representative(source).ok_or_else(no_visible_pixels)?;
            return Ok(Self::from_colours(Box::new([colour])));
        }

        let mut indices = HashMap::<[u8; 3], usize>::new();
        let mut colours = Vec::<SourceColour>::new();
        for (order, pixel) in source.rgba8_bytes().as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            let colour = [pixel[0], pixel[1], pixel[2]];
            let index = *indices.entry(colour).or_insert_with(|| {
                colours.push(SourceColour {
                    colour,
                    count: 0,
                    order,
                });
                colours.len() - 1
            });
            colours[index].count += 1;
        }
        drop(indices);
        if colours.is_empty() {
            return Err(no_visible_pixels());
        }
        let PaletteSize::Limited(limit) = size else {
            unreachable!("PaletteSize::All returns above")
        };
        let colours = if colours.len() > limit {
            reduce_colours(colours, limit)
        } else {
            colours.into_iter().map(|entry| entry.colour).collect()
        };
        Ok(Self::from_colours(colours))
    }

    fn from_all_source_colours(source: &SourceImage) -> Result<Self> {
        const RGB_COLOURS: usize = 1 << 24;
        const BITS_PER_WORD: usize = u64::BITS as usize;

        let mut seen = vec![0_u64; RGB_COLOURS / BITS_PER_WORD];
        let mut colours = Vec::new();
        for pixel in source.rgba8_bytes().as_chunks::<4>().0 {
            if pixel[3] == 0 {
                continue;
            }
            let colour = [pixel[0], pixel[1], pixel[2]];
            let index =
                usize::from(pixel[0]) << 16 | usize::from(pixel[1]) << 8 | usize::from(pixel[2]);
            let word = &mut seen[index / BITS_PER_WORD];
            let bit = 1_u64 << (index % BITS_PER_WORD);
            if *word & bit == 0 {
                *word |= bit;
                colours.push(colour);
            }
        }

        if colours.is_empty() {
            return Err(no_visible_pixels());
        }
        Ok(Self {
            colours: colours.into_boxed_slice(),
            components: None,
            exact_colours: Some(seen.into_boxed_slice()),
            colour_space: ColourSpace::Rgb,
            matching_mode: PaletteMatchMode::Colour,
        })
    }

    /// Creates a palette containing black, white, and one RGB colour.
    ///
    /// Supplying black or white produces the same two entries as
    /// [`Palette::black_and_white`].
    pub fn monochrome(colour: impl Into<Colour>) -> Self {
        let colour = colour.into().rgb();
        if colour == [0, 0, 0] || colour == [255, 255, 255] {
            return Self::black_and_white();
        }

        Self::from_colours(Box::new([[0, 0, 0], colour, [255, 255, 255]]))
    }

    /// Creates a palette containing black and white.
    pub fn black_and_white() -> Self {
        Self::from_colours(Box::new([[0, 0, 0], [255, 255, 255]]))
    }

    /// Creates an eight-level greyscale palette.
    pub fn greyscale() -> Self {
        Self::from_colours(Box::new([
            [0, 0, 0],
            [36, 36, 36],
            [73, 73, 73],
            [109, 109, 109],
            [146, 146, 146],
            [182, 182, 182],
            [219, 219, 219],
            [255, 255, 255],
        ]))
    }

    /// Creates a four-colour green palette inspired by the original Game Boy.
    pub fn game_boy() -> Self {
        Self::from_colours(Box::new([
            [15, 56, 15],
            [48, 98, 48],
            [139, 172, 15],
            [155, 188, 15],
        ]))
    }

    /// Creates the standard 16-colour CGA palette.
    pub fn cga() -> Self {
        Self::from_colours(Box::new([
            [0, 0, 0],
            [0, 0, 170],
            [0, 170, 0],
            [0, 170, 170],
            [170, 0, 0],
            [170, 0, 170],
            [170, 85, 0],
            [170, 170, 170],
            [85, 85, 85],
            [85, 85, 255],
            [85, 255, 85],
            [85, 255, 255],
            [255, 85, 85],
            [255, 85, 255],
            [255, 255, 85],
            [255, 255, 255],
        ]))
    }

    /// Creates the standard 16-colour PICO-8 palette.
    pub fn pico_8() -> Self {
        Self::from_colours(Box::new([
            [0, 0, 0],
            [29, 43, 83],
            [126, 37, 83],
            [0, 135, 81],
            [171, 82, 54],
            [95, 87, 79],
            [194, 195, 199],
            [255, 241, 232],
            [255, 0, 77],
            [255, 163, 0],
            [255, 236, 39],
            [0, 228, 54],
            [41, 173, 255],
            [131, 118, 156],
            [255, 119, 168],
            [255, 204, 170],
        ]))
    }

    fn from_colours(colours: Box<[[u8; 3]]>) -> Self {
        Self {
            colours,
            components: None,
            exact_colours: None,
            colour_space: ColourSpace::Rgb,
            matching_mode: PaletteMatchMode::Colour,
        }
    }

    /// Selects the colour space used for palette matching.
    pub fn with_colour_space(mut self, colour_space: ColourSpace) -> Self {
        self.colour_space = colour_space;
        self.cache_components();
        self
    }

    /// Returns the colour space used for palette matching.
    pub const fn colour_space(&self) -> ColourSpace {
        self.colour_space
    }

    /// Selects full-colour or luminance-only palette matching.
    pub fn with_matching_mode(mut self, matching_mode: PaletteMatchMode) -> Self {
        self.matching_mode = matching_mode;
        self.cache_components();
        self
    }

    /// Returns the palette matching mode.
    pub const fn matching_mode(&self) -> PaletteMatchMode {
        self.matching_mode
    }

    /// Returns the palette's RGB colours in matching order.
    pub fn colours(&self) -> &[[u8; 3]] {
        &self.colours
    }

    /// Iterates over the palette as [`Colour`] values.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Colour> + '_ {
        self.colours.iter().copied().map(Colour::from)
    }

    /// Returns the nearest palette entry as a [`Colour`].
    pub fn nearest(&self, colour: impl Into<Colour>) -> Colour {
        Colour::from(self.nearest_colour(colour.into().rgb()))
    }

    /// Returns the nearest palette colour to `colour`.
    ///
    /// Matching uses the configured colour space and mode. When two entries
    /// are equally close, the earlier palette entry wins.
    #[inline]
    pub fn nearest_colour(&self, colour: [u8; 3]) -> [u8; 3] {
        self.match_colour::<true>(colour)
    }

    // Screen and noise effects can check the palette once per render.
    pub(super) fn pixel_matcher(&self) -> impl Fn([u8; 3]) -> [u8; 3] + '_ {
        let binary = self.colour_space == ColourSpace::Rgb
            && self.matching_mode == PaletteMatchMode::Colour
            && self.colours.as_ref() == [[0; 3], [255; 3]];
        move |colour| {
            if binary {
                black_and_white(colour)
            } else {
                self.nearest_colour(colour)
            }
        }
    }

    // Threshold can choose the matcher once per render. Source palettes
    // with a membership index still benefit from the exact-match shortcut.
    pub(super) fn batched_rgb(&self) -> Option<impl Fn([u8; 3]) -> [u8; 3] + '_> {
        (self.colour_space == ColourSpace::Rgb
            && self.matching_mode == PaletteMatchMode::Colour
            && self.exact_colours.is_none()
            && BATCH_SIZES.contains(&self.colours.len()))
        .then_some(|colour| nearest_rgb(&self.colours, colour))
    }

    #[inline]
    pub(super) fn match_colour<const BATCH: bool>(&self, colour: [u8; 3]) -> [u8; 3] {
        if self.colour_space == ColourSpace::Rgb && self.matching_mode == PaletteMatchMode::Colour {
            if self.colours.as_ref() == [[0; 3], [255; 3]] {
                return black_and_white(colour);
            }
            if self.contains_exact(colour) {
                return colour;
            }
            if BATCH && BATCH_SIZES.contains(&self.colours.len()) {
                return nearest_rgb(&self.colours, colour);
            }
            return *self
                .colours
                .iter()
                .min_by_key(|candidate| colour_distance(colour, **candidate))
                .expect("a palette is always non-empty");
        }
        self.nearest_transformed(colour_components(colour, self.colour_space))
    }

    pub(super) fn nearest_transformed(&self, colour: [f32; 3]) -> [u8; 3] {
        let distance = |candidate: [f32; 3]| {
            colour
                .into_iter()
                .zip(candidate)
                .map(|(a, b)| (a - b) * (a - b))
                .sum()
        };
        let index = match &self.components {
            Some(Components::Colour(entries)) => {
                nearest_index(entries.iter().copied().map(distance))
            }
            Some(Components::Luminance(entries)) => {
                let luma = colour_luminance(colour, self.colour_space);
                nearest_index(entries.iter().map(|value| (luma - value) * (luma - value)))
            }
            // Luminance diffusion can supply fractional RGB components even
            // when ordinary RGB matching uses the integer path.
            None => nearest_index(
                self.colours
                    .iter()
                    .map(|&c| distance(colour_components(c, ColourSpace::Rgb))),
            ),
        };
        self.colours[index]
    }

    fn cache_components(&mut self) {
        let components = self
            .colours
            .iter()
            .map(|&c| colour_components(c, self.colour_space));
        self.components = match self.matching_mode {
            PaletteMatchMode::Luminance => Some(Components::Luminance(
                components
                    .map(|c| colour_luminance(c, self.colour_space))
                    .collect(),
            )),
            PaletteMatchMode::Colour if self.colour_space == ColourSpace::Rgb => None,
            PaletteMatchMode::Colour => Some(Components::Colour(components.collect())),
        };
    }

    fn contains_exact(&self, colour: [u8; 3]) -> bool {
        const BITS_PER_WORD: usize = u64::BITS as usize;

        let Some(exact_colours) = &self.exact_colours else {
            return false;
        };
        let index =
            usize::from(colour[0]) << 16 | usize::from(colour[1]) << 8 | usize::from(colour[2]);
        exact_colours[index / BITS_PER_WORD] & (1_u64 << (index % BITS_PER_WORD)) != 0
    }
}

struct SourceColour {
    colour: [u8; 3],
    count: u64,
    order: usize,
}

fn no_visible_pixels() -> DitherError {
    DitherError::new(
        ErrorKind::InvalidParameter,
        "cannot derive a palette from a source with no visible pixels",
    )
}

// Scale by population to compare distances to the exact mean without rounding.
fn mean_distance(colour: [u8; 3], population: u64, sums: [u128; 3]) -> u128 {
    (0..3)
        .map(|i| {
            (u128::from(colour[i]) * u128::from(population))
                .abs_diff(sums[i])
                .pow(2)
        })
        .sum()
}

// For a single bucket, only colours tied for nearest to the mean need counts.
fn single_representative(source: &SourceImage) -> Option<[u8; 3]> {
    let pixels = source
        .rgba8_bytes()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] != 0);
    let mut sums = [0u128; 3];
    let mut population = 0;
    for pixel in pixels.clone() {
        population += 1;
        for i in 0..3 {
            sums[i] += u128::from(pixel[i]);
        }
    }
    let mut nearest = u128::MAX;
    let mut ties = HashMap::new();
    for (order, pixel) in pixels.enumerate() {
        let colour = [pixel[0], pixel[1], pixel[2]];
        let distance = mean_distance(colour, population, sums);
        if distance < nearest {
            nearest = distance;
            ties.clear();
        }
        if distance == nearest {
            ties.entry(colour).or_insert((0usize, order)).0 += 1;
        }
    }
    ties.into_iter()
        .min_by_key(|&(_, (count, order))| (std::cmp::Reverse(count), order))
        .map(|(colour, _)| colour)
}

struct Bucket<'a> {
    entries: &'a mut [SourceColour],
    population: u64,
    range: u8,
    channel: usize,
}

impl<'a> Bucket<'a> {
    fn new(entries: &'a mut [SourceColour]) -> Self {
        let mut min = [u8::MAX; 3];
        let mut max = [0; 3];
        let mut population = 0;
        for entry in entries.iter() {
            population += entry.count;
            for i in 0..3 {
                min[i] = min[i].min(entry.colour[i]);
                max[i] = max[i].max(entry.colour[i]);
            }
        }
        let channel = (0..3).rev().max_by_key(|&i| max[i] - min[i]).unwrap();
        Self {
            entries,
            population,
            range: max[channel] - min[channel],
            channel,
        }
    }

    // Partition around the weighted median. Each step discards half the
    // search range while retaining the population of the discarded prefix.
    fn split_index(&mut self) -> usize {
        let total = self.population;
        let channel = self.channel;
        let len = self.entries.len();
        let key = |entry: &SourceColour| (entry.colour[channel], entry.colour);
        if total == len as u64 {
            self.entries.select_nth_unstable_by_key(len / 2, key);
            return len / 2;
        }
        let mut entries = &mut *self.entries;
        let mut start = 0;
        let mut prefix = 0;
        loop {
            let mid = entries.len() / 2;
            let (left, pivot, right) = entries.select_nth_unstable_by_key(mid, key);
            let before = prefix + left.iter().map(|entry| entry.count).sum::<u64>();
            let after = before + pivot.count;
            if before > total - before {
                entries = left;
            } else if after < total - after {
                prefix = after;
                start += mid + 1;
                entries = right;
            } else {
                // Prefer the earlier split on equal imbalance. Both sides
                // must remain non-empty even if one colour dominates.
                let split = start + mid + usize::from(before < total - after);
                return split.clamp(1, len - 1);
            }
        }
    }

    fn representative(&self) -> (usize, [u8; 3]) {
        let mut sums = [0u128; 3];
        for entry in self.entries.iter() {
            for (sum, channel) in sums.iter_mut().zip(entry.colour) {
                *sum += u128::from(channel) * u128::from(entry.count);
            }
        }
        let best = self
            .entries
            .iter()
            .min_by_key(|entry| {
                (
                    mean_distance(entry.colour, self.population, sums),
                    std::cmp::Reverse(entry.count),
                    entry.order,
                )
            })
            .unwrap();
        (best.order, best.colour)
    }
}

/// Reduces source colours with frequency-weighted median cut.
fn reduce_colours(mut colours: Vec<SourceColour>, limit: usize) -> Box<[[u8; 3]]> {
    let mut buckets = vec![Bucket::new(&mut colours)];
    while buckets.len() < limit {
        // Distinct colours ensure a splittable bucket has a positive range.
        let bucket = buckets
            .iter_mut()
            .max_by_key(|b| (b.range, b.population))
            .unwrap();
        let split = bucket.split_index();
        let (left, right) = std::mem::take(&mut bucket.entries).split_at_mut(split);
        *bucket = Bucket::new(left);
        buckets.push(Bucket::new(right));
    }
    let mut representatives: Vec<_> = buckets.iter().map(Bucket::representative).collect();
    representatives.sort_unstable_by_key(|&(order, _)| order);
    representatives
        .into_iter()
        .map(|(_, colour)| colour)
        .collect()
}

fn black_and_white(colour: [u8; 3]) -> [u8; 3] {
    // The squared distances cross at an RGB sum of 382.5.
    let sum = u16::from(colour[0]) + u16::from(colour[1]) + u16::from(colour[2]);
    [if sum >= 383 { 255 } else { 0 }; 3]
}

// Squared RGB distance fits in 18 bits. Append the palette index to
// preserve first-entry ties while comparing eight independent lanes.
const BATCH_SIZES: std::ops::RangeInclusive<usize> = 16..=16_384;

fn nearest_rgb(entries: &[[u8; 3]], colour: [u8; 3]) -> [u8; 3] {
    // CGA and PICO-8 need only four index bits and a single reduction.
    if let Ok(entries) = <&[[u8; 3]; 16]>::try_from(entries) {
        let scores: [u32; 16] =
            std::array::from_fn(|i| (colour_distance(colour, entries[i]) << 4) | i as u32);
        return entries[(scores.into_iter().min().unwrap() & 15) as usize];
    }
    let (groups, tail) = entries.as_chunks::<8>();
    let mut best = [u32::MAX; 8];
    for (i, group) in groups.iter().enumerate() {
        for lane in 0..8 {
            let distance = colour_distance(colour, group[lane]);
            best[lane] = best[lane].min((distance << 14) | (i * 8 + lane) as u32);
        }
    }
    let mut score = best.into_iter().min().unwrap();
    for (i, &candidate) in tail.iter().enumerate() {
        score =
            score.min((colour_distance(colour, candidate) << 14) | (groups.len() * 8 + i) as u32);
    }
    entries[(score & 0x3fff) as usize]
}

// Distances are non-negative and finite. Strict comparison preserves the
// first palette entry on ties and evaluates each distance exactly once.
fn nearest_index(distances: impl Iterator<Item = f32>) -> usize {
    let mut best = f32::INFINITY;
    let mut index = 0;
    for (i, distance) in distances.enumerate() {
        if distance < best {
            best = distance;
            index = i;
        }
    }
    index
}

#[test]
fn weighted_partition_matches_a_full_sort() {
    // Exhaust all weight combinations from one to three for small buckets.
    for len in 2..=7 {
        for mut pattern in 0..3_usize.pow(len) {
            let mut entries: Vec<_> = (0..len)
                .rev()
                .map(|i| {
                    let count = 1 + (pattern % 3) as u64;
                    pattern /= 3;
                    SourceColour {
                        colour: [i as u8, 0, 0],
                        count,
                        order: i as usize,
                    }
                })
                .collect();
            let total: u64 = entries.iter().map(|e| e.count).sum();
            let mut prefix = 0;
            let expected = (1..entries.len())
                .min_by_key(|&split| {
                    prefix += entries[entries.len() - split].count;
                    prefix.abs_diff(total - prefix)
                })
                .unwrap();
            let split = Bucket::new(&mut entries).split_index();
            assert_eq!(split, expected);
            assert!(entries[..split].iter().all(|e| e.order < split));
        }
    }
}
