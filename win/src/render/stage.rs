use std::collections::HashMap;
use std::path::Path;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use rune::gpu::{
    self, AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, BlendState,
    Buffer, BufferBindingType, BufferDescriptor, BufferUsages, Color, ColorTargetState,
    ColorWrites, CommandEncoder, CompareFunction, DepthBiasState, DepthStencilState, Device,
    Extent3d, Face, FilterMode, FragmentState, FrontFace, IndexFormat, LoadOp, MapMode,
    MipmapFilterMode, MultisampleState, Operations, Origin3d, PipelineLayoutDescriptor,
    PrimitiveState, PrimitiveTopology, Queue, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderModuleDescriptor, ShaderSource, ShaderStages, StencilState, StoreOp, TexelCopyBufferInfo,
    TexelCopyBufferLayout, TexelCopyTextureInfo, Texture, TextureAspect, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension, VertexAttribute, VertexBufferLayout, VertexFormat,
    VertexState, VertexStepMode,
};

use crate::core::body::{Body, DrawPart, MaterialKind, ModifierState, TexSlot};
use crate::core::creature::BeingKind;
use crate::core::face::FACE_SIZE;
use crate::core::press;
use crate::core::stage::SceneStage;
use crate::core::style::Bottom;
use crate::render::shaders::MASCOT_WGSL;

pub const SAMPLE_COUNT: u32 = 4;
pub const COLOR_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
pub const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub norm: [f32; 3],
    pub color: [f32; 3],
    pub uv: [f32; 2],
    pub ink: f32,
    pub joints: [u32; 4],
    pub weights: [f32; 4],
}

impl Vertex {
    const ATTRS: [VertexAttribute; 7] = [
        VertexAttribute { format: VertexFormat::Float32x3, offset: 0, shader_location: 0 },
        VertexAttribute { format: VertexFormat::Float32x3, offset: 12, shader_location: 1 },
        VertexAttribute { format: VertexFormat::Float32x3, offset: 24, shader_location: 2 },
        VertexAttribute { format: VertexFormat::Float32x2, offset: 36, shader_location: 3 },
        VertexAttribute { format: VertexFormat::Float32, offset: 44, shader_location: 4 },
        VertexAttribute { format: VertexFormat::Uint32x4, offset: 48, shader_location: 5 },
        VertexAttribute { format: VertexFormat::Float32x4, offset: 64, shader_location: 6 },
    ];

