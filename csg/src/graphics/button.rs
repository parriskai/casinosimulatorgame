use nalgebra::Vector2;

use crate::{aabb::AABB, alignment::Align, errors::GResult, graphics::{RenderLayer, assets::{gputexture::load_texture, manager::AssetKey}, box_bg::BoxBg, renderer::Renderer, textren::{AtlasJSON, Font}}};

pub enum ButtonState{
    Normal,
    Hover
}

pub struct Button{
    font: Font,
    text: String,
    text_aabb: AABB,
    alignment: Align,
    text_pos: Vector2<f32>,
    text_scale: f32,

    box_bg: BoxBg,
    box_bg_highlighted: BoxBg,
    pos: Vector2<f32>,
    size: (u32, u32),
    esize: Vector2<f32>,
    layer: (RenderLayer, RenderLayer),
    scale: f32,

    state: ButtonState,
} impl Button{
    pub fn create(ren: &mut Renderer, pos: Vector2<f32>, size: Vector2<f32>, scale: (f32, f32), layer: (RenderLayer, RenderLayer), text: String, alignment: Align) -> GResult<Button>{
        let (scale, text_scale) = scale;
        let size = size / 16. / scale;
        let size = (size.x as u32, size.y as u32);
        let esize = Vector2::new(size.0 as f32, size.1 as f32) * 16. * scale;

        let bb_atlas = ren.asset_manager.create_asset(
            "assets/box_bg_green.png", 
            load_texture(ren.gc.clone(), "box_bg_green".into()))?;

        
        let bb_atlas_highlighted = ren.asset_manager.create_asset(
            "assets/box_bg_green_highlighted.png", 
            load_texture(ren.gc.clone(), "box_bg_green_highlighted".into()))?;
        
        let bb_json = ren.asset_manager.create_json_asset("assets/3x3_box_bg.json")?;

        let box_bg = BoxBg::create(bb_atlas, bb_json);

        let box_bg_highlighted = BoxBg::create(bb_atlas_highlighted, bb_json);

        let f_atlas = ren.asset_manager.create_asset(
            "assets/pixelta.png", 
            load_texture(ren.gc.clone(), "pixelta".into()))?;
        
        let f_json_key: AssetKey<AtlasJSON> = ren.asset_manager.create_json_asset("assets/pixelta.json")?;
        let f_json: AtlasJSON = ren.asset_manager.get_asset(f_json_key).unwrap().clone();

        let font = Font::create(f_json, f_atlas);
        let text_aabb = font.get_aabb(&text, text_scale, None);
        let text_pos = alignment.get_offset(text_aabb, AABB::min_size(pos, esize));
        
        Ok(
            Button{
                box_bg,
                box_bg_highlighted,
                pos,
                size,
                esize,
                scale,
                layer,
                state: ButtonState::Normal,
                font,
                text,
                text_aabb,
                alignment,
                text_pos,
                text_scale
            }
        )
    }

    pub fn get_esize(&self) -> Vector2<f32>{self.esize}

    pub fn set_pos(&mut self, pos: Vector2<f32>){
        self.pos = pos;
        println!("{pos:?}");
        self.text_pos = self.alignment.get_offset(self.text_aabb, AABB::min_size(self.pos, self.esize));
    }

    pub fn set_size(&mut self, size: Vector2<f32>){
        let size = size / 16. / self.scale;
        self.size = (size.x as u32, size.y as u32);
        self.esize = Vector2::new(self.size.0 as f32, self.size.1 as f32) * 16. * self.scale;

        self.text_aabb = self.font.get_aabb(&self.text, self.text_scale, None);
        self.text_pos = self.alignment.get_offset(self.text_aabb, AABB::min_size(self.pos, self.esize));
    }

    pub fn set_scale(&mut self, scale: (f32, f32)){
        (self.scale, self.text_scale) = scale;

        self.set_size(self.esize);
    }

    pub fn set_layer(&mut self, layer: (RenderLayer, RenderLayer)){
        self.layer = layer;
    }

    pub fn set_text(&mut self, text: String){
        self.text = text;
        self.text_aabb = self.font.get_aabb(&self.text, self.text_scale, None);
        self.text_pos = self.alignment.get_offset(self.text_aabb, AABB::min_size(self.pos, self.esize));
    }

    pub fn set_alignment(&mut self, alignment: Align){
        self.text_pos = self.alignment.get_offset(self.text_aabb, AABB::min_size(self.pos, self.esize));
    }

    pub fn tick(&mut self, ren: &Renderer) -> bool{
        let cur = ren.input_manager.cursor();

        if cur.x >= self.pos.x && cur.x < self.pos.x + self.esize.x && cur.y >= self.pos.y && cur.y < self.pos.y + self.esize.y{
            self.state = ButtonState::Hover;

            ren.input_manager.mouse_down(&glfw::MouseButton::Button1)
        } else {
            self.state = ButtonState::Normal;
            false
        }
    }

    pub fn frame(&self, ren: &mut Renderer){
        let _ = match self.state{
            ButtonState::Normal => self.box_bg.draw((self.pos, self.layer.0), self.size, self.scale, ren),
            ButtonState::Hover => self.box_bg_highlighted.draw((self.pos, self.layer.0), self.size, self.scale, ren)
        };

        self.font.write_text(&self.text, self.text_pos - self.text_aabb.min, self.text_scale, self.layer.1, &mut ren.atlas_renderer);
    }
}