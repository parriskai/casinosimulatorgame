use nalgebra::Vector2;
use rand::{RngExt, rngs::ThreadRng};
use wgpu::{RenderPass, naga::AtomicFunction::Min};

use crate::{
    aabb::AABB, alignment::Align, audio::{AudioTrack, PlayingTrack, SoundArray}, gamestate::GameStateDelta, graphics::{RenderLayer, UvBox, assets::{gputexture::{GpuTexture, load_texture}, manager::AssetKey}, button::Button, buttonstack::ButtonStack, renderer::Renderer}, prelude::*, utils::UnorderedVec
};

#[derive(Debug, Clone, Copy)]
enum ButtonID{
    NewGame,
    LoadGame,
    Settings,
    Quit
}

pub const MAX_COINS: usize = 300;
pub struct MainMenuScreen{
    rng: ThreadRng,
    coin_sprite: AssetKey<GpuTexture>,
    falling_coins: UnorderedVec<MAX_COINS, FallingCoin>,

    main_theme: PlayingTrack,
    buttons: ButtonStack<ButtonID>,
} impl MainMenuScreen{
    pub fn create(ren: &mut Renderer) -> GResult<MainMenuScreen>{
        let rng = rand::rng();
        let coin_sprite = ren.asset_manager.create_asset("assets/coin.png", load_texture(ren.gc.clone(), "MMCOIN".into()))?;
        let main_theme = AudioTrack::create("assets/MainTheme.ogg").unwrap().play(true, 1.0);

        let dim = ren.gc.get_dim();
        
        let new_game = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "New Game".into(), Align::Center)?;
        
        let load_game = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Load Game".into(), Align::Center)?;
        
        let settings = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Settings".into(), Align::Center)?;
        
        let quit = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Quit".into(), Align::Center)?;
        
        let dvec = Vector2::new(dim.0 as f32, dim.1 as f32);
        let size = dvec.component_div(&Vector2::new(3.0, 2.0));
        let aabb = AABB::min_size(Vector2::zeros(), size);
        let screen_aabb=  AABB::min_size(Vector2::zeros(), dvec);

        let buttons = ButtonStack::create(
            vec![
                (new_game, ButtonID::NewGame), 
                (load_game, ButtonID::LoadGame), 
                (settings, ButtonID::Settings), 
                (quit, ButtonID::Quit)
            ], 
            Align::Center.get_offset(aabb, screen_aabb), 
            size, 
            dim.1 as f32 / 50., 
            (1.5, 0.015)
        );
        Ok(
            MainMenuScreen {
                rng,
                coin_sprite,
                falling_coins: UnorderedVec::new(),
                main_theme,
                buttons,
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
            let dvec = Vector2::new(dim.0 as f32, dim.1 as f32);

            self.buttons.set_spacing(dim.1 as f32 / 50.);
            let size = dvec.component_div(&Vector2::new(3.0, 2.0));
            let aabb = AABB::min_size(Vector2::zeros(), size);
            let screen_aabb=  AABB::min_size(Vector2::zeros(), dvec);

            self.buttons.set_pos(Align::Center.get_offset(aabb, screen_aabb)); 
            self.buttons.set_size(size);
        }
        
        if let Some(button) = self.buttons.tick(ren){
            self.main_theme.pause();
            match button{
                ButtonID::NewGame => return GameStateDelta::CreateGame,
                ButtonID::LoadGame  => return GameStateDelta::StartGame,
                ButtonID::Quit => return GameStateDelta::Quit,
                _ => {}
            }
        }
        GameStateDelta::NoChange
    }

    pub fn frame(&mut self, ren: &mut Renderer, rp: &mut RenderPass){
        self.render_coins(ren);
        self.buttons.render(ren);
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