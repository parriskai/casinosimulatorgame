use nalgebra::Vector2;
use super::{
    world::Money,
};
use crate::gamestate::ingame::SPRITE_SCALE;

const CHEAT_BONUS: f64 = 0.15;

pub struct CasinoGame{
    pub pos: Vector2<f32>,
    pub kind: GameType,
    pub win_chance: f64,
    pub occupied: bool,
    pub time_to_play: f32,
    pub access: (i32, i32),
}

#[derive(Clone)]
pub enum GameType{
    Slots(SlotMachine),
    Roulette(RouletteTable),
}impl GameType{
    fn win_chance(&self) -> f64{
        match self{
            GameType::Slots(_) => 0.45,
            GameType::Roulette(_) => 18./37.,
        }
    }
    pub fn size(&self) -> Vector2<f32>{
        match self{
            GameType::Slots(_) => Vector2::new(18. * SPRITE_SCALE, 24. * SPRITE_SCALE),
            GameType::Roulette(_) => Vector2::new(40.* SPRITE_SCALE, 24. * SPRITE_SCALE),
        }
    }
    fn cheat_bonus(&self) -> f64{
        match self{
            GameType::Slots(_) => 0.15,
            GameType::Roulette(_) => 0.10,
        }
    }
    fn payout(&self, bet: i64) -> i64{
        match self{
            GameType::Slots(_) => bet * 2,
            GameType::Roulette(_) => bet * 2,
        }
    }
}

pub enum Outcome{
    Win(Money),
    Lose,
}

#[derive(Clone)]
pub struct SlotMachine{
}
#[derive(Clone)]
pub struct RouletteTable{
}

impl CasinoGame{
    pub fn play(&mut self, bet: Money, cheating: bool) -> Outcome{
        let mut chance= self.win_chance;
        if cheating {
            chance += self.kind.cheat_bonus();
        }
        if rand::random_bool(chance){
            Outcome::Win(self.kind.payout(bet))
        }else{
            Outcome::Lose
        }

    }
    pub fn new(pos: Vector2<f32>, kind: GameType, access: (i32, i32)) -> Self{
        let win_chance = kind.win_chance();
        Self{
            pos: pos,
            kind: kind,
            win_chance: win_chance,
            occupied: false,
            time_to_play: 3.0,
            access: access,
        }
    }
}
impl SlotMachine{
}
impl RouletteTable{
}


pub fn overlaps(pos_1: Vector2<f32>, size_1: Vector2<f32>, pos_2: Vector2<f32>, size_2: Vector2<f32>)-> bool{
    let max_1 = pos_1 + size_1;
    let max_2 = pos_2 + size_2;
    
    (pos_1.x < max_2.x) && (pos_2.x < max_1.x) && (pos_1.y < max_2.y) && (pos_2.y < max_1.y)
}
