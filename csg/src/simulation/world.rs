use nalgebra::{Matrix4, Vector2, Vector3, Vector4};
use crate::graphics::input_mgr::InputManager;
use crate::graphics::renderer::Renderer;
use crate::graphics::shop::ShopItem;
use crate::graphics::{window::Window, RenderLayer};
use crate::utils::{vec2_to_vec3, coordinate_transform};
use crate::simulation::chunkmanager::{ChunkManager, CHUNK_SIZE, Tile};
use crate::prelude::*;
use super::npc::{Npc, NpcState, DirectionFacing};
use super::casino_games::{CasinoGame, GameType, SlotMachine, RouletteTable,  Outcome, overlaps};
use strum::EnumCount;
use std::collections::{HashMap, VecDeque};


const HOUSE_START_MONEY: Money = 600;
const NPC_SPAWN_INTERVAL: f32 = 4.0;
const WALLET_MIN: Money = 500; 
const WALLET_MAX: Money = 1_000;
const WALK_SPEED: f32 = 1.0; 
const MIN_BET: i64 = 5;
const CHEATER_RATE: f64 = 0.30;
const SUSPICION_PER_PLAY: f64 = 0.01;
const AISLE_END: i32 = 6;
const KICK_RANGE: f32 = 1.5;
const CATCH_REPUTATION: f32 = 5.;
const WRONG_KICK_REPUTATION: f32 = 10.;
 
pub const TILE_SIZE: f32 = 64.;
pub type Money = i64;

pub struct View{
    pub center: Vector2<f32>
}impl View{
    pub fn world_to_cvv(&self, screen: (u32, u32)) -> Matrix4<f32>{
        let screen = Vector2::new(screen.0 as f32, screen.1 as f32);

        let world_px = CHUNK_SIZE as f32 * TILE_SIZE; 
        let sx = screen.x / world_px;
        let sy = screen.y / world_px;

        let contain = sx.min(sy);
        let scale = contain;

        // Number of tile pixels visible in each direction.
        let visible_pixels = screen / scale;

        // Convert screen pixels to tile/world units.
        let visible_world = visible_pixels / TILE_SIZE;

        let half_world = visible_world / 2.0;

        let min = self.center - half_world;
        let max = self.center + half_world;

        coordinate_transform(
            vec2_to_vec3(min, 0.0),
            vec2_to_vec3(max, RenderLayer::COUNT as f32),
            Vector3::new(-1., 1., 1.),
            Vector3::new(1., -1., 0.)
        )
    }
    pub fn screen_to_world(&self, screen: (u32, u32), cursor: Vector2<f32>) -> Option<Vector2<f32>>{
        let fx = cursor.x / screen.0 as f32;
        let fy = cursor.y / screen.1 as f32;
        let cx = (fx * 2.) - 1.;
        let cy = 1. - fy * 2.;
    
        let inv = self.world_to_cvv(screen).try_inverse()?;
        let world = inv * Vector4::new(cx, cy, 0.0, 1.0);

         
        Some(Vector2::new(world.x, world.y))
    }
    pub fn screen_to_tile(&self, screen: (u32, u32), cursor: Vector2<f32>)->Option<Vector2<f32>>{
        let world = self.screen_to_world(screen, cursor)?;
        let tile = world.map(|c| c.floor());
        if tile.x < 0. || tile.x >= CHUNK_SIZE as f32 || tile.y < 0. || tile.y >= CHUNK_SIZE as f32{
            return None;
        }
        Some(tile)
    }
    pub fn world_to_screen(&self, screen: (u32, u32), pos: Vector2<f32>) -> Vector2<f32>{
        let cvv = self.world_to_cvv(screen) * Vector4::new(pos.x, pos.y, 0.0, 1.0);
        let x = (cvv.x + 1.) / 2. * screen.0 as f32;
        let y = (1. - cvv.y) / 2. * screen.1 as f32;
        Vector2::new(x, y)
    }
}

pub struct World{
    pub npcs: Vec<Npc>,
    pub max_npcs: usize,
    pub spawn_timer: f32,
    pub games: Vec<CasinoGame>,
    pub house_money: Money,
    pub reputation: f32,
    pub entrance: Vector2<f32>,
    pub grid: ChunkManager,
    pub view: View,
}


