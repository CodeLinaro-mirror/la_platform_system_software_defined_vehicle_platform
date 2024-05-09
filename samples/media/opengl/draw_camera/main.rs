// Copyright 2024 Google LLC
//! Sample that shows how to render v4l2 camera via GL

/// NOTE: TEMPORARY CODE
/// This is just filler until camera rendering code is ready
/// Currently here for illustrative purpose (to show how
/// SDV Media sample code is being refactored for reusability)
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

fn main() -> anyhow::Result<()> {
    renderlib::render_frames(&draw_frame)
}
