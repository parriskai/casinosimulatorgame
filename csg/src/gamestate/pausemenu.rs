use crate::{aabb::AABB, alignment::Align, gamestate::{GameState, GameStateDelta}, graphics::{RenderLayer, button::Button, buttonstack::ButtonStack, graphicscontrol::GraphicsControl, renderer::Renderer}, prelude::*};
use bytemuck::{Pod, Zeroable};
use glfw::Key::{self, N};
use nalgebra::Vector2;
use wgpu::{CommandEncoder, PipelineLayout, RenderPass, RenderPipeline, RenderPipelineDescriptor, ShaderModule, TextureFormat, util::DeviceExt};

#[derive(Debug, Clone, Copy)]
enum ButtonID{
    ResumeGame,
    QuitToTitle,
    Settings,
    QuitGame,
    GameOverText
}

pub struct PauseMenuScreen{
    first_frame: bool,
    pp: PostProcessing,
    buttons: ButtonStack<ButtonID>,
    game_over_buttons: ButtonStack<ButtonID>,
    pub game_over: bool,
} impl PauseMenuScreen{
    pub fn create(ren: &mut Renderer) -> GResult<PauseMenuScreen>{
        let gc = &ren.gc;
        let dim = gc.get_dim();

        let format = if let Some(tex) = &ren.swapchain_texture{
            tex.format()
        } else {
            // Could crash but dont have a better solution rn
            TextureFormat::Rgba32Float
        };
        
        let pp = PostProcessing::create(&ren.gc, format, dim.0, dim.1);

        let dim = ren.gc.get_dim();
        
        let resume = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Resume Game".into(), Align::Center)?;
        
        let quit_to_title = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Quit to Title".into(), Align::Center)?;
        
        let settings = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Settings".into(), Align::Center)?;
        
        let quit_game = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 1.0),
            (RenderLayer::Hud, RenderLayer::HudText), "Quit Game".into(), Align::Center)?;
        
        let dvec = Vector2::new(dim.0 as f32, dim.1 as f32);
        let size = dvec.component_div(&Vector2::new(3.0, 2.0));
        let aabb = AABB::min_size(Vector2::zeros(), size);
        let screen_aabb=  AABB::min_size(Vector2::zeros(), dvec);

        let buttons = ButtonStack::create(
            vec![
                (resume, ButtonID::ResumeGame), 
                (quit_to_title, ButtonID::QuitToTitle), 
                (settings, ButtonID::Settings), 
                (quit_game, ButtonID::QuitGame)
            ], 
            Align::Center.get_offset(aabb, screen_aabb), 
            size, 
            dim.1 as f32 / 50., 
            (1.5, 0.015)
        );

        let game_over_text = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 0.015),
            (RenderLayer::Hud, RenderLayer::HudText), "Game Over".into(), Align::Center)?;

        let game_over_quit = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 0.015),
            (RenderLayer::Hud, RenderLayer::HudText), "Quit to Title".into(), Align::Center)?;

        let game_over_quit_fully = Button::create(
            ren, 
            Vector2::zeros(), 
            Vector2::zeros(), 
            (1.0, 0.015),
            (RenderLayer::Hud, RenderLayer::HudText), "Quit Game".into(), Align::Center)?;

        let game_over_buttons = ButtonStack::create(
            vec![
                (game_over_text, ButtonID::GameOverText), 
                (game_over_quit, ButtonID::QuitToTitle),
                (game_over_quit_fully, ButtonID::QuitGame),
            ], 
            Align::Center.get_offset(aabb, screen_aabb), 
            size, 
            dim.1 as f32 / 50., 
            (1.5, 0.015)
        );

        Ok(
            PauseMenuScreen {
                first_frame: true,
                pp,
                buttons,
                game_over_buttons,
                game_over: false
            }
        )
    }

    pub fn tick(&mut self, ren: &Renderer) -> GameStateDelta{
        if ren.input_manager.key_down(&Key::Escape) && !self.game_over{
            return GameStateDelta::Unpause;
        }

        if ren.input_manager.should_reload_fb{
            let dim = ren.gc.get_dim();
            let dvec = Vector2::new(dim.0 as f32, dim.1 as f32);

            self.buttons.set_spacing(dim.1 as f32 / 50.);
            let size = dvec.component_div(&Vector2::new(3.0, 2.0));
            let aabb = AABB::min_size(Vector2::zeros(), size);
            let screen_aabb=  AABB::min_size(Vector2::zeros(), dvec);

            self.buttons.set_pos(Align::Center.get_offset(aabb, screen_aabb)); 
            self.buttons.set_size(size);

            self.game_over_buttons.set_spacing(dim.1 as f32 / 50.);
            self.game_over_buttons.set_pos(Align::Center.get_offset(aabb, screen_aabb));
            self.game_over_buttons.set_size(size);
        }

        if self.game_over{
            if let Some(ButtonID::QuitToTitle) = self.game_over_buttons.tick(ren){
                return GameStateDelta::QuitGame;
            }
            return GameStateDelta::NoChange;
        }

        if let Some(button) = self.buttons.tick(ren){
            match button{
                ButtonID::GameOverText => return GameStateDelta::CreateGame,
                ButtonID::ResumeGame => return GameStateDelta::Unpause,
                ButtonID::QuitToTitle => return GameStateDelta::QuitGame,
                ButtonID::QuitGame => return GameStateDelta::Quit,
                _ => {}
            }
        }

        return GameStateDelta::NoChange;
    }
    pub fn late_frame(&mut self, ren: &mut Renderer, e: &mut CommandEncoder){
        if ren.input_manager.should_reload_fb || self.first_frame{
            self.pp.resize(ren);
            self.first_frame = false;
        }
        self.pp.render(&ren.gc.device, e, ren.swapchain_view.as_ref().unwrap());
        if self.game_over{
            self.game_over_buttons.render(ren);
        }else{
            self.buttons.render(ren);
        }
    }
}

