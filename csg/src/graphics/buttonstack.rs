use nalgebra::Vector2;
use tracing::span;
use wgpu::naga::compact::KeepUnused::No;

use crate::graphics::{button::Button, renderer::Renderer};

const MIN_BUTTON_SIZE: f32 = 32.0;
const MIN_BUTTON_SPACING: f32 = 1.0;

pub struct ButtonStack<T>{
    buttons: Vec<(Button, T)>,
    pos: Vector2<f32>,
    size: Vector2<f32>,
    spacing: f32,
    bscale: (f32, f32)
} impl<T: Clone> ButtonStack<T>{
    pub fn create(mut buttons: Vec<(Button, T)>, pos: Vector2<f32>, size: Vector2<f32>, spacing: f32, bscale: (f32, f32)) -> ButtonStack<T>{
        let n_buttons = buttons.len();
        let (size, spacing) = Self::make_size_spacing_valid(n_buttons, size, spacing);

        let button_size = (size.y - spacing * (n_buttons - 1) as f32) / (n_buttons as f32);
        
        for (i, (button, _marker)) in buttons.iter_mut().enumerate(){
            button.set_pos(Vector2::new(pos.x, pos.y + (spacing + button_size) * i as f32));
            button.set_size(Vector2::new(size.x, button_size));
            button.set_scale((bscale.0, bscale.1 * button_size));
        }

        ButtonStack {
            buttons, 
            pos, 
            size, 
            spacing,
            bscale
        }
    }

    pub fn make_size_spacing_valid(n_buttons: usize, mut size: Vector2<f32>, mut spacing: f32) -> (Vector2<f32>, f32){
        if spacing < MIN_BUTTON_SPACING {
            tracing::warn!("To small spacing between buttons. Increasing!");
            spacing = MIN_BUTTON_SPACING;
        }

        if (size.y - spacing * (n_buttons - 1) as f32) / (n_buttons as f32) < MIN_BUTTON_SIZE{
            tracing::warn!("Too much space between buttons!");

            if (size.y - MIN_BUTTON_SPACING * (n_buttons - 1) as f32) / (n_buttons as f32) < MIN_BUTTON_SIZE{
                tracing::warn!("Not enough room for buttons, increasing size!");

                spacing = MIN_BUTTON_SPACING;
                size.y = MIN_BUTTON_SPACING * (n_buttons - 1) as f32 + MIN_BUTTON_SIZE * n_buttons as f32;
            } else {
                tracing::warn!("Reducing button spacing!");
                spacing = (size.y - MIN_BUTTON_SIZE * n_buttons as f32) / (n_buttons - 1) as f32;
            }
        }

        (size, spacing)
    }

    pub fn set_pos(&mut self, pos: Vector2<f32>){
        self.pos = pos;

        let n_buttons = self.buttons.len();
        let button_size = (self.size.y - self.spacing * (n_buttons - 1) as f32) / (n_buttons as f32);

        for (i, (button, _marker)) in self.buttons.iter_mut().enumerate(){
            button.set_pos(Vector2::new(pos.x, pos.y + (self.spacing + button_size) * i as f32));
        }
    }

    pub fn set_size(&mut self, size: Vector2<f32>){
        let n_buttons = self.buttons.len();
        (self.size, self.spacing) = Self::make_size_spacing_valid(n_buttons, size, self.spacing);

        let button_size = (self.size.y - self.spacing * (n_buttons - 1) as f32) / (n_buttons as f32);
        
        for (i, (button, _marker)) in self.buttons.iter_mut().enumerate(){
            button.set_pos(Vector2::new(self.pos.x, self.pos.y + (self.spacing + button_size) * i as f32));
            button.set_size(Vector2::new(self.size.x, button_size));
            button.set_scale((self.bscale.0, self.bscale.1 * button_size));
        }
    }

    pub fn set_spacing(&mut self, spacing: f32){
        let n_buttons = self.buttons.len();
        (self.size, self.spacing) = Self::make_size_spacing_valid(n_buttons, self.size, spacing);

        let button_size = (self.size.y - self.spacing * (n_buttons - 1) as f32) / (n_buttons as f32);
        
        for (i, (button, _marker)) in self.buttons.iter_mut().enumerate(){
            button.set_pos(Vector2::new(self.pos.x, self.pos.y + (self.spacing + button_size) * i as f32));
            button.set_size(Vector2::new(self.size.x, button_size));
            button.set_scale((self.bscale.0, self.bscale.1 * button_size));
        }
    }

    pub fn set_bscale(&mut self, bscale: (f32, f32)){
        let n_buttons = self.buttons.len();
        let button_size = (self.size.y - self.spacing * (n_buttons - 1) as f32) / (n_buttons as f32);
        
        for (i, (button, _marker))in self.buttons.iter_mut().enumerate(){
            button.set_scale((self.bscale.0, self.bscale.1 * button_size));
        }
    }

    pub fn tick(&mut self, ren: &Renderer) -> Option<T>{
        for (button, marker) in &mut self.buttons{
            if button.tick(ren){
                return Some(marker.clone())
            }
        }
        None
    }

    pub fn render(&mut self, ren: &mut Renderer){
        for (button, _marker) in &mut self.buttons{
            button.frame(ren);
        }
    }
}