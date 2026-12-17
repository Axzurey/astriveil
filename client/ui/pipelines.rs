use std::mem;

use wgpu::{BindGroupLayout, PipelineCompilationOptions, PipelineLayoutDescriptor, RenderPipelineDescriptor, ShaderModuleDescriptor, VertexState};

use super::{atlas::GlyphInstance, helpers::draw::{GpuQuadInstance, QuadVertex}};

pub trait Vertex {
    fn desc() -> wgpu::VertexBufferLayout<'static>;
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ColorVertex {
    pub color: [f32; 4],
    pub border_color: [f32; 4],
    pub corner_radius: [f32; 4],
    pub position: [f32; 2],
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub tex_coords: [f32; 2],
    pub rotation: f32,
    pub border_thickness: f32
}

impl ColorVertex {
    pub fn create_rect(
        position: &[f32; 2],
        size: &[f32; 2],
        color: &[f32; 4],
        border_color: &[f32; 4],
        rotation: f32,
        corner_radius: &[f32; 4],
        border_thickness: f32
    ) -> (Vec<ColorVertex>, Vec<u32>) {
        let expanded_size = [size[0] + border_thickness * 2.0, size[1] + border_thickness * 2.0];
        let center = [position[0] + size[0] / 2.0, position[1] + size[1] / 2.0];
        let rotation = rotation.to_radians();

        let corners = [
            ([position[0] - border_thickness, position[1] - border_thickness], [0., 0.]),
            ([position[0] - border_thickness, position[1] + size[1] + border_thickness], [0., 1.]),
            ([position[0] + size[0] + border_thickness, position[1] + size[1] + border_thickness], [1., 1.]),
            ([position[0] + size[0] + border_thickness, position[1] - border_thickness], [1., 0.]),
        ];

        let vertices = corners.map(|(pos, tex_coords)| ColorVertex {
            color: *color,
            border_color: *border_color,
            corner_radius: *corner_radius,
            position: pos,
            center,
            size: expanded_size,
            tex_coords,
            rotation,
            border_thickness
        }).to_vec();

        (vertices, vec![0, 1, 2, 2, 3, 0])
    }
}

impl Vertex for ColorVertex {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<ColorVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x4 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 4]>() as u64, shader_location: 1, format: wgpu::VertexFormat::Float32x4 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 8]>() as u64, shader_location: 2, format: wgpu::VertexFormat::Float32x4 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 12]>() as u64, shader_location: 3, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 14]>() as u64, shader_location: 4, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 16]>() as u64, shader_location: 5, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 18]>() as u64, shader_location: 6, format: wgpu::VertexFormat::Float32x2 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 20]>() as u64, shader_location: 7, format: wgpu::VertexFormat::Float32 },
                wgpu::VertexAttribute { offset: mem::size_of::<[f32; 21]>() as u64, shader_location: 8, format: wgpu::VertexFormat::Float32 },
            ]
        }
    }
}

pub fn create_color_pipeline(device: &wgpu::Device, _queue: &wgpu::Queue, texture_format: wgpu::TextureFormat, bindgroup_layouts: Vec<Option<&BindGroupLayout>>) -> wgpu::RenderPipeline {
    let shader = include_str!("./shaders/color_shader.wgsl");

    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("Color shader"),
        source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader))
    });

    let color_targetstate = [Some(wgpu::ColorTargetState {
        format: texture_format,
        blend: Some(wgpu::BlendState {
            alpha: wgpu::BlendComponent::OVER,
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("FRAME UI Render Pipeline"),
        layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("frame UI pipeline layout"),
            bind_group_layouts: &bindgroup_layouts,
            immediate_size: 0
        })),
        vertex: VertexState {
            module: &module,    
            entry_point: Some("vs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            buffers: &[Some(QuadVertex::desc()), Some(GpuQuadInstance::desc())]
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            targets: &color_targetstate,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: true,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        cache: None,
        multiview_mask: None
    });

    pipeline
}

pub fn create_glyph_pipeline(device: &wgpu::Device, _queue: &wgpu::Queue, texture_format: wgpu::TextureFormat, bindgroup_layouts: Vec<Option<&BindGroupLayout>>) -> wgpu::RenderPipeline {
    let shader = include_str!("./shaders/text_shader.wgsl");

    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("text shader"),
        source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader))
    });

    let color_targetstate = [Some(wgpu::ColorTargetState {
        format: texture_format,
        blend: Some(wgpu::BlendState {
            alpha: wgpu::BlendComponent::OVER,
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("text UI Render Pipeline"),
        layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("text UI pipeline layout"),
            bind_group_layouts: &bindgroup_layouts,
            immediate_size: 0
        })),
        vertex: VertexState {
            module: &module,    
            entry_point: Some("vs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            buffers: &[Some(QuadVertex::desc()), Some(GlyphInstance::desc())]
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            targets: &color_targetstate,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: true,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        cache: None,
        multiview_mask: None
    });

    pipeline
}