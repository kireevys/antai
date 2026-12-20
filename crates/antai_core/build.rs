//! Compile the clearing's Tiled geometry once for native and WebAssembly builds.
#[path = "src/units.rs"]
mod units;
use serde_json::Value;
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MAP: &str = "../../assets/pass.tmj";

fn number(value: &Value, key: &str) -> Result<f64> {
    value[key]
        .as_f64()
        .ok_or_else(|| format!("missing number {key} in {value}").into())
}

fn offset(value: &Value, key: &str) -> Result<f64> {
    value.get(key).map_or(Ok(0.0), |_| number(value, key))
}

fn objects(layer: &Value) -> Result<&[Value]> {
    Ok(layer["objects"]
        .as_array()
        .ok_or("expected an object layer")?)
}

fn rectangle(object: &Value, origin: [f64; 2], scale: [f64; 2]) -> Result<[i32; 4]> {
    if offset(object, "rotation")? != 0.0
        || [
            "ellipse", "point", "polygon", "polyline", "gid", "text", "template",
        ]
        .iter()
        .any(|key| object.get(key).is_some())
    {
        return Err(format!("expected an axis-aligned collision rectangle: {object}").into());
    }
    let left = origin[0] + number(object, "x")? * scale[0];
    let top = origin[1] - number(object, "y")? * scale[1];
    let width = number(object, "width")? * scale[0];
    let height = number(object, "height")? * scale[1];
    if width <= 0.0 || height <= 0.0 {
        return Err(format!("empty rectangle: {object}").into());
    }
    let mut result = [0; 4];
    for (out, pixel) in result
        .iter_mut()
        .zip([left, left + width, top - height, top])
    {
        *out = format!(
            "{:.0}",
            (pixel * f64::from(units::UNITS_PER_METRE) / f64::from(units::MAP_PIXELS_PER_METRE))
                .round()
        )
        .parse()?;
    }
    Ok(result)
}

fn origin(layer: &Value, center: [f64; 2]) -> Result<[f64; 2]> {
    Ok([
        offset(layer, "offsetx")? - center[0],
        center[1] - offset(layer, "offsety")?,
    ])
}

fn asset(assets: &Path, image: &Value) -> Result<PathBuf> {
    let path = assets
        .join(image.as_str().ok_or("expected a tile or layer image")?)
        .canonicalize()?;
    if !path.starts_with(assets) {
        return Err("image must be inside assets".into());
    }
    Ok(path)
}

#[derive(Default)]
struct Obstacles {
    rectangles: Vec<[i32; 4]>,
    sprites: String,
}

fn obstacles(map: &Value, layer: &Value, center: [f64; 2], assets: &Path) -> Result<Obstacles> {
    use std::fmt::Write;
    let mut result = Obstacles::default();
    let base = origin(layer, center)?;
    for object in objects(layer)? {
        let Some(gid) = object["gid"].as_u64() else {
            result.rectangles.push(rectangle(object, base, [1.0; 2])?);
            continue;
        };
        let sets = map
            .get("tilesets")
            .and_then(Value::as_array)
            .ok_or("missing tilesets")?;
        let set = sets
            .iter()
            .rev()
            .find(|set| set["firstgid"].as_u64().is_some_and(|first| first <= gid))
            .ok_or("unknown tileset")?;
        if set["objectalignment"] != "topleft" || offset(object, "rotation")? != 0.0 {
            return Err("obstacle tiles require top-left alignment and zero rotation".into());
        }
        let id = gid - set["firstgid"].as_u64().ok_or("invalid firstgid")?;
        let tile = set["tiles"]
            .as_array()
            .and_then(|tiles| tiles.iter().find(|t| t["id"] == id))
            .ok_or("unknown obstacle tile (flipped tiles are unsupported)")?;
        let (x, y) = (
            base[0] + number(object, "x")?,
            base[1] - number(object, "y")?,
        );
        let (w, h) = (number(object, "width")?, number(object, "height")?);
        let scale = [
            w / number(tile, "imagewidth")?,
            h / number(tile, "imageheight")?,
        ];
        if let Some(group) = tile.get("objectgroup") {
            for shape in objects(group)? {
                result.rectangles.push(rectangle(shape, [x, y], scale)?);
            }
        }
        let png = asset(assets, &tile["image"])?;
        let image_var = format!("OBSTACLE_PNG_{gid}");
        println!("cargo:rustc-env={image_var}={}", png.display());
        writeln!(
            result.sprites,
            "ObstacleSprite {{ png: include_bytes!(env!(\"{image_var}\")), top_left: ({x:.3}f32,{y:.3}f32), size: ({w:.3}f32,{h:.3}f32) }},"
        )?;
    }
    Ok(result)
}

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed={MAP}");
    println!("cargo:rerun-if-changed=src/units.rs");
    let map: Value = serde_json::from_slice(&fs::read(MAP)?)?;
    let layers = map
        .get("layers")
        .and_then(Value::as_array)
        .ok_or("missing layers")?;
    let layer = |name| {
        layers
            .iter()
            .find(|layer| layer["name"] == name)
            .ok_or_else(|| format!("missing {name} layer in {MAP}"))
    };
    let center = [
        number(&map, "width")? * number(&map, "tilewidth")? / 2.0,
        number(&map, "height")? * number(&map, "tileheight")? / 2.0,
    ];
    let background = layer("Clearing")?;
    let assets = Path::new("../../assets").canonicalize()?;
    let path = asset(&assets, &background["image"])?;
    println!("cargo:rustc-env=CLEARING_PNG={}", path.display());
    let [x, y] = origin(background, center)?;
    let bounds_layer = layer("Bounds")?;
    let [bounds] = objects(bounds_layer)? else {
        return Err("Bounds must contain one rectangle".into());
    };
    let bounds = rectangle(bounds, origin(bounds_layer, center)?, [1.0; 2])?;
    let zones = layer("Zones")?;
    let zone = |name: &str| -> Result<[i32; 4]> {
        let mut matches = objects(zones)?.iter().filter(|obj| obj["name"] == name);
        let object = matches
            .next()
            .ok_or_else(|| format!("missing zone {name}"))?;
        if matches.next().is_some() {
            return Err(format!("duplicate zone {name}").into());
        }
        rectangle(object, origin(zones, center)?, [1.0; 2])
    };
    let start = zone("Start")?;
    let finish = zone("Finish")?;
    let Obstacles {
        rectangles: rocks,
        sprites,
    } = obstacles(&map, layer("Obstacles")?, center, &assets)?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    fs::write(
        out.join("clearing.rs"),
        format!(
            "pub const CLEARING_TOP_LEFT: (f32, f32) = ({x:.3}, {y:.3});\nconst START: [i32; 4] = {start:?};\nconst FINISH: [i32; 4] = {finish:?};\nconst BOUNDS: [i32; 4] = {bounds:?};\nconst ROCKS: &[[i32; 4]] = &{rocks:?};\npub const OBSTACLE_SPRITES: &[ObstacleSprite] = &[{sprites}];\n"
        ),
    )?;
    Ok(())
}
