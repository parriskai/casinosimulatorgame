//! `csg::game`
//! Core game class
use crate::{
    audio::{AudioManager, shutdown_audio}, gamestate::{GameState, StateManager}, graphics::window::Window, prelude::*, simulation::world::World, vfs::{modularfs::ModuleFS, packed::create_packed_vfs}
};

use std::{sync::Arc, thread::JoinHandle};

/// Core game class, holds all the good stuff
pub struct Game{
    pub vfs: Arc<dyn CasinoFS>,
    pub state: StateManager,
    window: Window,
    audio: JoinHandle<()>,
} impl Game{ 
    /// Create the game instance
    pub fn create() -> GResult<Game>{
        let mut vfs = ModuleFS::create();

        vfs.mount("assets".into(), Box::new(create_packed_vfs())).unwrap();

        let avfs = Arc::new(vfs);

        let mut window = Window::create(avfs.clone())?;

        let audio = AudioManager::create(avfs.clone()).run();

        let state = StateManager::create(&mut window.renderer)?;

        Ok(Game {
            window,
            vfs: avfs,
            state,
            audio
        })
    }

    pub fn log_info(&self){
        self.window.renderer.gc.log_info();
    }

    /// Lets do this thing
    pub fn run(mut self) -> GResult<()>{
        while !self.window.should_close(){
            self.window.update();

            if self.state.tick(&mut self.window.renderer){
                break;
            }

            self.window.render(&mut self.state);

            self.window.renderer.input_manager.should_reload_fb = false;
        }

        unsafe {shutdown_audio(self.audio);}

        Ok(())
    }
}
