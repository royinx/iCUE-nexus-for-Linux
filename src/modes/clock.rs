// src/modes/clock.rs
use crate::app_mode::AppMode;
use crate::MemoryCanvas;
use crate::icue_nexus::ICueNexus;
use crate::calculate_text_width;
use chrono::Local;
use embedded_graphics::pixelcolor::Rgb888;
use std::time::{Duration, Instant};

pub struct ClockMode {
    last_update: Instant,
    text_color: Rgb888,
}

impl ClockMode {
    pub fn new() -> Self {
        Self {
            last_update: Instant::now() - Duration::from_millis(500),
            text_color: Rgb888::new(204, 204, 204),
        }
    }
}

impl AppMode for ClockMode {
    fn update(
        &mut self,
        canvas: &mut MemoryCanvas,
        nexus: &ICueNexus,
        _got_touch: bool,
        _is_pressed: bool,
        _touch_x: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.last_update.elapsed() >= Duration::from_millis(500) {
            canvas.clear();
            let time_str = Local::now().format("%H:%M:%S").to_string();
            
            let font_size = 26.0;
            let text_w = calculate_text_width(&time_str, font_size);
            
            let x = (ICueNexus::SCREEN_WIDTH as i32 - text_w) / 2;
            let y = (ICueNexus::SCREEN_HEIGHT as i32 - font_size as i32) / 2 - 2;

            canvas.draw_text_rusttype(&time_str, x, y, font_size, self.text_color);
            nexus.show_image(&canvas.pixels)?;
            
            self.last_update = Instant::now();
        }
        Ok(())
    }
}