// ============================================================
// Settings
// ============================================================

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct GpuSettings {
    texel_size: [f32; 2],

    blur_radius: f32,
    blur_sigma: f32,

    vignette_strength: f32,
    chromatic_aberration: f32,
    brightness: f32,

    _padding: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PostProcessSettings {
    /// Gaussian kernel radius in pixels.
    pub blur_radius: f32,

    /// Gaussian standard deviation in pixels.
    pub blur_sigma: f32,

    /// Vignette strength.
    pub vignette_strength: f32,

    /// Chromatic aberration in pixels.
    pub chromatic_aberration: f32,

    /// Overall brightness multiplier.
    pub brightness: f32,
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            blur_radius: 10.0,
            blur_sigma: 2.0,
            vignette_strength: 1.0,
            chromatic_aberration: 10.0,
            brightness: 1.25,
        }
    }
}

impl PostProcessSettings {
    fn to_gpu(self, width: u32, height: u32) -> GpuSettings {
        GpuSettings {
            texel_size: [
                1.0 / width.max(1) as f32,
                1.0 / height.max(1) as f32,
            ],
            blur_radius: self.blur_radius,
            blur_sigma: self.blur_sigma,
            vignette_strength: self.vignette_strength,
            chromatic_aberration: self.chromatic_aberration,
            brightness: self.brightness,
            _padding: 0.0,
        }
    }
}


// ============================================================
// Post Processing
// ============================================================

pub struct PostProcessing {
    // Scratch texture
    scratch: wgpu::Texture,
    scratch_view: wgpu::TextureView,

    // Shared resources
    sampler: wgpu::Sampler,
    uniform_buffer: wgpu::Buffer,
    bind_group_layout: wgpu::BindGroupLayout,

    // Persistent bind groups (scratch as input)
    vertical_bind_group: wgpu::BindGroup,
    blit_bind_group: wgpu::BindGroup,

    // Pipelines
    horizontal_pipeline: wgpu::RenderPipeline,
    vertical_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,

    // Configuration
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,

    settings: PostProcessSettings,

    pipeline_layout: PipelineLayout,
    shader: ShaderModule
}

