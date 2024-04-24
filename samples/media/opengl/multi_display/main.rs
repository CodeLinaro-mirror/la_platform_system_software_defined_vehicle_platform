// Copyright 2024 Google LLC

//! Sample that shows how to render to multiple displays on SDV Media,
//! using DRM/GBM/OpenGL APIs.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use drm::control::atomic::AtomicModeReq;

use log::info;

use anyhow::Context;
use anyhow::Result;

fn draw_frame(display_id: u32, frame_idx: i32) {
    let intensity = (frame_idx % 120 - 60).abs() as f32 / 60.0f32;
    let rgb = match display_id % 3 {
        0 => (intensity, 0.0f32, 0.0f32),
        1 => (0.0f32, intensity, 0.0f32),
        2 => (0.0f32, 0.0f32, intensity),
        _ => unreachable!(),
    };
    // SAFETY: glClearColor/glClear/glFlush do not have preconditions.
    unsafe {
        gl_bindgen::glClearColor(rgb.0, rgb.1, rgb.2, 0.5f32);
        gl_bindgen::glClear(gl_bindgen::GL_COLOR_BUFFER_BIT);
    }
}

fn main() -> Result<()> {
    let mut render_context = renderlib::RenderContext::new()?;
    let mut fps_counters = HashMap::new();
    let mut last_fps_print = Instant::now();
    let fps_print_interval = Duration::from_secs(3);

    info!("enter render loop");
    for i in 1.. {
        // Render a frame on each display that reports being ready for rendering.
        let ready_crtcs = render_context.wait_for_page_flip()?;
        let mut req = AtomicModeReq::new();
        for crtc in ready_crtcs {
            let display = render_context.get_display(&crtc).context("unexpected crtc")?;
            display.bind_for_gl()?;
            draw_frame(crtc.into(), i);
            display.page_flip(&mut req)?;

            fps_counters.entry(crtc).or_insert_with(framecounter::FpsCounter::new).mark_frame();
        }
        // SAFETY: glFinish does not have preconditions.
        unsafe { gl_bindgen::glFinish() };

        render_context.page_flip(req)?;

        // Print estimated FPS from time to time.
        let now = Instant::now();
        if now.duration_since(last_fps_print) > fps_print_interval {
            let mut fps = Vec::new();
            for (crtc, counter) in fps_counters.iter_mut() {
                fps.push(format!("{:?}: {}", crtc, counter.current_fps()));
                counter.reset();
            }
            info!("FPS: {:?}", fps);
            last_fps_print = now;
        }
    }

    Ok(())
}