impl World{
    pub fn create(ren: &mut Renderer) -> GResult<World>{
        let grid = ChunkManager::create(ren.gc.clone(), ren.swapchain_texture.as_ref().unwrap().format(), &mut ren.asset_manager)?;
        let mut world = World{
                npcs: Vec::new(),
                max_npcs: 30,
                spawn_timer: 0.0,
                games: vec![
                ],
                house_money: HOUSE_START_MONEY,
                reputation: 0.0,
<<<<<<< HEAD
                entrance: Vector2::new(0.0, 1.0),
=======
                entrance: Vector2::new(0.0, (CHUNK_SIZE / 2) as f32),
>>>>>>> cheater-logic
                view: View { center: Vector2::new(CHUNK_SIZE as f32 / 2., CHUNK_SIZE as f32 / 2.)},
                grid
            };
        let camera = world.view.world_to_cvv(ren.gc.get_dim());
        world.grid.set_transform(&camera);
        world.grid.create_chunk((0,0));
        world.grid.set_tile(0, 0, Tile::Door);
        for x in 1..=16{
            world.grid.set_tile(x, 0, Tile::Wall);
        }
        for x in 0..=AISLE_END{
            world.grid.set_tile(x, world.entrance.y as i32, Tile::Carpet(0));
        }
        Ok(world)
    } 

    pub fn spawn_npc(&mut self){
        println!("Trying to spawn npc");

        let mut unoccupied_games = Vec::new();
        for (idx, game) in self.games.iter().enumerate(){
            if !game.occupied{
                unoccupied_games.push(idx) 
            }
        }
        
        if unoccupied_games.len() <= 0{
            return;
        }

        let mut game_idx = None;
        if !unoccupied_games.is_empty(){
            let pick= rand::random_range(0..unoccupied_games.len());
            game_idx = Some(unoccupied_games[pick]);
        }
        let idx = game_idx.unwrap();
        let start = (self.entrance.x as i32, self.entrance.y as i32);
        let Some(path) = find_path(&self.grid, start, self.games[idx].access) else{
            return
        };

        self.games[idx].occupied = true;
        let wallet = rand::random_range(WALLET_MIN..WALLET_MAX);
        let new_npc = Npc{
            pos: self.entrance,
            facing: DirectionFacing::East, 
            wallet: wallet,
            state: NpcState::WalkingTo{machine: idx},
            game_prefs: vec![1; self.games.len()],
            cheater: rand::random_bool(CHEATER_RATE),
            suspicion: 0.,
            win_streak: 0, 
            winnings: 0,
            path: path,
            wins: 0,
            losses: 0,
            start_wallet: wallet,
        };
        self.npcs.push(new_npc);
    }

    pub fn kick_npc(&mut self, pos: Vector2<f32>){
        let mut closest = None;
        let mut closest_dist = KICK_RANGE;
        for (idx, npc) in self.npcs.iter().enumerate(){
            if let NpcState::Playing{..} = npc.state{
                let dist = (npc.pos - pos).norm();
                if dist < closest_dist{
                    closest = Some(idx);
                    closest_dist = dist;
                }
            }
        }

        let Some(idx) = closest else{
            return
        };
        let npc = &mut self.npcs[idx];
        let NpcState::Playing{machine, ..} = npc.state else{
            return
        };

        if npc.cheater{
            self.house_money += npc.winnings;
            self.reputation += CATCH_REPUTATION;
        }else{
            self.reputation -= WRONG_KICK_REPUTATION;
        }

        self.games[machine].occupied = false;
        let exit = (self.entrance.x as i32, self.entrance.y as i32);
        npc.path = find_path(&self.grid, self.games[machine].access, exit).unwrap_or_default();
        npc.state = NpcState::Leaving;
    }

