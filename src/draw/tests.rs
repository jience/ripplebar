use super::*;

#[test]
fn bounded_glow_matches_full_surface_paint() {
    unsafe extern "C" {
        fn cairo_surface_flush(surface: Ptr);
        fn cairo_image_surface_get_data(surface: Ptr) -> *const u32;
    }
    for (scale, angle, x, y, radius) in [
        (1., 0., 77., 54., 21.),
        (0.85, 0.1, 151.75, 88.3, 35.5),
        (1.25, 0., -2.5, 61.8, 25.6),
        (1.6, -0.065, 44.8, 3.25, 1.5),
        (1.6, 0., 125., 47.5, 116.7),
    ] {
        unsafe {
            let targets = [(); 2].map(|_| cairo_image_surface_create(0, 192, 108));
            let [actual, reference] = targets.map(|surface| {
                let cr = cairo_create(surface);
                cairo_scale(cr, scale, scale);
                cairo_rotate(cr, angle);
                cr
            });
            Canvas(actual, false).glow(x, y, radius, AMBER, 0.8);
            // Use exactly the same gradient and transform, with no bounds.
            cairo_set_source(reference, cairo_get_source(actual));
            cairo_paint_with_alpha(reference, 1.);
            let [a, b] = targets.map(|surface| {
                cairo_surface_flush(surface);
                std::slice::from_raw_parts(
                    cairo_image_surface_get_data(surface).cast::<u8>(),
                    192 * 108 * 4,
                )
            });
            assert!(
                b.iter().any(|&channel| channel > 0),
                "empty glow at {x}, {y}"
            );
            // Cairo's gradient rounding can differ by one level at a new origin.
            assert!(a.iter().zip(b).all(|(l, r)| l.abs_diff(*r) <= 1));
            cairo_destroy(actual);
            cairo_destroy(reference);
            for surface in targets {
                cairo_surface_destroy(surface);
            }
        }
    }
}
