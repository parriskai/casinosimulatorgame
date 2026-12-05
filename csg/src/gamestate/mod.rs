use crate::{gamestate::{mainmenu::MainMenuScreen, pausemenu::PauseMenuScreen}, graphics::renderer::Renderer, prelude::*};
use wgpu::{CommandEncoder, RenderPass};
pub mod pausemenu;
pub mod mainmenu;

#[derive(Debug)]
pub enum GameState{
    MainMenu,

    BuildingStage,
    BuisnessHours,
    Payday,

    PauseScreen(Box<GameState>),
}

#[derive(Debug)]
pub enum GameStateDelta{
    NoChange,

    Pause,
    Unpause,
}

pub struct GameStateData{
    main_menu_screen: MainMenuScreen,
    pause_menu_screen: PauseMenuScreen
} impl GameStateData{
    fn create(ren: &mut Renderer) -> GResult<GameStateData>{
        let main_menu_screen = MainMenuScreen::create(ren)?;
        let pause_menu_screen = PauseMenuScreen::create(ren);

        Ok(GameStateData{
            main_menu_screen,
            pause_menu_screen
        })
    }

    // Moved here to prevent aliasing errors
    fn tick_state(&mut self, state: &GameState, ren: &Renderer) -> GameStateDelta{
        match state{
            GameState::MainMenu => {
                self.main_menu_screen.tick(ren)
            }

            GameState::PauseScreen(_inner) => {
                // Just for debugging purposes
                //self.tick_state(_inner, ren);
                
                self.pause_menu_screen.tick(ren)
            }

            _ => {
                GameStateDelta::NoChange
            }
        }
    }

    fn state_first_render(&mut self, state: &GameState, ren: &mut Renderer, rp: &mut RenderPass) -> bool{
        match state{
            GameState::MainMenu => {
                self.main_menu_screen.frame(ren, rp);

                false // No late render needed
            },

            GameState::PauseScreen(over) => {
                self.state_first_render(over, ren, rp);

                true //Pause screen renders late
            }

            _ => {
                false
            }
        }
    }

    fn state_late_render(&mut self, state: &GameState, ren: &mut Renderer, encoder: &mut CommandEncoder){
        match state{
            GameState::PauseScreen(_) => {
                self.pause_menu_screen.late_frame(ren, encoder);
            }
            _ => {}
        }
    }
}

pub struct StateManager{
    data: GameStateData,
    current_state: GameState
} impl StateManager{
    pub fn create(ren: &mut Renderer) -> GResult<StateManager>{
        let data = GameStateData::create(ren)?;
        let current_state = GameState::MainMenu;

        Ok(
            StateManager{
                data,
                current_state
            }
        )
    }

    pub fn tick(&mut self, ren: &Renderer){
        let gsd = self.data.tick_state(&self.current_state, ren);

        match gsd{
            GameStateDelta::NoChange => {}

            GameStateDelta::Pause => {
                replace_with::replace_with(
                    &mut self.current_state, 
                    || {tracing::error!(target: "GameStateManager", "Unknown statechange error!!!!!"); GameState::MainMenu}, 
                    |old_gs| GameState::PauseScreen(Box::new(old_gs))
                );
                tracing::info!("Paused");
            }

            GameStateDelta::Unpause => {
                replace_with::replace_with(
                    &mut self.current_state, 
                    || {tracing::error!(target: "GameStateManager", "Unknown statechange error!!!!!"); GameState::MainMenu}, 
                    |old_gs| {
                        match old_gs {
                            GameState::PauseScreen(inner) => *inner,
                            _ => {tracing::error!(target: "GameStateManager", "How you gonna unpause when you arent paused idiot!"); GameState::MainMenu}
                        }
                    }
                );
                self.data.main_menu_screen.on_resume();
                
                tracing::info!("Unpaused");
            }

            #[allow(unreachable_patterns)]
            gsd => {
                tracing::error!(target: "GameStateManager", "Gamestate delta {gsd:?} unhandled!");
            }
        }
    }

    pub fn first_pass(&mut self, ren: &mut Renderer, encoder: &mut CommandEncoder) -> bool{
        let mut render_pass = encoder.begin_render_pass(
            &wgpu::RenderPassDescriptor {
                label: Some("StateMGR First Render Pass"),
                color_attachments: &[Some(
                    wgpu::RenderPassColorAttachment {
                        view: ren.swapchain_view.as_ref().unwrap(),
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {r: 0., g: 0., b: 0., a: 0. }),
                            store: wgpu::StoreOp::Store,
                        },
                    },
                )],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &ren.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            },
        );

        self.data.state_first_render(&self.current_state, ren, &mut render_pass)
    }

    pub fn late_pass(&mut self, ren: &mut Renderer, encoder: &mut CommandEncoder){
        self.data.state_late_render(&self.current_state, ren, encoder);
    }
}