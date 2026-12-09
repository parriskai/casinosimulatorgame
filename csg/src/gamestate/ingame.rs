use crate::{
    aabb::AABB, audio::{AudioTrack, PlayingTrack}, gamestate::GameStateDelta, graphics::{
        RenderLayer, UvBox, assets::{
            gputexture::{
                GpuTexture,
                load_texture
            },
            manager::AssetKey
        }, hud::Hud, renderer::Renderer, shop::{Shop, ShopItem, ShopKind}, sprite::{
            Sprite,
            SpriteInstance,
            SpriteJSON
        }, textren::{AtlasJSON, Font},
    }, prelude::*, simulation::{
        casino_games::{GameType, RouletteTable, SlotMachine}, npc::DirectionFacing, world::{TILE_SIZE, World},
    }
};

use csg_macros::build_sprite_state_enum;
use nalgebra::Vector2;
use glfw::Key;
use wgpu::RenderPass;

pub const SPRITE_SCALE: f32 = 4./TILE_SIZE;

build_sprite_state_enum!{
    pub enum Player{
        North,
        South,
        East,
        West,
    } -> PlayerJSON
}
pub struct GameRenderer{
    ps: Sprite<PlayerJSON>,
    pi: SpriteInstance<PlayerJSON>,

    hud: Hud,
    slot_machine: AssetKey<GpuTexture>,
    roulette_table: AssetKey<GpuTexture>,
    shop: Shop,
    first_world_frame: bool,

