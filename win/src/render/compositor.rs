use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use rune::compose::{Compositor, DeviceKey, Frame};
use rune::gpu::{
    self, AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, BlendState,
    Buffer, BufferBindingType, BufferDescriptor, BufferUsages, ColorTargetState, ColorWrites,
    Device, FilterMode, FragmentState, MipmapFilterMode, MultisampleState,
    PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology, Queue, RenderPipeline,
    RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderModule, ShaderModuleDescriptor, ShaderSource, ShaderStages, TextureFormat,
    TextureSampleType, TextureViewDimension, VertexState,
};

use crate::core::stage::SceneStage;
use crate::render::shaders::BLIT_WGSL;
use crate::render::stage::GpuStage;

pub const MASCOT_SLOT: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct PlaceUniform {
    rect: [f32; 4],
    viewport: [f32; 2],
    encoded: f32,
    pad: f32,
}

pub trait MascotHost: 'static {
    fn stage_mut(&mut self) -> &mut SceneStage;
    fn camera_frame(&self) -> (f32, f32);
}

struct BlitState {
    key: DeviceKey,
    stage: GpuStage,
    place_buf: Buffer,
    blit_bgl: BindGroupLayout,
    blit_sampler: Sampler,
    blit_group: BindGroup,
    blit_module: ShaderModule,
    blit_pipelines: HashMap<TextureFormat, RenderPipeline>,
}

impl BlitState {
    fn new(device: &Device, queue: &Queue, key: DeviceKey, scene: &mut SceneStage, w: u32, h: u32) -> Self {
        gpu::register_wgsl_compiler();
        let stage = GpuStage::new(device, queue, scene, w, h);
        let place_buf = device.create_buffer(&BufferDescriptor {
            label: Some("mascot-blit-place"),
            size: std::mem::size_of::<PlaceUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let blit_bgl = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("mascot-blit-bgl"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX | ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blit_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("mascot-blit-samp"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let blit_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("mascot-blit-bg"),
            layout: &blit_bgl,
            entries: &[
                BindGroupEntry { binding: 0, resource: place_buf.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&stage.resolved_view) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&blit_sampler) },
            ],
        });
        let blit_module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("mascot-blit-shader"),
            source: ShaderSource::Wgsl(BLIT_WGSL.into()),
        });
        Self {
            key,
            stage,
            place_buf,
            blit_bgl,
            blit_sampler,
            blit_group,
            blit_module,
            blit_pipelines: HashMap::new(),
        }
    }

    fn ensure_size(&mut self, device: &Device, w: u32, h: u32) {
        if self.stage.target_size == (w.max(1), h.max(1)) {
            return;
        }
        self.stage.resize(device, w, h);
        self.blit_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("mascot-blit-bg"),
            layout: &self.blit_bgl,
            entries: &[
                BindGroupEntry { binding: 0, resource: self.place_buf.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&self.stage.resolved_view) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.blit_sampler) },
            ],
        });
    }

    fn pipeline_for(&mut self, device: &Device, format: TextureFormat) -> &RenderPipeline {
        self.blit_pipelines.entry(format).or_insert_with(|| {
            let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("mascot-blit-pl"),
                bind_group_layouts: &[Some(&self.blit_bgl)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("mascot-blit-pipe"),
                layout: Some(&layout),
                vertex: VertexState {
                    module: &self.blit_module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: MultisampleState::default(),
                fragment: Some(FragmentState {
                    module: &self.blit_module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format,
                        blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }
}

#[derive(Default)]
pub struct MascotCompositor {
    state: Option<BlitState>,
}

impl<S: MascotHost> Compositor<S> for MascotCompositor {
    fn render(&mut self, f: &mut Frame<'_, S>) {
        let key = f.device_key();
        let (below, cam_h) = f.rt.state.camera_frame();
        let (target_w, target_h) = (f.size.0.max(1), f.size.1.max(1));

        let rebuild = self.state.as_ref().is_none_or(|st| st.key != key);
        if rebuild {
            let scene = f.rt.state.stage_mut();
            scene.frame(below, cam_h);
            let st = BlitState::new(f.device, f.queue, key, scene, target_w, target_h);
            self.state = Some(st);
        }
        let st = self.state.as_mut().unwrap();
        st.ensure_size(f.device, target_w, target_h);
        let scene = f.rt.state.stage_mut();
        scene.frame(below, cam_h);
        st.stage.render(f.device, f.queue, f.encoder, scene);

        let device = f.device;
        let queue = f.queue;
        let clear = f.rt.clear_color();
        f.prepare_ui();
        f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site| {
            if site.mark != MASCOT_SLOT {
                return;
            }
            let [x, y, w, h] = site.instance.rect;
            let place = PlaceUniform {
                rect: [x - site.origin[0], y - site.origin[1], w, h],
                viewport: [site.size[0] as f32, site.size[1] as f32],
                encoded: if site.srgb_blend { 1.0 } else { 0.0 },
                pad: 0.0,
            };
            queue.write_buffer(&st.place_buf, 0, bytemuck::bytes_of(&place));
            let pipe = st.pipeline_for(device, site.format);
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &st.blit_group, &[]);
            pass.draw(0..4, 0..1);
        });
    }

    fn release_gpu(&mut self) {
        self.state = None;
    }

    fn animating(&self) -> bool {
        false
    }
}