    fn layout() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &Self::ATTRS,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct FrameUniforms {
    view_proj: [[f32; 4]; 4],
    view: [[f32; 4]; 4],
    sway_a: [[f32; 4]; 4],
    sway_b: [[f32; 4]; 4],
    into_mat: [[f32; 4]; 4],
    outof_mat: [[f32; 4]; 4],
    legs_lap: [f32; 4],
    tie_chair: [f32; 4],
    leg_a: [f32; 4],
    leg_b: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct MaterialUniforms {
    model: [[f32; 4]; 4],
    flags: [u32; 4],
    params: [f32; 4],
    fingers: [[f32; 4]; 4],
    thumb_base: [f32; 4],
    thumb_tip: [f32; 4],
    knuckles: [[f32; 4]; 14],
}

struct GpuPart {
    node: usize,
    material: MaterialKind,
    skinned: bool,
    vb: Buffer,
    ib: Buffer,
    index_count: u32,
    mat_buf: Buffer,
    mat_group: BindGroup,
}

pub struct Camera {
    pub below: f32,
    pub height: f32,
    pub view: Mat4,
    pub view_proj: Mat4,
}

impl Camera {
    pub fn frame(below: f32, height: f32, width_px: u32, height_px: u32) -> Self {
        let ortho_scale = height * 0.5;
        let aspect = (width_px.max(1) as f32) / (height_px.max(1) as f32);
        let proj = Mat4::orthographic_rh(
            -ortho_scale * aspect,
            ortho_scale * aspect,
            -ortho_scale,
            ortho_scale,
            0.1,
            20.0,
        );
        let middle = height * 0.5 - below;
        let tilt = 0.07f32;
        let pos = Vec3::new(0.0, middle + 5.0 * tilt.sin(), 5.0 * tilt.cos());
        let cam_world = Mat4::from_translation(pos) * Mat4::from_rotation_x(-tilt);
        let view = cam_world.inverse();
        Self {
            below,
            height,
            view,
            view_proj: proj * view,
        }
    }
}

/// GPU resources for rendering a `SceneStage` (`Being`, `Chair`, `Props`, `Shadow`) into a single-sample RGBA8 sRGB target.
pub struct GpuStage {
    pub target_size: (u32, u32),
    pub color_msaa: Texture,
    pub color_msaa_view: TextureView,
    pub depth_msaa: Texture,
    pub depth_msaa_view: TextureView,
    pub resolved: Texture,
    pub resolved_view: TextureView,
    pipeline_solid: RenderPipeline,
    pipeline_outline: RenderPipeline,
    pipeline_shadow: RenderPipeline,
    frame_buf: Buffer,
    bones_buf: Buffer,
    frame_group: BindGroup,
    mat_bgl: BindGroupLayout,
    face_tex: Texture,
    face_view: TextureView,
    front_page_view: TextureView,
    inside_page_view: TextureView,
    back_page_view: TextureView,
    clock_face_tex: Texture,
    clock_face_view: TextureView,
    shadow_view: TextureView,
    tex_sampler: Sampler,
    being_parts: Vec<GpuPart>,
    chair_parts: Vec<GpuPart>,
    prop_parts: Vec<GpuPart>,
    shadow_part: GpuPart,
    being_gen: u64,
    face_uploaded: bool,
    clock_uploaded: bool,
}

fn create_targets(device: &Device, width: u32, height: u32) -> (Texture, TextureView, Texture, TextureView, Texture, TextureView) {
    let w = width.max(1);
    let h = height.max(1);
    let ext = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let color_msaa = device.create_texture(&TextureDescriptor {
        label: Some("mascot-color-msaa"),
        size: ext,
        mip_level_count: 1,
        sample_count: SAMPLE_COUNT,
        dimension: TextureDimension::D2,
        format: COLOR_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let color_msaa_view = color_msaa.create_view(&TextureViewDescriptor::default());
    let depth_msaa = device.create_texture(&TextureDescriptor {
        label: Some("mascot-depth-msaa"),
        size: ext,
        mip_level_count: 1,
        sample_count: SAMPLE_COUNT,
        dimension: TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let depth_msaa_view = depth_msaa.create_view(&TextureViewDescriptor::default());
    let resolved = device.create_texture(&TextureDescriptor {
        label: Some("mascot-resolved"),
        size: ext,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: COLOR_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let resolved_view = resolved.create_view(&TextureViewDescriptor::default());
    (color_msaa, color_msaa_view, depth_msaa, depth_msaa_view, resolved, resolved_view)
}

fn create_buffer_with_data(device: &Device, queue: &Queue, label: &str, data: &[u8], usage: BufferUsages) -> Buffer {
    let size = (data.len() as u64).max(16);
    let buf = device.create_buffer(&BufferDescriptor {
        label: Some(label),
        size,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buf, 0, data);
    buf
}

fn material_flags(mat: MaterialKind, skinned: bool, over_skirt: bool) -> (u32, u32, u32, u32) {
    let mode = match mat {
        MaterialKind::Hair | MaterialKind::HairLine => 1,
        MaterialKind::Skirt | MaterialKind::SkirtLine => 2,
        MaterialKind::Top | MaterialKind::TopLine | MaterialKind::Inner => {
            if over_skirt { 3 } else { 4 }
        }
        MaterialKind::Ribbon | MaterialKind::RibbonLine => 5,
        MaterialKind::Hand(_) | MaterialKind::HandLine(_) => 6,
        _ => 0,
    };
    let shade = if mat.is_outline() {
        3
    } else {
        match mat {
            MaterialKind::Face => 1,
            MaterialKind::Hair => 2,
            MaterialKind::Textured(_) | MaterialKind::Shadow => 4,
            _ => 0,
        }
    };
    let use_face = if matches!(mat, MaterialKind::Face | MaterialKind::Textured(_) | MaterialKind::Shadow) {
        1
    } else {
        0
    };
    (mode, shade, u32::from(skinned), use_face)
}

fn create_rgba_texture(device: &Device, queue: &Queue, label: &str, w: u32, h: u32, data: Option<&[u8]>) -> (Texture, TextureView) {
    let tex = device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    if let Some(rgba) = data {
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }
    let view = tex.create_view(&TextureViewDescriptor::default());
    (tex, view)
}

impl GpuStage {
    pub fn new(device: &Device, queue: &Queue, stage: &mut SceneStage, width: u32, height: u32) -> Self {
        gpu::register_wgsl_compiler();
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("mascot-shader"),
            source: ShaderSource::Wgsl(MASCOT_WGSL.into()),
        });

        let frame_bgl = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("mascot-frame-bgl"),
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
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let mat_bgl = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("mascot-mat-bgl"),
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

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("mascot-pipeline-layout"),
            bind_group_layouts: &[Some(&frame_bgl), Some(&mat_bgl)],
            immediate_size: 0,
        });

        let make_pipeline = |label: &str, cull: Option<Face>, blend: BlendState, depth_write: bool| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(Vertex::layout())],
                },
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: FrontFace::Ccw,
                    cull_mode: cull,
                    unclipped_depth: false,
                    polygon_mode: gpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(CompareFunction::LessEqual),
                    stencil: StencilState::default(),
                    bias: DepthBiasState::default(),
                }),
                multisample: MultisampleState {
                    count: SAMPLE_COUNT,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: Some(blend),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };

        let pipeline_solid = make_pipeline("mascot-solid", None, BlendState::REPLACE, true);
        let pipeline_outline = make_pipeline("mascot-outline", Some(Face::Front), BlendState::REPLACE, true);
        let pipeline_shadow = make_pipeline("mascot-shadow", None, BlendState::ALPHA_BLENDING, false);

        let frame_buf = device.create_buffer(&BufferDescriptor {
            label: Some("mascot-frame-ub"),
            size: std::mem::size_of::<FrameUniforms>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bones_buf = device.create_buffer(&BufferDescriptor {
            label: Some("mascot-bones-sb"),
            size: (64 * std::mem::size_of::<[[f32; 4]; 4]>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("mascot-frame-bg"),
            layout: &frame_bgl,
            entries: &[
                BindGroupEntry { binding: 0, resource: frame_buf.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: bones_buf.as_entire_binding() },
            ],
        });

        let (face_tex, face_view) = create_rgba_texture(device, queue, "mascot-face-tex", FACE_SIZE, FACE_SIZE, None);
        let (fw, fh, fpx) = press::front_page();
        let (_fp_tex, front_page_view) = create_rgba_texture(device, queue, "mascot-front-page", fw, fh, Some(&fpx));
        let (iw, ih, ipx) = press::inside_page();
        let (_ip_tex, inside_page_view) = create_rgba_texture(device, queue, "mascot-inside-page", iw, ih, Some(&ipx));
        let (bw, bh, bpx) = press::back_page();
        let (_bp_tex, back_page_view) = create_rgba_texture(device, queue, "mascot-back-page", bw, bh, Some(&bpx));
        let (clock_face_tex, clock_face_view) = create_rgba_texture(
            device,
            queue,
            "mascot-clock-face",
            256,
            256,
            Some(&stage.props.clock_rgba),
        );
        let (sw, sh, spx) = press::shadow_texture();
        let (_sh_tex, shadow_view) = create_rgba_texture(device, queue, "mascot-shadow-tex", sw, sh, Some(&spx));

        let tex_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("mascot-tex-samp"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let (color_msaa, color_msaa_view, depth_msaa, depth_msaa_view, resolved, resolved_view) =
            create_targets(device, width, height);

        let shadow_verts = [
            Vertex { pos: [-0.16, -0.0225, 0.0], norm: [0.0, 0.0, 1.0], color: [1.0; 3], uv: [0.0, 1.0], ink: 0.0, joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
            Vertex { pos: [0.16, -0.0225, 0.0], norm: [0.0, 0.0, 1.0], color: [1.0; 3], uv: [1.0, 1.0], ink: 0.0, joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
            Vertex { pos: [0.16, 0.0225, 0.0], norm: [0.0, 0.0, 1.0], color: [1.0; 3], uv: [1.0, 0.0], ink: 0.0, joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
            Vertex { pos: [-0.16, 0.0225, 0.0], norm: [0.0, 0.0, 1.0], color: [1.0; 3], uv: [0.0, 0.0], ink: 0.0, joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        ];
        let shadow_indices: [u32; 6] = [0, 1, 2, 0, 2, 3];
        let sh_vb = create_buffer_with_data(device, queue, "shadow-vb", bytemuck::cast_slice(&shadow_verts), BufferUsages::VERTEX);
        let sh_ib = create_buffer_with_data(device, queue, "shadow-ib", bytemuck::cast_slice(&shadow_indices), BufferUsages::INDEX);
        let sh_mat_buf = device.create_buffer(&BufferDescriptor {
            label: Some("shadow-mat-ub"),
            size: std::mem::size_of::<MaterialUniforms>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sh_mat_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("shadow-mat-bg"),
            layout: &mat_bgl,
            entries: &[
                BindGroupEntry { binding: 0, resource: sh_mat_buf.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&shadow_view) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&tex_sampler) },
            ],
        });
        let shadow_part = GpuPart {
            node: 0,
            material: MaterialKind::Shadow,
            skinned: false,
            vb: sh_vb,
            ib: sh_ib,
            index_count: 6,
            mat_buf: sh_mat_buf,
            mat_group: sh_mat_group,
        };

        let mut gpu_stage = Self {
            target_size: (width.max(1), height.max(1)),
            color_msaa,
            color_msaa_view,
            depth_msaa,
            depth_msaa_view,
            resolved,
            resolved_view,
            pipeline_solid,
            pipeline_outline,
            pipeline_shadow,
            frame_buf,
            bones_buf,
            frame_group,
            mat_bgl,
            face_tex,
            face_view,
            front_page_view,
            inside_page_view,
            back_page_view,
            clock_face_tex,
            clock_face_view,
            shadow_view,
            tex_sampler,
            being_parts: Vec::new(),
            chair_parts: Vec::new(),
            prop_parts: Vec::new(),
            shadow_part,
            being_gen: 0,
            face_uploaded: false,
            clock_uploaded: true,
        };
        gpu_stage.chair_parts = gpu_stage.upload_parts(device, queue, &stage.chair.draw_parts);
        gpu_stage.prop_parts = gpu_stage.upload_parts(device, queue, &stage.props.draw_parts);
        gpu_stage.upload_being(device, queue, stage);
        gpu_stage
    }

    pub fn resize(&mut self, device: &Device, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.target_size == (w, h) {
            return;
        }
        let (cm, cmv, dm, dmv, res, resv) = create_targets(device, w, h);
        self.color_msaa = cm;
        self.color_msaa_view = cmv;
        self.depth_msaa = dm;
        self.depth_msaa_view = dmv;
        self.resolved = res;
        self.resolved_view = resv;
        self.target_size = (w, h);
    }

    fn view_for(&self, mat: MaterialKind) -> &TextureView {
        match mat {
            MaterialKind::Textured(TexSlot::FrontPage) => &self.front_page_view,
            MaterialKind::Textured(TexSlot::InsidePage) => &self.inside_page_view,
            MaterialKind::Textured(TexSlot::BackPage) => &self.back_page_view,
            MaterialKind::Textured(TexSlot::ClockFace) => &self.clock_face_view,
            MaterialKind::Shadow => &self.shadow_view,
            _ => &self.face_view,
        }
    }

    fn upload_parts(&self, device: &Device, queue: &Queue, draw_parts: &[DrawPart]) -> Vec<GpuPart> {
        let mut out = Vec::with_capacity(draw_parts.len());
        for part in draw_parts {
            let verts: Vec<Vertex> = (0..part.mesh.points.len())
                .map(|i| {
                    let c = part.mesh.colors[i];
                    let lin = [
                        c.x.max(0.0).powf(2.2),
                        c.y.max(0.0).powf(2.2),
                        c.z.max(0.0).powf(2.2),
                    ];
                    let p = part.mesh.points[i];
                    let n = part.mesh.normals[i];
                    let uv = part.mesh.uvs[i];
                    Vertex {
                        pos: [p.x, p.y, p.z],
                        norm: [n.x, n.y, n.z],
                        color: lin,
                        uv: [uv.x, uv.y],
                        ink: part.mesh.ink[i],
                        joints: part.mesh.joints[i],
                        weights: part.mesh.weights[i],
                    }
                })
                .collect();
            let vb = create_buffer_with_data(
                device,
                queue,
                "mascot-vb",
                bytemuck::cast_slice(&verts),
                BufferUsages::VERTEX,
            );
            let ib = create_buffer_with_data(
                device,
                queue,
                "mascot-ib",
                bytemuck::cast_slice(&part.mesh.tris),
                BufferUsages::INDEX,
            );
            let mat_buf = device.create_buffer(&BufferDescriptor {
                label: Some("mascot-mat-ub"),
                size: std::mem::size_of::<MaterialUniforms>() as u64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let mat_group = device.create_bind_group(&BindGroupDescriptor {
                label: Some("mascot-mat-bg"),
                layout: &self.mat_bgl,
                entries: &[
                    BindGroupEntry { binding: 0, resource: mat_buf.as_entire_binding() },
                    BindGroupEntry { binding: 1, resource: BindingResource::TextureView(self.view_for(part.material)) },
                    BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.tex_sampler) },
                ],
            });
            out.push(GpuPart {
                node: part.node,
                material: part.material,
                skinned: part.skinned,
                vb,
                ib,
                index_count: part.mesh.tris.len() as u32,
                mat_buf,
                mat_group,
            });
        }
        out
    }

    pub fn upload_being(&mut self, device: &Device, queue: &Queue, stage: &mut SceneStage) {
        self.being_parts = self.upload_parts(device, queue, stage.being.draw_parts());
        self.being_gen = stage.generation;
        self.face_uploaded = false;
        if let Some(body) = stage.body_mut() {
            self.upload_face_if_dirty(queue, body);
        }
    }

    fn upload_face_if_dirty(&mut self, queue: &Queue, body: &mut Body) {
        if !body.face_dirty && self.face_uploaded {
            return;
        }
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &self.face_tex,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &body.face_rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(FACE_SIZE * 4),
                rows_per_image: Some(FACE_SIZE),
            },
            Extent3d { width: FACE_SIZE, height: FACE_SIZE, depth_or_array_layers: 1 },
        );
        body.face_dirty = false;
        self.face_uploaded = true;
    }

    fn upload_clock_if_dirty(&mut self, queue: &Queue, stage: &mut SceneStage) {
        if !stage.props.clock_dirty && self.clock_uploaded {
            return;
        }
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &self.clock_face_tex,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            &stage.props.clock_rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256 * 4),
                rows_per_image: Some(256),
            },
            Extent3d { width: 256, height: 256, depth_or_array_layers: 1 },
        );
        stage.props.clock_dirty = false;
        self.clock_uploaded = true;
    }

    pub fn render(&mut self, device: &Device, queue: &Queue, encoder: &mut CommandEncoder, stage: &mut SceneStage) {
        if self.being_gen != stage.generation {
            self.upload_being(device, queue, stage);
        }
        if let Some(body) = stage.body_mut() {
            self.upload_face_if_dirty(queue, body);
        }
        self.upload_clock_if_dirty(queue, stage);

        let cam = Camera::frame(stage.cam_below, stage.cam_height, self.target_size.0, self.target_size.1);
        let default_mods = ModifierState::default();
        let mods = match &stage.being {
            BeingKind::Person(b) => &b.mods,
            BeingKind::Companion(_) => &default_mods,
        };
        let frame_u = FrameUniforms {
            view_proj: cam.view_proj.to_cols_array_2d(),
            view: cam.view.to_cols_array_2d(),
            sway_a: mods.sway_a.to_cols_array_2d(),
            sway_b: mods.sway_b.to_cols_array_2d(),
            into_mat: mods.into.to_cols_array_2d(),
            outof_mat: mods.outof.to_cols_array_2d(),
            legs_lap: [mods.legs.x, mods.legs.y, mods.legs.z, mods.lap],
            tie_chair: [mods.tie.x, mods.tie.y, mods.tie.z, mods.chair],
            leg_a: [mods.leg_a.x, mods.leg_a.y, mods.leg_a.z, 0.0],
            leg_b: [mods.leg_b.x, mods.leg_b.y, mods.leg_b.z, 0.0],
        };
        queue.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&frame_u));

        let mut bone_mats = [[[0.0f32; 4]; 4]; 64];
        if let Some(body) = stage.body() {
            for (i, m) in body.bone_matrices().into_iter().take(64).enumerate() {
                bone_mats[i] = m.to_cols_array_2d();
            }
        }
        queue.write_buffer(&self.bones_buf, 0, bytemuck::cast_slice(&bone_mats));

        // Shadow uniform
        let shadow_model = Mat4::from_scale_rotation_translation(
            Vec3::new(stage.shadow_scale_x, 1.0, 1.0),
            Quat::IDENTITY,
            stage.shadow_position,
        );
        let sh_mu = MaterialUniforms {
            model: shadow_model.to_cols_array_2d(),
            flags: [0, 4, 0, 1],
            params: [0.0, stage.shadow_opacity, 0.0, 0.0],
            fingers: [[0.0; 4]; 4],
            thumb_base: [0.0; 4],
            thumb_tip: [0.0; 4],
            knuckles: [[0.0; 4]; 14],
        };
        queue.write_buffer(&self.shadow_part.mat_buf, 0, bytemuck::bytes_of(&sh_mu));

        // Being uniforms
        let over_skirt = match &stage.being {
            BeingKind::Person(b) => b.style.bottom == Bottom::Skirt || b.style.top.coat(),
            BeingKind::Companion(_) => false,
        };
        let mut node_cache: HashMap<usize, Mat4> = HashMap::new();
        for part in &self.being_parts {
            let model = *node_cache
                .entry(part.node)
                .or_insert_with(|| stage.being.graph().transform_from_root(part.node));
            let (mode, shade, is_sk, use_face) = material_flags(part.material, part.skinned, over_skirt);
            let hand_idx = match part.material {
                MaterialKind::Hand(i) | MaterialKind::HandLine(i) => i,
                _ => 0,
            };
            let mut kn = [[0.0f32; 4]; 14];
            if let Some(body) = stage.body() {
                if mode == 6 {
                    for (k, &p) in body.knuckles[hand_idx].iter().take(14).enumerate() {
                        kn[k] = [p.x, p.y, p.z, 0.0];
                    }
                }
            }
            let mu = MaterialUniforms {
                model: model.to_cols_array_2d(),
                flags: [mode, shade, is_sk, use_face],
                params: [part.material.outline_width(), 0.0, 0.0, 0.0],
                fingers: mods.fingers[hand_idx].to_cols_array_2d(),
                thumb_base: mods.thumb_base[hand_idx].to_array(),
                thumb_tip: mods.thumb_tip[hand_idx].to_array(),
                knuckles: kn,
            };
            queue.write_buffer(&part.mat_buf, 0, bytemuck::bytes_of(&mu));
        }

        // Chair uniforms
        let chair_model = stage.chair.graph.transform_from_root(stage.chair.node);
        for part in &self.chair_parts {
            let (mode, shade, is_sk, use_face) = material_flags(part.material, false, false);
            let mu = MaterialUniforms {
                model: chair_model.to_cols_array_2d(),
                flags: [mode, shade, is_sk, use_face],
                params: [part.material.outline_width(), 0.0, 0.0, 0.0],
                fingers: [[0.0; 4]; 4],
                thumb_base: [0.0; 4],
                thumb_tip: [0.0; 4],
                knuckles: [[0.0; 4]; 14],
            };
            queue.write_buffer(&part.mat_buf, 0, bytemuck::bytes_of(&mu));
        }

        // Prop uniforms
        let mut prop_cache: HashMap<usize, Mat4> = HashMap::new();
        for part in &self.prop_parts {
            let model = *prop_cache
                .entry(part.node)
                .or_insert_with(|| stage.props.graph.transform_from_root(part.node));
            let (mode, shade, is_sk, use_face) = material_flags(part.material, false, false);
            let mu = MaterialUniforms {
                model: model.to_cols_array_2d(),
                flags: [mode, shade, is_sk, use_face],
                params: [part.material.outline_width(), 1.0, 0.0, 0.0],
                fingers: [[0.0; 4]; 4],
                thumb_base: [0.0; 4],
                thumb_tip: [0.0; 4],
                knuckles: [[0.0; 4]; 14],
            };
            queue.write_buffer(&part.mat_buf, 0, bytemuck::bytes_of(&mu));
        }

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("mascot-3d-pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.color_msaa_view,
                depth_slice: None,
                resolve_target: Some(&self.resolved_view),
                ops: Operations {
                    load: LoadOp::Clear(Color::TRANSPARENT),
                    store: StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.depth_msaa_view,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.0),
                    store: StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        pass.set_bind_group(0, &self.frame_group, &[]);
        let hide_inner = match &stage.being {
            BeingKind::Person(b) => b.inner_hidden || b.mods.chair > 0.35,
            BeingKind::Companion(_) => false,
        };
        let being_graph = stage.being.graph();
        let chair_hidden = stage.chair.hidden();
        for outline_pass in [false, true] {
            pass.set_pipeline(if outline_pass {
                &self.pipeline_outline
            } else {
                &self.pipeline_solid
            });
            for part in &self.being_parts {
                if part.material.is_outline() != outline_pass {
                    continue;
                }
                if being_graph.is_hidden(part.node) {
                    continue;
                }
                if hide_inner && part.material == MaterialKind::Inner {
                    continue;
                }
                pass.set_bind_group(1, &part.mat_group, &[]);
                pass.set_vertex_buffer(0, part.vb.slice(..));
                pass.set_index_buffer(part.ib.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..part.index_count, 0, 0..1);
            }
            if !chair_hidden {
                for part in &self.chair_parts {
                    if part.material.is_outline() != outline_pass {
                        continue;
                    }
                    pass.set_bind_group(1, &part.mat_group, &[]);
                    pass.set_vertex_buffer(0, part.vb.slice(..));
                    pass.set_index_buffer(part.ib.slice(..), IndexFormat::Uint32);
                    pass.draw_indexed(0..part.index_count, 0, 0..1);
                }
            }
            for part in &self.prop_parts {
                if part.material.is_outline() != outline_pass {
                    continue;
                }
                if stage.props.graph.is_hidden(part.node) {
                    continue;
                }
                pass.set_bind_group(1, &part.mat_group, &[]);
                pass.set_vertex_buffer(0, part.vb.slice(..));
                pass.set_index_buffer(part.ib.slice(..), IndexFormat::Uint32);
                pass.draw_indexed(0..part.index_count, 0, 0..1);
            }
        }
        if !stage.shadow_hidden && stage.shadow_opacity > 0.001 {
            pass.set_pipeline(&self.pipeline_shadow);
            pass.set_bind_group(1, &self.shadow_part.mat_group, &[]);
            pass.set_vertex_buffer(0, self.shadow_part.vb.slice(..));
            pass.set_index_buffer(self.shadow_part.ib.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..self.shadow_part.index_count, 0, 0..1);
        }
    }

    pub fn render_stage_to_rgba(
        device: &Device,
        queue: &Queue,
        stage: &mut SceneStage,
        width: u32,
        height: u32,
    ) -> Vec<u8> {
        let mut gpu_stage = Self::new(device, queue, stage, width, height);
        gpu_stage.capture_rgba(device, queue, stage)
    }

    pub fn capture_rgba(&mut self, device: &Device, queue: &Queue, stage: &mut SceneStage) -> Vec<u8> {
        let (width, height) = self.target_size;
        let unpadded = width * 4;
        let align = gpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded = unpadded.div_ceil(align) * align;
        let readback = device.create_buffer(&BufferDescriptor {
            label: Some("mascot-readback"),
            size: (padded * height) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        self.render(device, queue, &mut encoder, stage);
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                texture: &self.resolved,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            TexelCopyBufferInfo {
                buffer: &readback,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            Extent3d { width, height, depth_or_array_layers: 1 },
        );
        queue.submit([encoder.finish()]);

        let slice = readback.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        device.poll(gpu::PollType::Wait { submission_index: None, timeout: None }).ok();
        rx.recv().expect("map channel").expect("map readback");

        let mapped = slice.get_mapped_range().expect("mapped readback");
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&mapped[start..start + unpadded as usize]);
        }
        drop(mapped);
        readback.unmap();
        out
    }

    pub fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
        if let Some(parent) = path.parent() && !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let w = std::io::BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba).map_err(|e| e.to_string())
    }
}

#[allow(dead_code)]
fn _keep_imports_used() -> (Vec2, Vec4) {
    (Vec2::ZERO, Vec4::ZERO)
}