    pub fn update(&mut self, im: &InputManager, screen: (u32, u32)){
        if im.should_reload_fb{
            self.grid.set_transform(&self.view.world_to_cvv(screen));
        }
        let dt = im.get_delta_time() as f32;
        self.spawn_timer += dt;
        if (self.spawn_timer > NPC_SPAWN_INTERVAL) && self.npcs.len() < self.max_npcs{ 
            self.spawn_timer = 0.0;
            self.spawn_npc();
        }

        for npc in &mut self.npcs{
            match npc.state{
                NpcState::WalkingTo{machine} => {
                    let Some(&(tx, ty)) = npc.path.last() else{
                        npc.state = NpcState::Playing{machine, timer: 0.0};
                        continue;
                    };
                    let target = Vector2::new(tx as f32, ty as f32);
                    npc.facing = DirectionFacing::from_diff(target - npc.pos);

                    if move_toward(&mut npc.pos, target, dt * WALK_SPEED){
                        npc.path.pop();
                    }
                }
                NpcState::Playing{machine, timer} => {
                    let game = &self.games[machine];
                    let center = game.pos + game.kind.size() / 2.;
                    npc.facing = DirectionFacing::from_diff(center - (npc.pos + Vector2::new(0.5, 0.5)));

                    let timer = timer + dt;
                    if timer < self.games[machine].time_to_play{
                        npc.state = NpcState::Playing{machine, timer};
                        continue;
                    }
                    if npc.wallet < MIN_BET || npc.wallet >= npc.start_wallet * 3 / 2{
                        self.games[machine].occupied = false;
                        let exit = (self.entrance.x as i32, self.entrance.y as i32);
                        npc.path = find_path(&self.grid, self.games[machine].access, exit).unwrap_or_default();
                        npc.state = NpcState::Leaving;
                        continue;
                    }
                    let mut max_bet = npc.wallet / 10;
                    if max_bet < MIN_BET{
                        max_bet = MIN_BET;
                    }
                    let bet = rand::random_range(MIN_BET..=max_bet);

                    npc.wallet -= bet;
                    self.house_money += bet as i64;

                    match self.games[machine].play(bet, npc.cheater){
                        Outcome::Win(amount) => {
                            npc.wallet += amount;
                            npc.winnings += amount;
                            self.house_money -= amount;
                            npc.win_streak += 1;
                            npc.wins += 1;
                            
                        }
                        Outcome::Lose => {
                            npc.win_streak = 0;
                            npc.losses += 1;
                        }
                    }
                    if npc.cheater{npc.suspicion += SUSPICION_PER_PLAY * npc.win_streak as f64;}
                    
                    npc.state = NpcState::Playing{machine, timer: 0.0}
                }
                NpcState::Leaving=> {
                    let Some(&(tx, ty)) = npc.path.last() else{
                        npc.state = NpcState::Gone;
                        continue;
                    };
                    let target = Vector2::new(tx as f32, ty as f32);
                    npc.facing = DirectionFacing::from_diff(target - npc.pos);
                    if move_toward(&mut npc.pos, target, dt * WALK_SPEED){
                        npc.path.pop();
                    }
                }
                NpcState::Gone => {}
            }
        }
        // get rid of the npcs that left the casino. 
        self.npcs.retain(|npc| {
            match npc.state{
                NpcState::Gone => false,
                _ => true,
            }
        });
    }
    pub fn can_place_carpet(&self, tile: Vector2<f32>)->bool{
        let x = tile.x as i32;
        let y = tile.y as i32;

        if !matches!(self.grid.get_tile(x,y), Some(Tile::Floor)){
            return false;
        }

        for game in &self.games{
            if overlaps(game.pos, game.kind.size(), tile, Vector2::new(1., 1.)){
                return false;
            }
        }

        let neighbors = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for (dx, dy) in neighbors {
            if matches!(self.grid.get_tile(x + dx, y + dy), Some(Tile::Carpet(_))){
                return true;
            }
        }
        false
    }
    pub fn can_place_machine(&self, pos: Vector2<f32>, size: Vector2<f32>) -> Option<(i32, i32)>{
        for(x, y) in get_footprint(pos, size){
            if !matches!(self.grid.get_tile(x,y), Some(Tile::Floor)){
                return None;
            }
        }
        for casino_game in &self.games{
            if overlaps(casino_game.pos, casino_game.kind.size(),pos, size){
                return None;
            }
        }
        for (x, y) in get_footprint(pos, size){
            for(dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)]{
                if matches!(self.grid.get_tile(x + dx, y + dy), Some(Tile::Carpet(_))){
                    return Some((x + dx, y + dy));
                }
            }
        }
        None
    }
}


fn move_toward(npc_pos: &mut Vector2<f32>, target: Vector2<f32>, step: f32) -> bool{
    let diff = target - *npc_pos;
    let dist = diff.norm();
    if dist < step{
        *npc_pos = target;
        true
    }else{
        *npc_pos += diff / dist * step;
        false
    }
}

fn find_path(grid: &ChunkManager, start: (i32, i32), goal: (i32, i32)) -> Option<Vec<(i32, i32)>>{
    let mut queue = VecDeque::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    queue.push_back(start);
    came_from.insert(start, start);

    while let Some(cur) = queue.pop_front(){
        if cur == goal{
            let mut path = Vec::new();
            let mut t = goal;
            while t != start{
                path.push(t);
                t = came_from[&t];
            }
            return Some(path);
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)]{
            let next = (cur.0 + dx, cur.1 + dy);
            if came_from.contains_key(&next) {continue;}
            if !matches!(grid.get_tile(next.0, next.1), Some(Tile::Carpet(_))){continue;}
            came_from.insert(next, cur);
            queue.push_back(next);
        }
    }
    None
}

fn get_footprint(pos: Vector2<f32>, size: Vector2<f32>) -> Vec<(i32, i32)>{
    let mut tiles = Vec::new();
    for tile_y in (pos.y as i32)..((pos.y + size.y).ceil() as i32){
        for tile_x in (pos.x as i32)..((pos.x + size.x).ceil() as i32){
            tiles.push((tile_x, tile_y))
        }
    }
    tiles
}

