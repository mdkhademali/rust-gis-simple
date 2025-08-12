use geojson::GeoJson;
use std::fs;

fn main() {
    // Path to GeoJSON file
    let path = "data/points.geojson";

    // Read GeoJSON file
    let data = fs::read_to_string(path).expect("Unable to read file");

    // Parse GeoJSON data
    let geojson = data.parse::<GeoJson>().expect("Invalid GeoJSON");

    // Print features from GeoJSON
    match geojson {
        GeoJson::FeatureCollection(fc) => {
            println!("Loaded {} features", fc.features.len());
            for feature in fc.features {
                if let Some(geom) = feature.geometry {
                    println!("Geometry: {:?}", geom.value);
                }
                if let Some(props) = feature.properties {
                    println!("Properties: {:?}", props);
                }
                println!("---------------------");
            }
        }
        _ => println!("GeoJSON is not a FeatureCollection"),
    }
}