use std::{collections::HashMap, mem};
use cosmic_text::{CacheKey, FontSystem, SwashCache, SwashContent};
use etagere::{AtlasAllocator, Allocation, size2};
use wgpu::{AddressMode, BindGroup, BindGroupEntry, BindGroupLayout, BindGroupLayoutEntry, BindingResource, BindingType, Sampler, SamplerDescriptor, ShaderStages, TextureSampleType, TextureViewDimension};

use super::pipelines::Vertex;

#[derive(Clone, Copy)]
pub struct GlyphEntry {
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub size: [f32; 2],
    pub offset: [f32; 2],
}

pub struct GlyphAtlas {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    allocator: AtlasAllocator,
    size: i32,
    cache: HashMap<CacheKey, (Allocation, GlyphEntry)>,
    sampler: Sampler,
    pub bindgroup: BindGroup,
    pub layout: BindGroupLayout
}

impl GlyphAtlas {
    fn create_texture(device: &wgpu::Device, size: i32) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Glyph Atlas"),
            size: wgpu::Extent3d {
                width: size as u32,
                height: size as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    pub fn new(device: &wgpu::Device, initial_size: i32) -> Self {
        let (texture, view) = Self::create_texture(device, initial_size);
        let allocator = AtlasAllocator::new(size2(initial_size, initial_size));
        let sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("glyph sampler"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("atlas bindgroup_layout"),
            entries: &[
                BindGroupLayoutEntry {
                    count: None,
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture { 
                        sample_type: TextureSampleType::Float {filterable: true}, 
                        view_dimension: TextureViewDimension::D2, 
                        multisampled: false
                    }
                },
                BindGroupLayoutEntry {
                    count: None,
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
                }
            ]
        });

        let bindgroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("atlas bindgroup"),
            layout: &layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view)
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler)
                }
            ]
        });

        Self {
            texture,
            view,
            allocator,
            size: initial_size,
            cache: HashMap::new(),
            layout,
            sampler,
            bindgroup
        }
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    pub fn get_or_insert(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        font_system: &mut FontSystem,
        swash_cache: &mut SwashCache,
        cache_key: CacheKey,
    ) -> Option<GlyphEntry> {
        if let Some((_, entry)) = self.cache.get(&cache_key) {
            return Some(*entry);
        }

        let image = swash_cache.get_image_uncached(font_system, cache_key)?;
        let (w, h) = (image.placement.width as i32, image.placement.height as i32);
        if w == 0 || h == 0 {
            return None;
        }

        if !matches!(image.content, SwashContent::Mask) {
            return None; //TODO support others later?
        }

        let allocation = match self.allocator.allocate(size2(w, h)) {
            Some(a) => a,
            None => {
                self.grow(device);
                self.allocator.allocate(size2(w, h))?
            }
        };

        let rect = allocation.rectangle;

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: rect.min.x as u32,
                    y: rect.min.y as u32,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &image.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w as u32),
                rows_per_image: Some(h as u32),
            },
            wgpu::Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
        );

        let entry = GlyphEntry {
            uv_min: [rect.min.x as f32 / self.size as f32, rect.min.y as f32 / self.size as f32],
            uv_max: [
                (rect.min.x + w) as f32 / self.size as f32,
                (rect.min.y + h) as f32 / self.size as f32,
            ],
            size: [w as f32, h as f32],
            offset: [image.placement.left as f32, image.placement.top as f32],
        };

        self.cache.insert(cache_key, (allocation, entry));
        Some(entry)
    }

    pub fn deallocate(&mut self, cache_key: CacheKey) {
        if let Some((allocation, _)) = self.cache.remove(&cache_key) {
            self.allocator.deallocate(allocation.id);
        }
    }

    fn grow(&mut self, device: &wgpu::Device) {
        self.size *= 2;
        let (texture, view) = Self::create_texture(device, self.size);
        self.texture = texture;
        self.view = view;
        self.allocator = AtlasAllocator::new(size2(self.size, self.size));
        self.cache.clear();

        let bindgroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("atlas bindgroup"),
            layout: &self.layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&self.view)
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.sampler)
                }
            ]
        });
        self.bindgroup = bindgroup;
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct GlyphInstance {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub color_index: u32, //gpucolor4 buffer
    pub rotation: f32, //individual rotation
    pub label_pos: [f32; 2], //position of the label that owns this
    pub label_size: [f32; 2],
}

impl Vertex for GlyphInstance {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<GlyphInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 2]>() as u64,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 4]>() as u64,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 6]>() as u64,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 8]>() as u64,
                    shader_location: 5,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 9]>() as u64,
                    shader_location: 6,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 10]>() as u64,
                    shader_location: 7,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 12]>() as u64,
                    shader_location: 8,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}