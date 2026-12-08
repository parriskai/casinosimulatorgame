use nalgebra::Vector2;

use crate::graphics::button::Button;

pub struct ButtonStack{
    buttons: Vec<Button>,
    pos: Vector2<f32>,
    spacing: f32
}