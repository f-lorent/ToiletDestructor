use macroquad::prelude::*;
use macroquad_tiled::Map;

pub struct GameMap {
    pub map: Map,
    pub width: f32,
    pub height: f32,
}

impl GameMap {
    pub async fn new(path: &str) -> Result<Self, String> {
        let map = load_map(path).await.map_err(|e| format!("Erreur: {}", e))?;
        let width = map.raw_tiled_map.width as f32 * map.raw_tiled_map.tilewidth as f32;
        let height = map.raw_tiled_map.height as f32 * map.raw_tiled_map.tileheight as f32;
        Ok(GameMap { map, width, height })
    }

    pub fn draw(&self, scale: f32, offset_x: f32, offset_y: f32) {
        for (_layer, layer) in &self.map.layers {
            for y in 0..layer.height {
                for x in 0..layer.width {
                    let idx = (y * layer.width + x) as usize;
                    if let Some(tile) = &layer.data.get(idx).and_then(|t| t.as_ref()) {
                        let tw = self.map.raw_tiled_map.tilewidth as f32 * scale;
                        let th = self.map.raw_tiled_map.tileheight as f32 * scale;
                        self.map.spr(
                            &tile.tileset,
                            tile.id,
                            Rect {
                                x: offset_x + x as f32 * tw,
                                y: offset_y + y as f32 * th,
                                w: tw,
                                h: th,
                            }
                        );
                    }
                }
            }
        }
    }
}

pub async fn load_map(path: &str) -> Result<Map, Box<dyn std::error::Error>> {
    use std::path::Path;
    let content = std::fs::read_to_string(path)?;
    let dir = Path::new(path).parent().unwrap();
    let names = ["Sample.png", "Preview.png", "nGia4v.png", "SswhT7.png"];
    let mut textures = Vec::new();
    for &name in &names {
        let p = dir.join(name);
        if p.exists() {
            textures.push((name, load_texture(p.to_str().unwrap()).await?));
        }
    }
    Ok(macroquad_tiled::load_map(&content, &textures, &[])?)
}
