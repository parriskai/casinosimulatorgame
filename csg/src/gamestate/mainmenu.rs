use nalgebra::Vector2;
use rand::{RngExt, rngs::ThreadRng};
use wgpu::{RenderPass, naga::AtomicFunction::Min};

use crate::{
    alignment::Align, audio::{AudioTrack, PlayingTrack, SoundArray}, gamestate::GameStateDelta, graphics::{RenderLayer, UvBox, assets::{gputexture::{GpuTexture, load_texture}, manager::AssetKey}, button::Button, renderer::Renderer}, prelude::*, utils::UnorderedVec
};

pub const MAX_COINS: usize = 300;
pub struct MainMenuScreen{
    rng: ThreadRng,
    coin_sprite: AssetKey<GpuTexture>,
    falling_coins: UnorderedVec<MAX_COINS, FallingCoin>,

    main_theme: PlayingTrack,
    new_game: Button,
} impl MainMenuScreen{
    pub fn create(ren: &mut Renderer) -> GResult<MainMenuScreen>{
        let rng = rand::rng();
        let coin_sprite = ren.asset_manager.create_asset("assets/coin.png", load_texture(ren.gc.clone(), "MMCOIN".into()))?;
        let main_theme = AudioTrack::create("assets/MainTheme.ogg").unwrap().play(true, 1.0);

        let dim = ren.gc.get_dim();
        let c2c= ((dim.0 * dim.0 + dim.1 * dim.1) as f32).sqrt();
        println!("{c2c:?}");
        
        let new_game = Button::create(
            ren, 
            Vector2::new(500., 500.), 
            Vector2::new(350., 100.) / 2691.572 * c2c, 
            (1.5, 1.5 / 2691.572 * c2c),
            (RenderLayer::Hud, RenderLayer::HudText), "New Game".into(), Align::Center)?;

        Ok(
            MainMenuScreen {
                rng,
                coin_sprite,
                falling_coins: UnorderedVec::new(),
                main_theme,
                new_game,
            }
        )
    }

    pub fn tick_coins(&mut self, ren: &Renderer){
        let dim= ren.gc.get_dim();
        let dim = (dim.0 as f32, dim.1 as f32);

        while !self.falling_coins.is_full() && self.rng.random_range(0. ..= 1.) > 0.025{
            self.falling_coins.push(
                FallingCoin::new(
                    self.rng.random_range(0. .. dim.0),
                    self.rng.random_range(-dim.1 .. 0.),
                    self.rng.random_range(-50. .. 50.),
                    self.rng.random_range(100. .. 500.)
                )
            );
        }

        let dt = ren.input_manager.get_delta_time() as f32;

        self.falling_coins.retain(|coin| {
            coin.vel += Vector2::new(0., 9.8) * dt * 20.;

            if coin.pos.y > 100.{
                if (coin.pos.x < dim.0 / 8.) || (coin.pos.x > dim.0 / 2. && coin.pos.x < dim.0 * 7. / 8.){
                    coin.vel.x += dt * coin.pos.y.min(500.);
                } else {
                    coin.vel.x -= dt * coin.pos.y.min(500.);
                }
            }

            if coin.vel.x > 250.{coin.vel.x = 250.;}
            if coin.vel.y > 1000.{coin.vel.y = 1000.;}

            coin.pos += coin.vel * dt;

            return coin.pos.y <= dim.1;
        });
    }

    fn render_coins(&self, ren: &mut Renderer){
        for coin in &self.falling_coins{
            ren.atlas_renderer.draw_atlas(
                self.coin_sprite, 
                UvBox::FULL,
                (
                    coin.pos,
                    coin.pos + Vector2::new(48., 48.),
                    RenderLayer::CoinsFalling
                )
            );
        }
    }

    pub fn on_resume(&mut self){
        self.main_theme.resume();
    }

    pub fn tick(&mut self, ren: &Renderer) -> GameStateDelta{
        self.tick_coins(ren);

        if ren.input_manager.should_reload_fb{
            let dim = ren.gc.get_dim();
            let c2c= ((dim.0 * dim.0 + dim.1 * dim.1) as f32).sqrt();

            self.new_game.set_size(Vector2::new(350., 100.) / 2691.572 * c2c); 
            self.new_game.set_scale((1.5, 1.5 / 2691.572 * c2c));
            self.new_game.set_pos(Vector2);
        }
        
        if self.new_game.tick(ren){
            return GameStateDelta::Pause
        }

        if ren.input_manager.key_down(&glfw::Key::Enter){
            self.main_theme.pause();
            GameStateDelta::Pause
        } else {
            GameStateDelta::NoChange
        }
    }

    pub fn frame(&mut self, ren: &mut Renderer, rp: &mut RenderPass){
        self.render_coins(ren);
        self.new_game.frame(ren);
    }
}

struct FallingCoin{
    pos: Vector2<f32>,
    vel: Vector2<f32>
} impl FallingCoin{
    fn new(x: f32, y: f32, vx: f32, vy: f32) -> FallingCoin{
        FallingCoin { pos: Vector2::new(x, y), vel: Vector2::new(vx, vy) }
    }
}