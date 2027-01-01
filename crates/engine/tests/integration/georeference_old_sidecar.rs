//! `raster.georeference` doesn't write a GeoTIFF under an old `.aux.xml` sidecar (#6402).

use rustgis_engine::Project;
use rustgis_engine::data::raster::{ColorHint, Crs, GeoTransform, Raster, geotiff};
use serde_json::json;

#[test]
fn georeference_refuses_a_path_with_an_old_sidecar() {
    let dir = crate::common::credit_fixture::Dir::new("georeference-old-sidecar");
    let (source, out) = (dir.0.join("scan.tif"), dir.0.join("fitted.tif"));
    let gt = GeoTransform { origin_x: 0.0, origin_y: 4.0, pixel_width: 1.0, pixel_height: -1.0 };
    let r = Raster::new("scan", 4, 4, vec![vec![1.0; 16]], gt, Crs::LonLat, None, ColorHint::Gray, "UInt8").unwrap();
    std::fs::write(&source, geotiff::write(&r, 0).unwrap()).unwrap();
    std::fs::write(dir.0.join("fitted.tif.aux.xml"), "<PAMDataset><GeoTransform>0, 1, 0, 0, 0, -1</GeoTransform></PAMDataset>").unwrap();
    let mut s = crate::common::new_session(Project::default());
    s.run("layer.addData", &json!({"path": source.to_str().unwrap()})).unwrap();
    let layer = s.active_layer.unwrap();
    let points = json!([[0, 0, 10, 50], [4, 0, 14, 50], [0, 4, 10, 46]]);
    for cog in [true, false] {
        let asked = json!({"layer": layer, "transform": "affine", "points": points, "path": out.to_str().unwrap(), "cog": cog});
        let error = s.run("raster.georeference", &asked).unwrap_err().to_string();
        assert!(error.contains(".aux.xml sidecar"), "{error}");
        assert!(!out.exists(), "cog: {cog}");
    }
}
