use nalgebra::Vector2;

use crate::aabb::AABB;

pub enum Align{
    NorthWest, North, NorthEast,
         West, Center,     East,
    SouthWest, South, SouthEast
} impl Align{
    pub fn get_offset(&self, content: AABB, within: AABB) -> Vector2<f32>{

        match self{
            Align::NorthWest => Vector2::new(left_x(&content, &within),   top_y(&content, &within)),
            Align::North     => Vector2::new(center_x(&content, &within), top_y(&content, &within)),
            Align::NorthEast => Vector2::new(right_x(&content, &within),  top_y(&content, &within)),
            Align::West      => Vector2::new(left_x(&content, &within),   center_y(&content, &within)),
            Align::Center    => Vector2::new(center_x(&content, &within), center_y(&content, &within)),
            Align::East      => Vector2::new(right_x(&content, &within),  center_y(&content, &within)),
            Align::SouthWest => Vector2::new(left_x(&content, &within),   bottom_y(&content, &within)),
            Align::South     => Vector2::new(center_x(&content, &within), bottom_y(&content, &within)),
            Align::SouthEast => Vector2::new(right_x(&content, &within),  bottom_y(&content, &within)),
        }
    }
}

#[inline(always)]
fn left_x(content: &AABB, within: &AABB) -> f32 {within.min.x - content.min.x}
#[inline(always)]
fn center_x(content: &AABB, within: &AABB) -> f32 {(within.max.x + within.min.x - content.max.x - content.min.x) / 2.}
#[inline(always)]
fn right_x(content: &AABB, within: &AABB) -> f32 {within.max.x - content.max.x + content.min.x}

#[inline(always)]
fn top_y(content: &AABB, within: &AABB) -> f32 {within.min.y - content.min.y}
#[inline(always)]
fn center_y(content: &AABB, within: &AABB) -> f32 {(within.max.y + within.min.y - content.max.y - content.min.y) / 2.}
#[inline(always)]
fn bottom_y(content: &AABB, within: &AABB) -> f32 {within.max.y - content.max.y + content.min.y}
