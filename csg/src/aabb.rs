use nalgebra::Vector2;

use crate::graphics::{RenderLayer, linerenderer::LineRenderer};

#[derive(Clone, Copy, Debug)]
pub struct AABB{
    pub min: Vector2<f32>,
    pub max: Vector2<f32>
} impl AABB{
    pub fn zero() -> AABB{
        AABB{
            min: Vector2::zeros(),
            max: Vector2::zeros()
        }
    }

    pub fn min_size(min: Vector2<f32>, size: Vector2<f32>) -> AABB{
        AABB {
            min, 
            max: min + size
        }
    }

    pub fn union(&mut self, aabb: AABB){
        self.min = self.min.inf(&aabb.min);
        self.max = self.max.sup(&aabb.max);
    }

    pub fn size(&self) -> Vector2<f32>{
        self.max - self.min
    }

    pub fn shifted(&self, offset: Vector2<f32>) -> AABB{
        AABB{min: self.min + offset, max: self.max + offset}
    }

    pub fn draw_debug_box(&self, lr: &mut LineRenderer, color: [f32; 4]){
        lr.draw_polyline(
            &[self.min, Vector2::new(self.max.x, self.min.y), self.max, Vector2::new(self.min.x, self.max.y), self.min], &[color; 5], RenderLayer::Debug);
    }
}