use nalgebra::Vector2;
use crate::simulation::{
    world::{World, Money, View, TILE_SIZE},
    casino_games::{GameType, CasinoGame, overlaps},
    chunkmanager::Tile,
};
use crate::graphics::{
    RenderLayer, UvBox, 
    assets::{gputexture::GpuTexture, manager::AssetKey},
    textren::Font,
    renderer::Renderer,
    input_mgr::InputManager,
};
use glfw::{MouseButton};

pub enum ShopKind{
    Machine(GameType),
    Carpet,
}impl ShopKind{
    pub fn size(&self) -> Vector2<f32>{
        match self{
            ShopKind::Machine(game_type) => game_type.size(),
            ShopKind::Carpet => Vector2::new(1., 1.),
        }
    }
}

pub struct Shop{
    items: Vec<ShopItem>,
    selected: Option<usize>,
    was_down: bool,
    font: Font,
    bg: AssetKey<GpuTexture>,
    preview_ok: AssetKey<GpuTexture>,
    preview_bad: AssetKey<GpuTexture>,
    scale: f32,
    button_size: f32,
}impl Shop{
    pub fn create(items: Vec<ShopItem>, bg: AssetKey<GpuTexture>, font: Font, preview_ok: AssetKey<GpuTexture>, preview_bad: AssetKey<GpuTexture>)->Self{
        Self{
            items: items,
            selected: None,
            was_down: false,
            font: font,
            bg: bg,
            preview_ok: preview_ok,
            preview_bad: preview_bad,
            scale: 7.,
            button_size: 90.,
        }
    }
    
    pub fn update(&mut self, input_manager: &InputManager, world: &mut World, screen: (u32, u32)){
        let down = input_manager.mouse_down(&MouseButton::Button1);

        let clicked = !self.was_down && down;

        self.was_down = down;

        if !clicked{
            return;
        }
        
        let cursor = input_manager.cursor();

        for (i, item) in self.items.iter().enumerate(){
            let corners = self.button_rect(i, screen);
            let inside = (cursor.x > corners.0.x && cursor.x < corners.1.x) && (cursor.y > corners.0.y && cursor.y < corners.1.y);
            if inside{
                if world.house_money >= item.cost{
                    //
                    self.selected = Some(i);
                }
                return;
            }
        }
        let panel = self.panel_rect(screen);
        let on_panel = (cursor.x > panel.0.x && cursor.x < panel.1.x) && (cursor.y > panel.0.y && cursor.y < panel.1.y);
        if on_panel{
            self.selected = None;
            return;
        }
        let Some(i) = self.selected else {return};
        let Some(tile) = View::screen_to_tile(&world.view,screen, input_manager.cursor()) else {return};
        let item = &self.items[i];
        if world.house_money < item.cost{
            return;
        }

        match &item.kind{
            ShopKind::Machine(game_type) => {
                let Some(access) = world.can_place_machine(tile, game_type.size()) else {return};
                world.house_money -= item.cost;
                world.games.push(CasinoGame::new(tile, game_type.clone(), access));
            }
            ShopKind::Carpet => {
                if !world.can_place_carpet(tile){return;}
                world.house_money -= item.cost;
                world.grid.set_tile(tile.x as i32, tile.y as i32, Tile::Carpet(0));
            }
        }
        self.selected = None
    }

    fn button_rect(&self, i: usize, screen: (u32, u32)) -> (Vector2<f32>, Vector2<f32>){
        let width = 32. * self.scale;
        let h = 16. * self.scale;
        let left = screen.0 as f32 - width;
        let top = 80.;
        let gap = 10.;
        let x = left + (width - self.button_size)/2.;
        let y = top + h + gap + i as f32 * (self.button_size + gap + 30.);
        (Vector2::new(x,y),
        Vector2::new(self.button_size + x, self.button_size + y))
    }
    fn panel_rect(&self, screen:(u32, u32))->(Vector2<f32>,Vector2<f32>){
        let width = 32. * self.scale;
        let left = screen.0 as f32 - width;
        let top = 80.;
        (Vector2::new(left, top), Vector2::new(screen.0 as f32, screen.1 as f32))
    }

    pub fn draw(&self, ren: &mut Renderer, screen: (u32, u32), world: &World){ 
        let width = 32. * self.scale;
        let h = 16. * self.scale;
        let left = screen.0 as f32 - width;
        let top = 80.;
        let bottom = screen.1 as f32;
        ren.atlas_renderer.draw_atlas(
            self.bg,
            UvBox{u0: 0., u1: 1., v0: 0., v1: 0.5},
            (
                Vector2::new(left, top),
                Vector2::new(left + width, top + h),
                RenderLayer::Hud,
            ),
        );
        ren.atlas_renderer.draw_atlas(
            self.bg,
            UvBox{u0: 1., u1: 0., v0: 1., v1: 0.5},
            (
                Vector2::new(left, top + h),
                Vector2::new(left + width, (bottom)/2.),
                RenderLayer::Hud,
            ),
        );
        ren.atlas_renderer.draw_atlas(
            self.bg,
            UvBox{u0: 1., u1: 0., v0: 2., v1: 0.},
            (
                Vector2::new(left, bottom/2. ),
                Vector2::new(left + width, bottom - h),
                RenderLayer::Hud,
            ),
        );
        for (i, shop_item) in self.items.iter().enumerate(){
            let size = ren.asset_manager.get_asset(shop_item.icon).map(|t| t.texture.size());
            if size == None{
                continue;
            }
            let mut corners = self.button_rect(i, screen);
            let price = format!("{}", shop_item.cost);
            let price_width = self.font.get_aabb(&price, 0.5, None).size().x;
            let price_pos = Vector2::new((corners.0.x + corners.1.x - price_width) / 2., corners.1.y + 4.);
            self.font.write_text(&price, price_pos, 0.5, RenderLayer::HudText, &mut ren.atlas_renderer);
            if self.selected == Some(i){
                let grow = Vector2::new(8., 8.);
                corners.1 += grow;
            }
            ren.atlas_renderer.draw_atlas(
                shop_item.icon,
                UvBox::FULL,
                (
                    corners.0,
                    corners.1,
                    RenderLayer::HudText,
                ),
            );
        }
        let Some(i) = self.selected else{
            return
        };
        let cursor = ren.input_manager.cursor();
        let panel= self.panel_rect(screen);
        if cursor.x > panel.0.x && cursor.y > panel.0.y{
            return;
        }
        let Some(tile) = View::screen_to_tile(&world.view, screen, cursor) else {
            return
        };
        let item = &self.items[i];
        let size = item.kind.size();

        let overlay = if Self::can_place(item, tile, world){
            self.preview_ok
        }else{
            self.preview_bad
        };
        ren.atlas_renderer.draw_atlas(
            overlay,
            UvBox::FULL,
            (tile, tile + size, RenderLayer::Sprites),
        );

    }
    pub fn can_place(item: &ShopItem, tile: Vector2<f32>, world: &World)-> bool{
        match &item.kind{
            ShopKind::Machine(game_type) => world.can_place_machine(tile, item.kind.size()).is_some(),
            ShopKind::Carpet => world.can_place_carpet(tile),
        }
    }
}

pub struct ShopItem{
    kind: ShopKind,
    icon: AssetKey<GpuTexture>,
    //icon_glow: AssetKey<GpuTexture>,
    name: String,
    cost: Money,
}impl ShopItem{
    pub fn new(kind: ShopKind, icon: AssetKey<GpuTexture>,name: String, cost: Money) -> Self{
        Self{
            kind: kind,
            icon: icon,
            name: name,
            cost: cost,
        }
    }
}

