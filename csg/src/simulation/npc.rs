use nalgebra::Vector2;
use super::world::Money;


pub enum DirectionFacing{
    North,
    South,
    East,
    West,
}

impl DirectionFacing{
    pub fn from_diff(v: Vector2<f32>)->DirectionFacing{
        if v.x.abs() > v.y.abs(){
            if v.x > 0.{DirectionFacing::East}else{DirectionFacing::West}
        }else if v.y > 0.{
            DirectionFacing::South
        }else{
            DirectionFacing::North
        }
    }
}


pub enum NpcState{
    WalkingTo{machine: usize},
    Playing{machine: usize, timer: f32},
    Leaving,
    Gone,
} 

pub struct Npc{
    pub pos: Vector2<f32>, 
    pub facing: DirectionFacing,
    pub wallet: Money,              //money they enter casino with
    pub state: NpcState,
    pub game_prefs: Vec<usize>,
    pub cheater: bool,              
    pub suspicion: f64,             // if cheating, goes up small amount every play. goes up more
    pub win_streak: i64,
    pub winnings: Money,            // Amount of money won from casino, so know how much to take
                                    // back if they are caught.
    pub path: Vec<(i32, i32)>,
    pub wins: i64,
    pub losses: i64,
    pub start_wallet: Money,
}

