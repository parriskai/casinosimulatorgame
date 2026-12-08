//! Casino Simulator Game (name is still a WIP, codename `csg`)
//! 
//! # Running the game
//! 
//! - First you should call `csg::logging::init_tracing()`
//! - Then create the game instance `csg::game::Game::create()`
//! - Then run it `Game.run()`
#![feature(try_entry)]

#[cfg(any(debug_assertions, feature = "debug_tools"))]
pub mod debug_features;
pub mod simulation;
pub mod alignment;
pub mod gamestate;
pub mod graphics;
pub mod logging;
pub mod prelude;
pub mod errors;
pub mod audio;
pub mod utils;
pub mod aabb;
pub mod game;
pub mod math;
pub mod vfs;
