// Copyright 2024 Google LLC

//! A simple frame rate counter utility
//!
//! NOT FOR PRODUCTION USE

use std::time::Instant;

/// Stores data needed for frame rate math
pub struct FpsCounter {
    /// Time this FPS counter was started
    start: Instant,

    /// Number of frame rendered since `start`
    frames: usize,
}

/// Encapsulates typical actions needed for frame
/// rate tracking
impl FpsCounter {
    /// Initialize
    pub fn new() -> Self {
        Self { start: Instant::now(), frames: 0 }
    }

    /// Resets data for this counter
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Increases number of frames recorded
    pub fn mark_frame(&mut self) {
        self.frames += 1;
    }

    /// Calculates frame rate based on current time,
    /// number of frames, and the start time
    pub fn current_fps(&self) -> f32 {
        let time_delta = Instant::now() - self.start;
        self.frames as f32 / time_delta.as_secs_f32()
    }
}

impl Default for FpsCounter {
    fn default() -> Self {
        Self::new()
    }
}
