use crate::{
    graphics::{
        RenderLayer,
        UvBox,
        assets::{
            AssetDefault,
            DefaultAsset,
            JsonLoadable,
            ReloadableAsset,
            gputexture::GpuTexture,
            manager::AssetKey
        },
        renderer::Renderer
    },
    prelude::*
};
use nalgebra::Vector2;
use serde::Deserialize;


#[derive(Debug, Clone, Copy, Deserialize, Default)]
pub struct BoxBgJSON{
    size: [f32; 2],
    
    nw: UvBox,
    n:  UvBox,
    ne: UvBox,

    w: UvBox,
    c: UvBox,
    e: UvBox,

    sw: UvBox,
    s:  UvBox,
    se: UvBox
} impl ReloadableAsset for BoxBgJSON{
    fn reload(&mut self, data: &[u8]) -> GResult<()> {
        match Self::load(data){
            Ok(data) => {
                let _ = std::mem::replace(self, data);
                Ok(())
            }
            Err(e) => {
                let _ = std::mem::replace(self, <BoxBgJSON as DefaultAsset>::default());
                Err(e)
            }
        }
    }
}
impl DefaultAsset for BoxBgJSON{
    fn default() -> Self {
        BoxBgJSON{size: [16.,16.], .. Default::default()}
    }
}
inventory::submit!(AssetDefault::create::<BoxBgJSON>());

pub struct BoxBg{
    atlas: AssetKey<GpuTexture>,
    json: AssetKey<BoxBgJSON>
} impl BoxBg{
    pub fn create(atlas: AssetKey<GpuTexture>, json: AssetKey<BoxBgJSON>) -> BoxBg{
        BoxBg {
            atlas,
            json
        }
    }

    pub fn draw(&self, pos: (Vector2<f32>, RenderLayer), size: (u32, u32), pixel_scale: f32, ren: &mut Renderer) -> GResult<()> {
        if size.0 < 2 || size.1 < 2 {
            return Err(GError::GenericErrror);
        }

        let json = ren.asset_manager
            .get_asset_or_default(self.json)
            .ok_or(GError::GenericErrror)?;

        let piece_size = Vector2::from(json.size)
            .component_mul(&Vector2::new(pixel_scale, pixel_scale));

        let (pos, layer) = pos;
        let (width, height) = size;

        let ar = &mut ren.atlas_renderer;

        // Corners
        ar.draw_atlas(self.atlas, json.nw, (pos, pos + piece_size, layer));

        ar.draw_atlas(
            self.atlas,
            json.ne,
            (
                pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, 0.0)),
                pos + piece_size.component_mul(&Vector2::new(width as f32, 1.0)),
                layer,
            ),
        );

        ar.draw_atlas(
            self.atlas,
            json.sw,
            (
                pos + piece_size.component_mul(&Vector2::new(0.0, height as f32 - 1.0)),
                pos + piece_size.component_mul(&Vector2::new(1.0, height as f32)),
                layer,
            ),
        );

        ar.draw_atlas(
            self.atlas,
            json.se,
            (
                pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, height as f32 - 1.0)),
                pos + piece_size.component_mul(&Vector2::new(width as f32, height as f32)),
                layer,
            ),
        );

        // Horizontal edges
        if width > 2 {
            ar.draw_repeated_atlas(
                self.atlas,
                json.n,
                (
                    pos + piece_size.component_mul(&Vector2::new(1.0, 0.0)),
                    pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, 1.0)),
                    layer,
                ),
                (width as f32 - 2.0, 1.0),
            );

            ar.draw_repeated_atlas(
                self.atlas,
                json.s,
                (
                    pos + piece_size.component_mul(&Vector2::new(1.0, height as f32 - 1.0)),
                    pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, height as f32)),
                    layer,
                ),
                (width as f32 - 2.0, 1.0),
            );
        }

        // Vertical edges
        if height > 2 {
            ar.draw_repeated_atlas(
                self.atlas,
                json.w,
                (
                    pos + piece_size.component_mul(&Vector2::new(0.0, 1.0)),
                    pos + piece_size.component_mul(&Vector2::new(1.0, height as f32 - 1.0)),
                    layer,
                ),
                (1.0, height as f32 - 2.0),
            );

            ar.draw_repeated_atlas(
                self.atlas,
                json.e,
                (
                    pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, 1.0)),
                    pos + piece_size.component_mul(&Vector2::new(width as f32, height as f32 - 1.0)),
                    layer,
                ),
                (1.0, height as f32 - 2.0),
            );
        }

        // Center
        if width > 2 && height > 2 {
            ar.draw_repeated_atlas(
                self.atlas,
                json.c,
                (
                    pos + piece_size,
                    pos + piece_size.component_mul(&Vector2::new(width as f32 - 1.0, height as f32 - 1.0)),
                    layer,
                ),
                (width as f32 - 2.0, height as f32 - 2.0),
            );
        }

        Ok(())
    }
}