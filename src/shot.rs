//! Draws one moment without a window and saves it, and says how long a frame took to draw.

use crate::gpu::Gpu;
use crate::options::Options;
use crate::scene::Scene;
use crate::sky::WEATHERS;

pub fn save(args: &[String]) -> Result<(), String> {
    let usage = "Usage: /shot <seconds> <file.png> [width height [weather]]";
    let time: f32 = args.first().and_then(|a| a.parse().ok()).ok_or(usage)?;
    let path = args.get(1).ok_or(usage)?;
    let number = |i: usize, usual| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(usual);
    let (width, height): (u32, u32) = (number(2, 2560), number(3, 1440));

    let gpu = Gpu::new()?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut scene = Scene::new(&gpu, format, (width, height), 7, &Options::default())?;
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    scene.advance(time);
    scene.draw(&gpu, &view, (width, height), 1.0);
    let wait = || {
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())
    };
    wait()?;
    // A second of animation, to time it.
    let started = std::time::Instant::now();
    for frame in 1..=60 {
        scene.advance(time + frame as f32 / 60.0);
        scene.draw(&gpu, &view, (width, height), 1.0);
        wait()?;
    }
    let each = started.elapsed().as_secs_f32() * 1000.0 / 60.0;
    // Back to the moment asked for, drawn afresh.
    let mut scene = Scene::new(&gpu, format, (width, height), 7, &Options::default())?;
    // A weather by name also brings the owl.
    if let Some(name) = args.get(4) {
        let weather = WEATHERS
            .iter()
            .find(|w| w.0 == name)
            .ok_or("No such weather.")?;
        scene.force_sky(weather.1);
    }
    scene.advance(time);
    scene.draw(&gpu, &view, (width, height), 1.0);

    let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        size,
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    wait()?;
    gpu.check()?;
    let pixels: Vec<u8> = buffer
        .slice(..)
        .get_mapped_range()
        .map_err(|e| e.to_string())?
        .chunks(row as usize)
        .flat_map(|line| &line[..(width * 4) as usize])
        .copied()
        .collect();

    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .and_then(|mut w| w.write_image_data(&pixels))
        .map_err(|e| e.to_string())?;
    println!("{path}: {width} x {height} at {time} s, {each:.1} ms a frame.");
    Ok(())
}
