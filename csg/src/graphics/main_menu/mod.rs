use nalgebra::Vector2;
use rand::{RngExt, rngs::ThreadRng};
use wgpu::RenderPass;

use crate::{
    graphics::{RenderLayer, UvBox, assets::{gputexture::{GpuTexture, load_texture}, manager::AssetKey}, renderer::Renderer}, prelude::*, utils::UnorderedVec
};

pub const MAX_COINS: usize = 200;
pub struct MainMenuScreen{
    rng: ThreadRng,
    coin_sprite: AssetKey<GpuTexture>,
    falling_coins: UnorderedVec<MAX_COINS, FallingCoin>
} impl MainMenuScreen{
    pub fn create(ren: &mut Renderer) -> GResult<MainMenuScreen>{
        let rng = rand::rng();
        let coin_sprite = ren.asset_manager.create_asset("assets/coin.png", load_texture(ren.gc.clone(), "MMCOIN".into()))?;
        
        Ok(
            MainMenuScreen {
                rng,
                coin_sprite,
                falling_coins: UnorderedVec::new()
            }
        )
    }

    pub fn tick_coins(&mut self, ren: &mut Renderer){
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

            if coin.pos.y > dim.1{
                return false;
            } else if coin.pos.y > -48. && coin.pos.y < dim.1{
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
            return true;
        });
    }

    pub fn frame(&mut self, ren: &mut Renderer, rp: &mut RenderPass){
        self.tick_coins(ren);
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