    ambient_audio: PlayingTrack
} impl GameRenderer {
    pub fn create(ren: &mut Renderer) -> GResult<GameRenderer>{
        let atlas  =ren.asset_manager.create_asset("assets/player.png", load_texture(ren.gc.clone(), "PLAYER".into()))?;
        let player_json = ren.asset_manager.create_json_asset("assets/player.json")?;
        let ps = Sprite::create(atlas, player_json);
        let pi = SpriteInstance::create(SPRITE_SCALE, Vector2::zeros(), RenderLayer::Sprites, Player::South);
        let font_texture = ren.asset_manager.create_asset("assets/pixelta.png", load_texture(ren.gc.clone(), "FONT".into()))?;
        let font_json: AtlasJSON = serde_json::from_str(include_str!("../../../generated-assets/pixelta.json")).map_err(|_| GError::GenericErrror)?;
        let font = Font::create(font_json, font_texture);
        let hud_asset = ren.asset_manager.create_asset("assets/hud.png", load_texture(ren.gc.clone(), "HUD".into()))?;
        let shop_bg_asset = ren.asset_manager.create_asset("assets/menu.png", load_texture(ren.gc.clone(), "BOX_BG".into()))?;
        let hud = Hud{asset: hud_asset, size: (800., 64.), pos: (Vector2::new(400.,0.), RenderLayer::Hud), font: font.clone(), buffer: 64. };
        
        let slot_machine = ren.asset_manager.create_asset("assets/slot_machine.png", load_texture(ren.gc.clone(), "SLOT_MACHINE".into()))?;
        //let slot_machine_highlight = ren.asset_manager.create_asset("assets/slot_machine.png", load_texture(ren.gc.clone(), "SLOT_MACHINE".into()))?;
        
        let roulette_table = ren.asset_manager.create_asset("assets/roulette_table.png", load_texture(ren.gc.clone(), "ROULETTE_TABLE".into()))?;
        let carpet = ren.asset_manager.create_asset("assets/carpet-temp-quads.png", load_texture(ren.gc.clone(), "CARPET".into()))?;
        //let roulette_table_highlight = ren.asset_manager.create_asset("assets/roulette_table.png", load_texture(ren.gc.clone(), "ROULETTE_TABLE".into()))?;
        
        let preview_ok = ren.asset_manager.create_asset("assets/preview_ok.png", load_texture(ren.gc.clone(), "PREVIEW_OK".into()))?;
        
        let preview_bad = ren.asset_manager.create_asset("assets/preview_bad.png", load_texture(ren.gc.clone(), "PREVIEW_BAD".into()))?;
        
        let items = vec![
            ShopItem::new(ShopKind::Machine(GameType::Slots(SlotMachine {})), slot_machine, "Slots".to_string(), 300),
            ShopItem::new(ShopKind::Machine(GameType::Roulette(RouletteTable{})), roulette_table, "Roulette".to_string(), 500),
            ShopItem::new(ShopKind::Carpet, carpet, "Carpet".to_string(), 10),
        ];
        
        let shop = Shop::create(items, shop_bg_asset, font, preview_ok, preview_bad);

        let ambient_audio = AudioTrack::create("assets/ambient.ogg").unwrap().play(true, 0.5);
        ambient_audio.pause();

        Ok(
            GameRenderer {
                ps,
                pi,
                hud,
                shop,
                slot_machine,
                roulette_table,
                first_world_frame: true,
                ambient_audio
            }
        )
    }

    pub fn on_resume(&mut self){
        self.ambient_audio.resume();
    }

    pub fn tick(&mut self, ren: &Renderer, world: &mut World) -> GameStateDelta{
        if ren.input_manager.key_down(&Key::Escape){
            self.ambient_audio.pause();
            return GameStateDelta::Pause
        }

        if world.house_money < 0{
            self.ambient_audio.pause();
            return GameStateDelta::GameOver
        }

        let mspeed = 10. * ren.input_manager.get_delta_time() as f32;
        if ren.input_manager.key_down(&Key::Right){
            self.pi.pos.x += mspeed;
            self.pi.state = Player::East;
            println!("plr: {:?}", self.pi.pos)
        } else if ren.input_manager.key_down(&Key::Left){
            self.pi.pos.x -= mspeed;
            self.pi.state = Player::West;
        } else if ren.input_manager.key_down(&Key::Down){
            self.pi.pos.y += mspeed;
            self.pi.state = Player::South;
        } else if ren.input_manager.key_down(&Key::Up){
            self.pi.pos.y -= mspeed;
            self.pi.state = Player::North;
        }

        if ren.input_manager.key_down_for(&Key::Space) == Some(1){
            let height = ren.asset_manager.get_asset_or_default(self.ps.json).unwrap().size().y * SPRITE_SCALE;
            let feet = self.pi.pos + Vector2::new(0., height - 1.);
            world.kick_npc(feet);
        }

        let dim = ren.gc.get_dim();

        world.update(&ren.input_manager, dim);
        self.shop.update(&ren.input_manager, world, dim);

        GameStateDelta::NoChange
    }

    pub fn frame(&mut self, ren: &mut Renderer, rp: &mut RenderPass, world: &mut World){
        let dim = ren.gc.get_dim();
        if ren.input_manager.should_reload_fb || self.first_world_frame{
            ren.atlas_renderer.set_camera(world.view.world_to_cvv(dim));
            self.first_world_frame = false;
        }

        for machine in &world.games{
            let (texture, size) = match machine.kind{
                GameType::Slots(_) => (self.slot_machine, machine.kind.size()),
                GameType::Roulette(_) => (self.roulette_table, machine.kind.size()),
            };
            let machine_pos = machine.pos;
            ren.atlas_renderer.draw_atlas(texture, UvBox::FULL, (machine_pos, machine_pos + size, RenderLayer::Tile));
        }

        let npc_height = ren.asset_manager.get_asset_or_default(self.ps.json).unwrap().size().y * SPRITE_SCALE;
        for npc in &world.npcs{
            let direction_facing = match npc.facing{
                DirectionFacing::North => Player::North,
                DirectionFacing::South=> Player::South,
                DirectionFacing::East => Player::East,
                DirectionFacing::West => Player::West,

            };
            let npc_instance = SpriteInstance::create(SPRITE_SCALE, npc.pos - Vector2::new(0., npc_height - 1.), RenderLayer::Sprites, direction_facing); 
            npc_instance.render(&self.ps, ren);
            let npc_width = ren.asset_manager.get_asset_or_default(self.ps.json).unwrap().size().x * SPRITE_SCALE;
            let net = npc.wallet - npc.start_wallet;
            let text = format!("{}W/{}L {:+}", npc.wins, npc.losses, net);
            let head = world.view.world_to_screen(dim, npc.pos + Vector2::new(npc_width / 2., 1. - npc_height));
            let width = self.hud.font.get_aabb(&text, 0.5, None).size().x;
            self.hud.font.write_text(&text, head - Vector2::new(width / 2., 12.), 0.5, RenderLayer::HudText, &mut ren.atlas_renderer);

        }
        
        world.grid.render(rp);
        self.pi.render(&self.ps, ren);

        self.hud.draw(&mut ren.atlas_renderer, dim, world);
        self.shop.draw(ren,dim, world);
    } 
}
