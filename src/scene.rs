//! Night Coder as one window draws it.

use crate::art::{self, GLASS, HEAD};
use crate::gpu::Gpu;
use crate::model::{Layout, Model};
use crate::options::Options;
use crate::text::{self, Cell, Lettering};
use bytemuck::{Pod, Zeroable};
use wgpu::TextureFormat::{R8Unorm, Rgba8Unorm};

/// The time between frames, in seconds.
pub const STEP: f32 = 1.0 / 60.0;
/// How long the picture takes to fade once its time is up.
const FADE_OUT: f32 = 20.0;
const MOST: usize = 24;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Width, height, time, sync.
    view: [f32; 4],
    glass: [f32; 4],
    /// Head x and y, number of thoughts, flash.
    head: [f32; 4],
    /// Offset x and y, scale, light.
    place: [f32; 4],
    /// Head ring, screen ring, head tilt, head bob.
    rings: [f32; 4],
    /// Antenna, left hand, right hand, charge.
    limbs: [f32; 4],
    window: [f32; 4],
    /// Right elbow and wrist.
    arm: [f32; 4],
    /// Mug x and y, its tilt, and how strongly it steams.
    mug: [f32; 4],
    /// The way the right hand points.
    grip: [f32; 4],
    /// Cloud, rain, snow, lightning.
    weather: [f32; 4],
    /// Fog, wind, where the lightning strikes.
    air: [f32; 4],
    /// Owl x and y, whether it is there, how open its eyes are.
    owl: [f32; 4],
    /// Wings, turn of the face, puff.
    owl_pose: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sprite {
    centre: [f32; 2],
    half: [f32; 2],
    uv0: [f32; 2],
    uv1: [f32; 2],
    colour: [f32; 4],
    turn: [f32; 4],
}

/// 1 while the picture shows, falling to 0 once it has had `dark_after` seconds, so that nothing
/// burns into the display. None means that it never goes dark.
pub fn brightness(seconds: f32, dark_after: Option<f32>) -> f32 {
    dark_after.map_or(1.0, |end| ((end - seconds) / FADE_OUT).clamp(0.0, 1.0))
}

struct Picture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: (u32, u32),
    bytes: u32,
}

impl Picture {
    fn new(
        gpu: &Gpu,
        (width, height): (u32, u32),
        format: wgpu::TextureFormat,
        bytes: u32,
    ) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            size: (width, height),
            bytes,
        }
    }

    fn fill(&self, gpu: &Gpu, data: &[u8]) {
        let (width, height) = self.size;
        gpu.queue.write_texture(
            self.texture.as_image_copy(),
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * self.bytes),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
}

pub struct Scene {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    sprites: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// Room, desk and chair, robot, its seams, computer screen, ideas.
    pictures: [Picture; 6],
    cells: Vec<Cell>,
    lettering: Lettering,
    model: Model,
    /// How far the model has been moved on, in seconds.
    moved: f32,
    /// How fast things happen; 1 is as designed.
    pace: f32,
    painted: Option<((u32, u32), Layout)>,
    lettered: Option<crate::model::Editor>,
}

