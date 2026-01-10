// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Sample that shows how to render to multiple displays on SDV Media,
//! using DRM/GBM/OpenGL APIs.
//!
//! NOT FOR PRODUCTION USE

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use drm::control::atomic::AtomicModeReq;

use log::info;

use anyhow::Context;
use anyhow::Result;

fn draw_frame(display_id: usize) {
    let mut rgb: [f32; 3] = [0.; 3];
    rgb[display_id % 3] = 1.;
    // SAFETY: glClearColor/glClear/glFlush do not have preconditions.
    unsafe {
        gl_bindgen::glClearColor(rgb[0], rgb[1], rgb[2], 1f32);
        gl_bindgen::glClear(gl_bindgen::GL_COLOR_BUFFER_BIT);
    }
}

fn main() -> Result<()> {
    sdv_log::init_logger("sdv_multi_display_sample_rust")?;

    let mut render_context = renderlib::RenderContext::new()?;
    let mut fps_counters = HashMap::new();
    let mut last_fps_print = Instant::now();
    let fps_print_interval = Duration::from_secs(3);

    info!("enter render loop");
    loop {
        // Render a frame on each display that reports being ready for rendering.
        let mut ready_crtcs: Vec<_> = render_context.wait_for_page_flip()?.collect();
        ready_crtcs.sort_by_key(|&v| u32::from(v));
        let mut req = AtomicModeReq::new();
        for (i, &crtc) in ready_crtcs.iter().enumerate() {
            let display = render_context.get_display(&crtc).context("unexpected crtc")?;
            display.bind_for_gl()?;
            draw_frame(i);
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
            info!("FPS: {fps:?}");
            last_fps_print = now;
        }
    }
}
