//! A mosaic keeps one colour table, and says which inputs it colours otherwise (#6402).

use rustgis_data::loss::LossCode;
use rustgis_engine::Project;
use rustgis_engine::data::raster::{ColorHint, Crs, GeoTransform, Raster, geotiff};
use serde_json::json;

/// A row of cells of `class` from `x`, saved with a colour table giving classes 0, 1 and 2.
fn tile(path: &std::path::Path, x: f64, class: f32, colours: &[[u8; 3]]) -> String {
    let gt = GeoTransform { origin_x: x, origin_y: 1.0, pixel_width: 1.0, pixel_height: -1.0 };
    let table = colours.iter().map(|[r, g, b]| [*r, *g, *b, 255]).collect();
    let r = Raster::new("tile", 2, 1, vec![vec![class; 2]], gt, Crs::LonLat, None, ColorHint::Palette(table), "UInt8").unwrap();
    std::fs::write(path, geotiff::write(&r, 0).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn a_mosaic_says_which_inputs_lose_their_colours() {
    let (black, red, blue) = ([0, 0, 0], [255, 0, 0], [0, 0, 255]);
    let dir = crate::common::credit_fixture::Dir::new("mosaic-colour-tables");
    let first = tile(&dir.0.join("first.tif"), 0.0, 1.0, &[black, red]);
    let said = |name: &str, class: f32, colours: &[[u8; 3]]| {
        let second = tile(&dir.0.join(name), 2.0, class, colours);
        let mut s = crate::common::new_session(Project::default());
        let mark = s.notice_mark();
        s.run("raster.mosaic", &json!({"inputs": [first, second]})).unwrap();
        s.notices_since(mark).iter().filter(|n| n.loss() == Some(LossCode::DroppedColorTable)).count()
    };
    assert_eq!(said("blue.tif", 1.0, &[black, blue]), 1);
    assert_eq!(said("same.tif", 1.0, &[black, red]), 0);
    // A table that differs only where the input has no cell colours it the same.
    assert_eq!(said("longer.tif", 1.0, &[black, red, blue]), 0);
}