impl PostProcessing {
    pub fn create(
        graphics: &GraphicsControl,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let device = &graphics.device;

        let width = width.max(1);
        let height = height.max(1);

        let settings = PostProcessSettings::default();

        // Uniform buffer
        let uniform_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Post Processing Settings"),
                contents: bytemuck::bytes_of(
                    &settings.to_gpu(width, height)
                ),
                usage: wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
            }
        );

        // Sampler
        let sampler = device.create_sampler(
            &wgpu::SamplerDescriptor {
                label: Some("Post Processing Sampler"),
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..Default::default()
            }
        );

        // Bind group layout
        let bind_group_layout =
            device.create_bind_group_layout(
                &wgpu::BindGroupLayoutDescriptor {
                    label: Some("Post Processing Bind Group Layout"),
                    entries: &[
                        // Input texture
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float {
                                    filterable: true,
                                },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },

                        // Sampler
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(
                                wgpu::SamplerBindingType::Filtering
                            ),
                            count: None,
                        },

                        // Shared settings
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                    ],
                }
            );

        // Pipeline layout
        let pipeline_layout =
            device.create_pipeline_layout(
                &wgpu::PipelineLayoutDescriptor {
                    label: Some("Post Processing Pipeline Layout"),
                    bind_group_layouts: &[Some(&bind_group_layout)],
                    immediate_size: 0
                }
            );

        // Shader
        let shader = device.create_shader_module(
            wgpu::ShaderModuleDescriptor {
                label: Some("Post Processing Shader"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../../../assets/pause.wgsl").into()
                ),
            }
        );

        let horizontal_pipeline =
            Self::create_pipeline(device, &pipeline_layout, &shader, "fs_blur_horizontal", format, "Horizontal Blur");

        let vertical_pipeline =
            Self::create_pipeline(device, &pipeline_layout, &shader,"fs_blur_vertical", format, "Vertical Blur");

        let composite_pipeline =
            Self::create_pipeline(device, &pipeline_layout, &shader, "fs_composite", format, "Composite");

        let blit_pipeline =
            Self::create_pipeline(device, &pipeline_layout, &shader,"fs_blit", format, "Blit");

        // Scratch texture
        let (scratch, scratch_view) =
            Self::create_texture(
                device,
                width,
                height,
                format,
            );

        // Persistent bind groups
        let vertical_bind_group = Self::create_bind_group(
            device,
            &bind_group_layout,
            &scratch_view,
            &sampler,
            &uniform_buffer,
            "Vertical Blur Bind Group",
        );

        let blit_bind_group = Self::create_bind_group(
            device,
            &bind_group_layout,
            &scratch_view,
            &sampler,
            &uniform_buffer,
            "Blit Bind Group",
        );

        Self {
            scratch,
            scratch_view,

            sampler,
            uniform_buffer,
            bind_group_layout,

            vertical_bind_group,
            blit_bind_group,

            horizontal_pipeline,
            vertical_pipeline,
            composite_pipeline,
            blit_pipeline,

            format,
            width,
            height,

            settings,

            pipeline_layout,
            shader
        }
    }


    // ========================================================
    // Resource creation
    // ========================================================

    fn create_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("Post Processing Scratch"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            }
        );

        let view = texture.create_view(
            &wgpu::TextureViewDescriptor::default()
        );

        (texture, view)
    }

    fn create_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        texture: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        uniform: &wgpu::Buffer,
        label: &'static str,
    ) -> wgpu::BindGroup {
        device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some(label),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(
                            texture
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(
                            sampler
                        ),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: uniform.as_entire_binding(),
                    },
                ],
            }
        )
    }


    // ========================================================
    // Settings
    // ========================================================

    pub fn settings(&self) -> PostProcessSettings {
        self.settings
    }

    pub fn set_settings(
        &mut self,
        queue: &wgpu::Queue,
        settings: PostProcessSettings,
    ) {
        self.settings = settings;

        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::bytes_of(
                &settings.to_gpu(self.width, self.height)
            ),
        );
    }


    // ========================================================
    // Resize
    // ========================================================

    fn create_pipeline(device: &wgpu::Device, pipeline_layout: &PipelineLayout, shader: &ShaderModule, fragment: &'static str, format: TextureFormat, label: &'static str) -> RenderPipeline{
        device.create_render_pipeline(
                &wgpu::RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(pipeline_layout),

                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },

                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: &[Some(
                            wgpu::ColorTargetState {
                                format,
                                blend: None,
                                write_mask: wgpu::ColorWrites::ALL,
                            }
                        )],
                    }),

                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleList,
                        ..Default::default()
                    },

                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                }
            )
    }

    fn recreate_pipelines(&mut self, device: &wgpu::Device) {
        self.horizontal_pipeline = Self::create_pipeline(
            device,
            &self.pipeline_layout,
            &self.shader,
            "fs_blur_horizontal",
            self.format,
            "Horizontal Blur Pipeline",
        );

        self.vertical_pipeline = Self::create_pipeline(
            device,
            &self.pipeline_layout,
            &self.shader,
            "fs_blur_vertical",
            self.format,
            "Vertical Blur Pipeline",
        );

        self.composite_pipeline = Self::create_pipeline(
            device,
            &self.pipeline_layout,
            &self.shader,
            "fs_composite",
            self.format,
            "Composite Pipeline",
        );

        self.blit_pipeline = Self::create_pipeline(
            device,
            &self.pipeline_layout,
            &self.shader,
            "fs_blit",
            self.format,
            "Blit Pipeline",
        );
    }

    pub fn resize(&mut self, renderer: &Renderer) {
        let dim = renderer.gc.get_dim();
        let width = dim.0.max(1);
        let height = dim.1.max(1);

        let screen_view = renderer.swapchain_texture
            .as_ref()
            .expect("Swapchain texture must exist before resizing");

        let format = screen_view.format();

        let size_changed = self.width != width || self.height != height;
        let format_changed = self.format != format;

        if !size_changed && !format_changed {
            return;
        }

        let device = &renderer.gc.device;

        self.width = width;
        self.height = height;
        self.format = format;

        if size_changed || format_changed {
            let (scratch, scratch_view) = Self::create_texture(
                device,
                width,
                height,
                format,
            );

            let vertical_bind_group = Self::create_bind_group(
                device,
                &self.bind_group_layout,
                &scratch_view,
                &self.sampler,
                &self.uniform_buffer,
                "Vertical Blur Bind Group",
            );

            let blit_bind_group = Self::create_bind_group(
                device,
                &self.bind_group_layout,
                &scratch_view,
                &self.sampler,
                &self.uniform_buffer,
                "Blit Bind Group",
            );

            self.scratch = scratch;
            self.scratch_view = scratch_view;
            self.vertical_bind_group = vertical_bind_group;
            self.blit_bind_group = blit_bind_group;
        }

        if format_changed {
            self.recreate_pipelines(device);
        }

        renderer.gc.queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::bytes_of(&self.settings.to_gpu(width, height)),
        );
    }

    pub fn render(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, screen: &wgpu::TextureView) {

        let horizontal_bind_group = Self::create_bind_group(
            device,
            &self.bind_group_layout,
            screen,
            &self.sampler,
            &self.uniform_buffer,
            "Horizontal Blur Bind Group",
        );

        let composite_bind_group = Self::create_bind_group(
            device,
            &self.bind_group_layout,
            screen,
            &self.sampler,
            &self.uniform_buffer,
            "Composite Bind Group",
        );


        // ----------------------------------------------------
        // 1. Horizontal: Screen -> Scratch
        // ----------------------------------------------------

        {
            let mut pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("Horizontal Blur"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: &self.scratch_view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        }
                    )],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None
                }
            );

            pass.set_pipeline(&self.horizontal_pipeline);
            pass.set_bind_group(0, &horizontal_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }


        // ----------------------------------------------------
        // 2. Vertical: Scratch -> Screen
        // ----------------------------------------------------

        {
            let mut pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("Vertical Blur"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: screen,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        }
                    )],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None
                }
            );

            pass.set_pipeline(&self.vertical_pipeline);
            pass.set_bind_group(0, &self.vertical_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }


        // ----------------------------------------------------
        // 3. Composite: Screen -> Scratch
        // ----------------------------------------------------

        {
            let mut pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("Composite"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: &self.scratch_view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        }
                    )],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None
                }
            );

            pass.set_pipeline(&self.composite_pipeline);
            pass.set_bind_group(0, &composite_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }


        // ----------------------------------------------------
        // 4. Blit: Scratch -> Screen
        // ----------------------------------------------------

        {
            let mut pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("Post Processing Blit"),
                    color_attachments: &[Some(
                        wgpu::RenderPassColorAttachment {
                            view: screen,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        }
                    )],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None
                }
            );

            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, &self.blit_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
