use macroquad::prelude::*;
use macroquad_tiled::Map;

const COLLISION_LAYER: &str = "collision";
const INFO_FONT_SIZE: f32 = 28.0;
const INFO_PADDING: f32 = 8.0;
const SIDE_LABEL_SIZE: f32 = 18.0;
const SIDE_VALUE_SIZE: f32 = 24.0;
const SIDE_PADDING: f32 = 10.0;
const SIDE_MARGIN: f32 = 10.0;
const SIDE_ENTRY_GAP: f32 = 12.0;
const SIDE_TOP: f32 = 250.0;

pub struct View {
    pub scale: f32,
    pub offset: Vec2,
}

pub struct GameMap {
    pub map: Map,
    pub width: f32,
    pub height: f32,
    solids: Vec<Rect>,
}

impl GameMap {
    pub async fn new(path: &str) -> Result<Self, String> {
        let map = load_map(path).await.map_err(|e| format!("Erreur: {}", e))?;

        let tw = map.raw_tiled_map.tilewidth as f32;
        let th = map.raw_tiled_map.tileheight as f32;
        let width = map.raw_tiled_map.width as f32 * tw;
        let height = map.raw_tiled_map.height as f32 * th;

        // Rectangles de collision (en pixels de map)
        let mut solids = Vec::new();
        if let Some(layer) = map.layers.get(COLLISION_LAYER) {
            for y in 0..layer.height {
                for x in 0..layer.width {
                    let idx = (y * layer.width + x) as usize;
                    if layer.data.get(idx).and_then(|t| t.as_ref()).is_some() {
                        solids.push(Rect::new(x as f32 * tw, y as f32 * th, tw, th));
                    }
                }
            }
        }

        Ok(GameMap {
            map,
            width,
            height,
            solids,
        })
    }

    pub fn view(&self) -> View {
        let scale = (screen_width() / self.width).min(screen_height() / self.height);
        let offset = vec2(
            (screen_width() - self.width * scale) / 2.0,
            (screen_height() - self.height * scale) / 2.0,
        );
        View { scale, offset }
    }

    pub fn is_blocked(&self, hitbox: Rect) -> bool {
        // Hors de la map = bloqué
        if hitbox.x < 0.0
            || hitbox.y < 0.0
            || hitbox.right() > self.width
            || hitbox.bottom() > self.height
        {
            return true;
        }
        self.solids.iter().any(|s| s.overlaps(&hitbox))
    }

    pub fn draw(&self, view: &View) {
        let tw = self.map.raw_tiled_map.tilewidth as f32 * view.scale;
        let th = self.map.raw_tiled_map.tileheight as f32 * view.scale;

        for (name, layer) in &self.map.layers {
            // On ne dessine pas le calque de collision
            if name == COLLISION_LAYER {
                continue;
            }
            for y in 0..layer.height {
                for x in 0..layer.width {
                    let idx = (y * layer.width + x) as usize;
                    if let Some(tile) = layer.data.get(idx).and_then(|t| t.as_ref()) {
                        self.map.spr(
                            &tile.tileset,
                            tile.id,
                            Rect::new(
                                view.offset.x + x as f32 * tw,
                                view.offset.y + y as f32 * th,
                                tw,
                                th,
                            ),
                        );
                    }
                }
            }
        }
    }
}

async fn load_map(path: &str) -> Result<Map, Box<dyn std::error::Error>> {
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

pub fn print_information(text: &str) {
    let dims = measure_text(text, None, INFO_FONT_SIZE as u16, 1.0);

    // Background bar
    let bar_height = dims.height + INFO_PADDING * 2.0;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        bar_height,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );

    // Text, centered horizontally
    draw_text(
        text,
        (screen_width() - dims.width) / 2.0,
        INFO_PADDING + dims.offset_y,
        INFO_FONT_SIZE,
        WHITE,
    );
}

pub fn print_side_information(nb_time: &str, explanation: &str) {
    let entries = [("Nb of time", nb_time), ("Explanation", explanation)];

    // Panel width = widest label or value
    let mut content_width: f32 = 0.0;
    for (label, value) in &entries {
        let lw = measure_text(label, None, SIDE_LABEL_SIZE as u16, 1.0).width;
        let vw = measure_text(value, None, SIDE_VALUE_SIZE as u16, 1.0).width;
        content_width = content_width.max(lw).max(vw);
    }

    let panel_w = content_width + SIDE_PADDING * 2.0;
    let entry_h = SIDE_LABEL_SIZE + 2.0 + SIDE_VALUE_SIZE;
    let panel_h = entries.len() as f32 * entry_h
        + (entries.len() as f32 - 1.0) * SIDE_ENTRY_GAP
        + SIDE_PADDING * 2.0;

    let x = screen_width() - panel_w - SIDE_MARGIN;

    // Background
    draw_rectangle(
        x,
        SIDE_TOP,
        panel_w,
        panel_h,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );

    // Entries
    let mut y = SIDE_TOP + SIDE_PADDING;
    for (label, value) in &entries {
        y += SIDE_LABEL_SIZE;
        draw_text(label, x + SIDE_PADDING, y, SIDE_LABEL_SIZE, YELLOW);

        y += 2.0 + SIDE_VALUE_SIZE;
        draw_text(value, x + SIDE_PADDING, y, SIDE_VALUE_SIZE, WHITE);

        y += SIDE_ENTRY_GAP;
    }
}
