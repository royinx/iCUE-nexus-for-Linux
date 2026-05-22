// src/main.rs
mod icue_nexus;
mod app_mode;
mod modes; // 💡 引入新建立的資料夾模組

use icue_nexus::ICueNexus;
use app_mode::AppMode;
// 💡 直接引入裡面所有的 Mode
use modes::{ClockMode, ShortcutMode, TodoListMode}; 

use chrono::Local;
use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use embedded_graphics::{
    draw_target::DrawTarget,
    pixelcolor::{Rgb888, RgbColor},
    prelude::*,
};
use rusttype::{point, Font, Scale};

const FONT_DATA: &[u8] = include_bytes!("font.ttf");

pub struct MemoryCanvas {
    pixels: Vec<u8>,
}

impl MemoryCanvas {
    fn new() -> Self {
        Self { pixels: vec![0u8; ICueNexus::IMAGE_SIZE] }
    }
    fn clear(&mut self) { self.pixels.fill(0); }

    // 💡 加上這段：讓其他 Mode 可以拿到這串 &[u8] 傳給 ICueNexus 
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn draw_text_rusttype(&mut self, text: &str, x_offset: i32, y_offset: i32, scale_px: f32, color: Rgb888) {
        let font = Font::try_from_bytes(FONT_DATA).expect("Error constructing Font");
        let scale = Scale::uniform(scale_px);
        let v_metrics = font.v_metrics(scale);
        let glyphs: Vec<_> = font.layout(text, scale, point(0.0, v_metrics.ascent)).collect();

        for glyph in glyphs {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                glyph.draw(|x, y, v| {
                    if v > 0.5 {
                        let pixel_x = x_offset + bounding_box.min.x + x as i32;
                        let pixel_y = y_offset + bounding_box.min.y + y as i32;

                        if pixel_x >= 0 && pixel_x < ICueNexus::SCREEN_WIDTH as i32 
                            && pixel_y >= 0 && pixel_y < ICueNexus::SCREEN_HEIGHT as i32 
                        {
                            let index = ((pixel_y as u32 * ICueNexus::SCREEN_WIDTH + pixel_x as u32) * 4) as usize;
                            self.pixels[index]     = color.b();
                            self.pixels[index + 1] = color.g();
                            self.pixels[index + 2] = color.r();
                            self.pixels[index + 3] = 255;
                        }
                    }
                });
            }
        }
    }
}

impl DrawTarget for MemoryCanvas {
    type Color = Rgb888;
    type Error = std::convert::Infallible;
    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error> where I: IntoIterator<Item = Pixel<Self::Color>> {
        for Pixel(coord, color) in pixels {
            if coord.x >= 0 && coord.x < ICueNexus::SCREEN_WIDTH as i32 && coord.y >= 0 && coord.y < ICueNexus::SCREEN_HEIGHT as i32 {
                let index = ((coord.y as u32 * ICueNexus::SCREEN_WIDTH + coord.x as u32) * 4) as usize;
                self.pixels[index]     = color.b();
                self.pixels[index + 1] = color.g();
                self.pixels[index + 2] = color.r();
                self.pixels[index + 3] = 255;
            }
        }
        Ok(())
    }
}

impl OriginDimensions for MemoryCanvas {
    fn size(&self) -> Size { Size::new(ICueNexus::SCREEN_WIDTH, ICueNexus::SCREEN_HEIGHT) }
}

pub fn calculate_text_width(text: &str, scale_px: f32) -> i32 {
    let font = Font::try_from_bytes(FONT_DATA).expect("Error constructing Font");
    let scale = Scale::uniform(scale_px);
    let v_metrics = font.v_metrics(scale);
    let glyphs: Vec<_> = font.layout(text, scale, point(0.0, v_metrics.ascent)).collect();
    if glyphs.is_empty() { return 0; }
    let min_x = glyphs.first().unwrap().pixel_bounding_box().map_or(0, |b| b.min.x);
    let max_x = glyphs.last().unwrap().pixel_bounding_box().map_or(0, |b| b.max.x);
    (max_x - min_x).max(text.len() as i32 * (scale_px * 0.5) as i32)
}

pub fn get_timestamp() -> String { Local::now().format("%Y-%m-%d %H:%M:%S").to_string() }

pub fn parse_csv_line(line: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if in_quotes && chars.peek() == Some(&'"') { cell.push('"'); chars.next(); }
            else { in_quotes = !in_quotes; }
        } else if c == ',' && !in_quotes { result.push(cell.clone()); cell.clear(); }
        else { cell.push(c); }
    }
    result.push(cell);
    result
}

fn main() -> Result<(), Box<dyn Error>> {
    // 1. 讀取命令列參數
    let args: Vec<String> = std::env::args().collect();
    let requested_mode = args.get(1).map(|s| s.to_lowercase());

    // ─── 💡 核心修改：移除所有自動檢測邏輯，只接受精確參數 ───
    let mut current_mode: Box<dyn AppMode> = match requested_mode.as_deref() {
        Some("clock") => {
            println!("[{}] [INFO] Entering Clock Mode.", get_timestamp());
            Box::new(ClockMode::new())
        }
        Some("button") => {
            println!("[{}] [INFO] Entering Shortcut Button Mode.", get_timestamp());
            Box::new(ShortcutMode::new()) // 只有指定 button 才會去載入它
        }
        Some("todo") => {
            println!("[{}] [INFO] Entering Todo List Mode.", get_timestamp());
            Box::new(TodoListMode::new())
        }
        _ => {
            // 如果連透過執行檔直接呼叫都沒給正確參數，直接結束程式
            eprintln!("[X] Error: Invalid or missing mode argument.");
            eprintln!("Usage: nexus_pad [clock | button | todo]");
            std::process::exit(1);
        }
    };

    // 2. 初始化訊號處理
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || { r.store(false, Ordering::SeqCst); })?;

    // 3. 硬體連線
    let nexus = ICueNexus::new()?;
    nexus.set_brightness(100)?;
    let mut canvas = MemoryCanvas::new();

    // 4. 模式初始化與進入主迴圈
    current_mode.init(&mut canvas, &nexus)?;

    let mut report = [0u8; 64];

    while running.load(Ordering::SeqCst) {
        let mut got_touch_report = false;
        let mut is_pressed = false;
        let mut touch_x = 0u32;

        if let Ok(bytes_read) = nexus.get_device().read_timeout(&mut report, 0) {
            if bytes_read > 0 && report[0] == 0x01 {
                got_touch_report = true;
                if report[5] == 0x01 {
                    is_pressed = true;
                    touch_x = report[6] as u32 | ((report[7] as u32) << 8);
                }
            }
        }

        current_mode.update(&mut canvas, &nexus, got_touch_report, is_pressed, touch_x)?;

        std::thread::sleep(Duration::from_millis(10));
    }

    let _ = nexus.blank_screen();
    Ok(())
}