impl Scene {
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        seed: u64,
        options: &Options,
    ) -> Result<Self, String> {
        let device = &gpu.device;
        let lettering = Lettering::new()?;
        let (atlas, cells) = lettering.atlas();
        let screen = (text::SCREEN.0 as u32, text::SCREEN.1 as u32);
        let pictures = [
            Picture::new(gpu, size, Rgba8Unorm, 4),
            Picture::new(gpu, size, Rgba8Unorm, 4),
            Picture::new(gpu, size, Rgba8Unorm, 4),
            Picture::new(gpu, size, Rgba8Unorm, 4),
            Picture::new(gpu, screen, Rgba8Unorm, 4),
            Picture::new(
                gpu,
                (text::ATLAS.0 as u32, text::ATLAS.1 as u32),
                R8Unorm,
                1,
            ),
        ];
        pictures[5].fill(gpu, &atlas);

        let shader = device.create_shader_module(wgpu::include_wgsl!("nightcoder.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("night coder"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let buffer = |size: usize, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniforms = buffer(size_of::<Uniforms>(), wgpu::BufferUsages::UNIFORM);
        let sprites = buffer(MOST * size_of::<Sprite>(), wgpu::BufferUsages::STORAGE);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut entries = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: sprites.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ];
        for (i, picture) in pictures.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: 3 + i as u32,
                resource: wgpu::BindingResource::TextureView(&picture.view),
            });
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        });
        let model = Model::new(
            size.0 as f32 / size.1 as f32,
            seed,
            text::lengths(),
            options.failures(),
        );
        Ok(Self {
            pipeline,
            uniforms,
            sprites,
            group,
            pictures,
            cells,
            lettering,
            model,
            moved: 0.0,
            pace: options.pace(),
            painted: None,
            lettered: None,
        })
    }

    /// Moves everything on to `time` seconds from the start.
    pub fn advance(&mut self, time: f32) {
        while self.moved + STEP / 2.0 < time {
            self.model.step(STEP * self.pace);
            self.moved += STEP;
        }
    }

    /// Sets the weather and calls the owl, to look at them.
    pub fn force_sky(&mut self, weather: crate::sky::Weather) {
        self.model.force_sky(weather);
    }

    /// Draws things as they are, on a target of `shown` pixels, at no more than `brightness`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        shown: (u32, u32),
        brightness: f32,
    ) {
        let size = self.pictures[0].size;
        let layout = self.model.layout;
        // The painted layers only change when the scene moves, which it does in the dark.
        if self.painted != Some((size, layout)) {
            let layers = art::layers(size.0, size.1, layout);
            for (picture, data) in self.pictures.iter().zip([
                &layers.room,
                &layers.front,
                &layers.robot,
                &layers.seams,
            ]) {
                picture.fill(gpu, data);
            }
            self.painted = Some((size, layout));
        }
        if self.lettered.as_ref() != Some(&self.model.editor) {
            self.pictures[4].fill(gpu, &self.lettering.screen(&self.model.editor));
            self.lettered = Some(self.model.editor.clone());
        }

        let sprites: Vec<Sprite> = self
            .model
            .thoughts
            .iter()
            .take(MOST)
            .map(|t| {
                let cell = self.cells[t.idea];
                let half = t.tall / 2.0;
                let uv = |x: usize, y: usize| {
                    [
                        x as f32 / text::ATLAS.0 as f32,
                        y as f32 / text::ATLAS.1 as f32,
                    ]
                };
                Sprite {
                    centre: t.centre,
                    half: [half * cell.w as f32 / cell.h as f32, half],
                    uv0: uv(cell.x, cell.y),
                    uv1: uv(cell.x + cell.w, cell.y + cell.h),
                    colour: t.colour,
                    turn: [t.lean, t.depth, 0.0, 0.0],
                }
            })
            .collect();
        let pose = self.model.pose;
        let light = pose.light * brightness;
        let out = pose.outside;
        let uniforms = Uniforms {
            view: [shown.0 as f32, shown.1 as f32, self.model.time, pose.sync],
            glass: GLASS,
            head: [HEAD[0], HEAD[1], sprites.len() as f32, pose.flash],
            place: [layout.offset[0], layout.offset[1], layout.scale, light],
            rings: [pose.head_ring, pose.screen_ring, pose.tilt, pose.bob],
            limbs: [pose.antenna, pose.left_hand, pose.right_hand, pose.charge],
            window: art::window(layout.mirrored),
            arm: [pose.elbow[0], pose.elbow[1], pose.wrist[0], pose.wrist[1]],
            mug: [pose.mug[0], pose.mug[1], pose.mug_tilt, pose.steam],
            grip: [pose.grip[0], pose.grip[1], 0.0, 0.0],
            weather: [out.cloud, out.rain, out.snow, out.bolt],
            air: [out.fog, out.wind, out.bolt_at, 0.0],
            owl: [
                out.owl.at[0],
                out.owl.at[1],
                f32::from(u8::from(out.owl.here)),
                out.owl.eyes,
            ],
            owl_pose: [out.owl.flap, out.owl.turn, out.owl.puff, 0.0],
        };
        gpu.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
        if !sprites.is_empty() {
            gpu.queue
                .write_buffer(&self.sprites, 0, bytemuck::cast_slice(&sprites));
        }
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            // While dark, the cleared black frame is all that is needed.
            if light > 0.0 {
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_dark_only_when_asked() {
        assert_eq!(brightness(0.0, Some(900.0)), 1.0);
        assert_eq!(brightness(890.0, Some(900.0)), 0.5);
        assert_eq!(brightness(1000.0, Some(900.0)), 0.0);
        assert_eq!(brightness(1e6, None), 1.0);
    }
}
