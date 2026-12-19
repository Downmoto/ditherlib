//! Exercise the 1.0 builders through the public API.
use ditherlib::prelude::*;

fn render(effect: &dyn Effect) -> Vec<u8> {
    // Odd dimensions leave partial cells at the image edges.
    let pixels = (0..31 * 19)
        .flat_map(|i| {
            let v = ((i * 53 + i / 31 * 17) % 256) as u8;
            [v, v, v, (i * 7) as u8]
        })
        .collect::<Vec<_>>();
    let image = SourceImage::from_rgba8(31, 19, pixels).unwrap();
    Renderer::new()
        .render(&image, effect, &Selection::All)
        .unwrap()
        .rgba8_bytes()
        .to_vec()
}

#[test]
fn all_six_effects_share_the_grid_contract() {
    macro_rules! check_grid {
        ($effect:expr) => {{
            let effect = $effect;
            let expected = render(&effect);
            for mode in [
                SamplingMode::Average,
                SamplingMode::Centre,
                SamplingMode::Darkest,
                SamplingMode::Lightest,
                SamplingMode::DominantColour,
            ] {
                assert_eq!(
                    render(&effect.clone().with_sampling(mode)),
                    expected,
                    "{} {mode:?}",
                    stringify!($effect)
                );
            }

            let grid = effect
                .clone()
                .with_pixel_width(4)
                .unwrap()
                .with_pixel_height(3)
                .unwrap()
                .with_grid_offset(-1, -2)
                .with_sampling(SamplingMode::Centre);
            assert_eq!(grid.pixel_size(), (4, 3));
            assert_eq!((grid.pixel_width(), grid.pixel_height()), (4, 3));
            assert_eq!(grid.grid_offset(), (-1, -2));
            assert_eq!(grid.sampling(), SamplingMode::Centre);
            let paired = effect.clone().with_pixel_size(4, 3).unwrap();
            assert_eq!(
                render(&grid),
                render(
                    &paired
                        .clone()
                        .with_grid_offset(-1, -2)
                        .with_sampling(SamplingMode::Centre)
                )
            );
            assert_ne!(
                render(&paired),
                render(&paired.with_grid_offset(-1, -2)),
                "{}",
                stringify!($effect)
            );
            for invalid in [
                effect.clone().with_pixel_width(0),
                effect.clone().with_pixel_height(0),
                effect.clone().with_pixel_size(0, 3),
                effect.with_pixel_size(4, 0),
            ] {
                assert_eq!(invalid.unwrap_err().kind(), ErrorKind::InvalidParameter);
            }
        }};
    }
    let bw = Palette::black_and_white;
    check_grid!(Threshold::new(bw()));
    check_grid!(OrderedDither::new(bw(), ThresholdMap::bayer_2x2()));
    check_grid!(NoiseDither::new(bw(), NoiseAlgorithm::White));
    check_grid!(ErrorDiffusion::new(
        bw(),
        DiffusionAlgorithm::FloydSteinberg
    ));
    check_grid!(OstromoukhovDither::new(bw()));
    check_grid!(RiemersmaDither::new(bw()));
}

#[test]
fn cell_boundaries_and_pattern_coordinates_have_different_periods() {
    let bw = Palette::black_and_white;
    let threshold = Threshold::new(bw());
    assert_eq!(
        render(&threshold),
        render(&threshold.clone().with_grid_offset(-5, 7))
    );
    let threshold = threshold.with_pixel_size(4, 4).unwrap();
    assert_ne!(
        render(&threshold),
        render(&threshold.clone().with_grid_offset(1, 0))
    );
    assert_eq!(
        render(&threshold),
        render(&threshold.with_grid_offset(4, 0))
    );

    let ordered = OrderedDither::new(bw(), ThresholdMap::bayer_2x2())
        .with_pixel_size(4, 4)
        .unwrap();
    let shifted = render(&ordered.clone().with_offset(1, 0));
    assert_ne!(shifted, render(&ordered));
    assert_ne!(shifted, render(&ordered.clone().with_grid_offset(1, 0)));
    assert_eq!(shifted, render(&ordered.clone().with_grid_offset(4, 0)));
    assert_eq!(render(&ordered), render(&ordered.with_offset(-2, 2)));

    let noise = NoiseDither::new(bw(), NoiseAlgorithm::White)
        .with_pixel_size(4, 4)
        .unwrap();
    assert_ne!(render(&noise), render(&noise.with_grid_offset(4, 0)));
    let curve = RiemersmaDither::new(bw()).with_pixel_size(4, 4).unwrap();
    assert_eq!(render(&curve), render(&curve.with_grid_offset(-4, 4)));
}

#[test]
fn vertical_cell_shifts_reverse_only_alternating_scans() {
    let raster = ErrorDiffusion::new(
        Palette::black_and_white(),
        DiffusionAlgorithm::FloydSteinberg,
    )
    .with_pixel_size(4, 3)
    .unwrap();
    assert_eq!(
        render(&raster),
        render(&raster.clone().with_grid_offset(0, -3))
    );
    let serpentine = raster.with_scan(DiffusionScan::Serpentine);
    let adaptive = OstromoukhovDither::new(Palette::black_and_white())
        .with_pixel_size(4, 3)
        .unwrap();
    let rows = |y| {
        [
            render(&serpentine.clone().with_grid_offset(0, y)),
            render(&adaptive.clone().with_grid_offset(0, y)),
        ]
    };
    let original = rows(0);
    let reversed = rows(-3);
    assert_ne!(original[0], reversed[0]);
    assert_ne!(original[1], reversed[1]);
    assert_eq!(original, rows(6));
    assert_eq!(reversed, rows(3));
}

#[test]
fn zero_noise_strength_and_single_error_history_ignore_seed_and_decay() {
    let bw = Palette::black_and_white;
    let threshold = render(&Threshold::new(bw()));
    for algorithm in [NoiseAlgorithm::White, NoiseAlgorithm::Blue] {
        let noise = NoiseDither::new(bw(), algorithm);
        assert_ne!(render(&noise), threshold);
        assert_ne!(render(&noise), render(&noise.clone().with_seed(7)));
        let disabled = noise.with_strength(0.0).unwrap();
        assert_eq!(render(&disabled), threshold);
        assert_eq!(render(&disabled.with_seed(7)), threshold);
    }
    let curve = RiemersmaDither::new(bw());
    assert_ne!(
        render(&curve),
        render(&curve.clone().with_decay(1.0).unwrap())
    );
    let single = curve.with_history_length(1).unwrap();
    assert_eq!(render(&single), render(&single.with_decay(1.0).unwrap()));
}

#[test]
fn line_screens_use_only_the_rotated_y_coordinate() {
    let lines = Halftone::new(Palette::black_and_white(), HalftoneShape::Line)
        .with_angle(0.4)
        .unwrap();
    assert_eq!(
        render(&lines),
        render(&lines.clone().with_phase(-2.0, 0.0).unwrap())
    );
    assert_ne!(
        render(&lines),
        render(&lines.with_phase(0.0, -2.0).unwrap())
    );
    let red = HalftoneChannel::Red;
    let colour = ColourHalftone::new(ColourHalftoneMode::Rgb, HalftoneShape::Line)
        .with_channel_angle(red, 0.4)
        .unwrap();
    assert_eq!(
        render(&colour),
        render(&colour.clone().with_channel_offset(red, 2.0, 0.0).unwrap())
    );
    assert_ne!(
        render(&colour),
        render(&colour.with_channel_offset(red, 0.0, 2.0).unwrap())
    );
}
