//! `csg::game`
//! Core game class
use crate::{
    audio::AudioManager, graphics::window::Window, prelude::*, simulation::world::World, vfs::{modularfs::ModuleFS, packed::create_packed_vfs}
};

use std::sync::Arc;

pub enum GameState{
    MainMenu,
    BuildingStage,
    BuisnessHours,
    Payday
}

/// Core game class, holds all the good stuff
pub struct Game{
    pub vfs: Arc<dyn CasinoFS>,
    pub state: GameState,
    window: Window,
    world: World,
    audio: AudioManager,
} impl Game{ 
    /// Create the game instance
    pub fn create() -> GResult<Game>{
        let mut vfs = ModuleFS::create();

        vfs.mount("assets".into(), Box::new(create_packed_vfs())).unwrap();

        let avfs = Arc::new(vfs);

        let mut window = Window::create(avfs.clone())?;
        let mut world = World::create(&mut window)?;

        let mut audio = AudioManager::create(avfs.clone());

        let music = audio.get_audio_track("assets/MainTheme.ogg").unwrap();
        audio.play(music, true);

        Ok(Game {
            window: window,
            vfs: avfs,
            state: GameState::MainMenu,
            world,
            audio
        })
    }

    pub fn log_info(&self){
        self.window.renderer.gc.log_info();
    }

    /// Lets do this thing
    pub fn run(&mut self) -> GResult<()>{
        while !self.window.should_close(){
            self.audio.tick();

            self.window.update();

            self.world.update(&self.window.renderer.input_manager, self.window.renderer.gc.get_dim());

            self.window.render(&mut self.world);

            self.window.renderer.input_manager.should_reload_fb = false;            
        }
        Ok(())
    }
}
