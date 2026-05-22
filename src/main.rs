// src/main.rs
mod icue_nexus;

use icue_nexus::ICueNexus;
use chrono::Local;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

// ─── 引入純 Rust 繪圖與字體庫 ───
use embedded_graphics::{
    draw_target::DrawTarget,
    pixelcolor::{Rgb888, RgbColor},
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
};
use rusttype::{point, Font, Scale};

// 靜態內嵌字體數據（編譯時直接打包進二進位檔）
const FONT_DATA: &[u8] = include_bytes!("font.ttf");

struct NexusButton {
    id: usize,
    name: String,
    command: String,
    x_start: u32,
    x_end: u32,
}

// 專為 iCue Nexus 設計的純記憶體畫布
struct MemoryCanvas {
    pixels: Vec<u8>, // 格式為 [B, G, R, A, B, G, R, A, ...]
}

impl MemoryCanvas {
    fn new() -> Self {
        Self {
            pixels: vec![0u8; ICueNexus::IMAGE_SIZE],
        }
    }
    fn clear(&mut self) {
        self.pixels.fill(0);
    }

    // 🛠️ 自訂一個直接用 rusttype 繪製 TrueType 文字的方法
    fn draw_text_rusttype(&mut self, text: &str, x_offset: i32, y_offset: i32, scale_px: f32, color: Rgb888) {
        let font = Font::try_from_bytes(FONT_DATA).expect("Error constructing Font");
        let scale = Scale::uniform(scale_px);
        
        // 佈局字元
        let v_metrics = font.v_metrics(scale);
        let glyphs: Vec<_> = font.layout(text, scale, point(0.0, v_metrics.ascent)).collect();

        for glyph in glyphs {
            if let Some(bounding_box) = glyph.pixel_bounding_box() {
                // 繪製每個字元的像素點
                glyph.draw(|x, y, v| {
                    if v > 0.5 { // 灰階閾值，超過就著色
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

// 讓畫布保持支援外框矩形等圖形繪製
impl DrawTarget for MemoryCanvas {
    type Color = Rgb888;
    type Error = std::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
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
    fn size(&self) -> Size {
        Size::new(ICueNexus::SCREEN_WIDTH, ICueNexus::SCREEN_HEIGHT)
    }
}

// 🛠️ 輔助函式：用 rusttype 計算字串渲染後的精確像素總寬度
fn calculate_text_width(text: &str, scale_px: f32) -> i32 {
    let font = Font::try_from_bytes(FONT_DATA).expect("Error constructing Font");
    let scale = Scale::uniform(scale_px);
    let v_metrics = font.v_metrics(scale);
    
    let glyphs: Vec<_> = font.layout(text, scale, point(0.0, v_metrics.ascent)).collect();
    if glyphs.is_empty() {
        return 0;
    }

    let min_x = glyphs.first().unwrap().pixel_bounding_box().map_or(0, |b| b.min.x);
    let max_x = glyphs.last().unwrap().pixel_bounding_box().map_or(0, |b| b.max.x);
    
    // 粗略估算總寬度
    (max_x - min_x).max(text.len() as i32 * (scale_px * 0.5) as i32)
}

fn get_timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cell.push('"');
                chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if c == ',' && !in_quotes {
            result.push(cell.clone());
            cell.clear();
        } else {
            cell.push(c);
        }
    }
    result.push(cell);
    result
}

fn load_buttons() -> Vec<NexusButton> {
    let mut buttons = Vec::new();
    let file_path = "./button.csv";

    let file = match File::open(file_path) {
        Ok(f) => f,
        Err(_) => {
            println!("[{}] [WARN] button.csv missing.", get_timestamp());
            return buttons;
        }
    };

    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    // 跳過第一行的 Header (button_name,button_command)
    if lines.next().is_some() {
        let mut count = 0;
        for line_result in lines {
            if let Ok(line) = line_result {
                let trimmed = line.trim();
                if trimmed.is_empty() { continue; }
                let fields = parse_csv_line(trimmed);
                
                // 💡 關鍵修改：現在欄位總數變成 2 個了
                if fields.len() >= 2 {
                    let name = fields[0].trim().to_string(); // 💡 現在第 0 欄是名稱
                    let cmd = fields[1].trim().to_string();  // 💡 現在第 1 欄是指令
                    if !name.is_empty() && !cmd.is_empty() {
                        count += 1;
                        buttons.push(NexusButton {
                            id: count, // 自動生成 1, 2, 3, 4, 5，剛好對應排列順序
                            name,
                            command: cmd,
                            x_start: 0,
                            x_end: 0,
                        });
                    }
                }
            }
        }
    }
    buttons
}

// 將渲染所有按鈕的邏輯抽成一個獨立函式，支援傳入「被按下的按鈕編號」來做反白
fn render_all_buttons(canvas: &mut MemoryCanvas, buttons: &[NexusButton], pressed_idx: Option<usize>) {
    canvas.clear();

    // 顏色定義
    let border_color = Rgb888::new(85, 85, 85);       // 外框灰
    let normal_bg = Rgb888::new(0, 0, 0);            // 正常背景：黑
    let normal_text = Rgb888::new(204, 204, 204);     // 正常文字：亮灰
    
    let invert_bg = Rgb888::new(220, 220, 220);       // 反白背景：亮灰白
    let invert_text = Rgb888::new(0, 0, 0);          // 反白文字：黑

    for (i, btn) in buttons.iter().enumerate() {
        // 判斷目前這個按鈕是不是正被按著
        let is_this_pressed = pressed_idx == Some(i);

        let bg_color = if is_this_pressed { invert_bg } else { normal_bg };
        let current_text_color = if is_this_pressed { invert_text } else { normal_text };

        let gap_style = PrimitiveStyleBuilder::new().fill_color(border_color).build();
        let bg_style = PrimitiveStyleBuilder::new().fill_color(bg_color).build();

        // 1. 畫外框
        Rectangle::new(Point::new(btn.x_start as i32 + 1, 1), Size::new(btn.x_end - btn.x_start - 2, 46))
            .into_styled(gap_style)
            .draw(canvas)
            .unwrap();

        // 2. 挖空內部（或填滿反白背景）
        Rectangle::new(Point::new(btn.x_start as i32 + 2, 2), Size::new(btn.x_end - btn.x_start - 4, 44))
            .into_styled(bg_style)
            .draw(canvas)
            .unwrap();

        // 3. 垂直/水平置中畫文字
        let font_size = 14.0;
        let text_w = calculate_text_width(&btn.name, font_size);
        let btn_w = (btn.x_end - btn.x_start) as i32;
        
        let text_x = btn.x_start as i32 + (btn_w - text_w) / 2;
        let text_y = (ICueNexus::SCREEN_HEIGHT as i32 - font_size as i32) / 2 - 1; 

        canvas.draw_text_rusttype(&btn.name, text_x, text_y, font_size, current_text_color);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || { r.store(false, Ordering::SeqCst); })?;

    let mut valid_buttons = load_buttons();
    let button_count = valid_buttons.len();

    let btn_width = if button_count > 0 { ICueNexus::SCREEN_WIDTH / button_count as u32 } else { 0 };
    for (i, btn) in valid_buttons.iter_mut().enumerate() {
        btn.x_start = i as u32 * btn_width;
        btn.x_end = if i == button_count - 1 { ICueNexus::SCREEN_WIDTH } else { btn.x_start + btn_width };
    }

    let nexus = ICueNexus::new()?;
    nexus.set_brightness(100)?;

    let mut canvas = MemoryCanvas::new();
    let text_color = Rgb888::new(204, 204, 204);

    // 快捷鍵模式：初始化渲染一次（無按鈕被按下）
    if button_count > 0 {
        render_all_buttons(&mut canvas, &valid_buttons, None);
        nexus.show_image(&canvas.pixels)?;
    }

    let mut report = [0u8; 64];
    let mut current_pressed_btn: Option<usize> = None; // 追蹤當前哪一個按鈕被按著
    let mut release_counter = 0;                       // 放開訊號的連續次數計數器
    let mut last_clock_update = Instant::now() - Duration::from_millis(500);

    while running.load(Ordering::SeqCst) {
        // 時鐘模式
        if button_count == 0 {
            if last_clock_update.elapsed() >= Duration::from_millis(500) {
                canvas.clear();
                let time_str = Local::now().format("%H:%M:%S").to_string();
                
                let font_size = 26.0;
                let text_w = calculate_text_width(&time_str, font_size);
                
                let x = (ICueNexus::SCREEN_WIDTH as i32 - text_w) / 2;
                let y = (ICueNexus::SCREEN_HEIGHT as i32 - font_size as i32) / 2 - 2;

                canvas.draw_text_rusttype(&time_str, x, y, font_size, text_color);

                nexus.show_image(&canvas.pixels)?;
                last_clock_update = Instant::now();
            }
        }

        // 🛠️ 觸控監聽與新防抖邏輯
        let mut got_touch_report = false;

        if let Ok(bytes_read) = nexus.get_device().read_timeout(&mut report, 0) {
            if bytes_read > 0 && report[0] == 0x01 {
                if report[5] == 0x01 {
                    // ─── 🟢 硬體確定：手指依然按著 ───
                    got_touch_report = true;
                    release_counter = 0; // 只要還按著，就重置放開計數器

                    if button_count > 0 {
                        let raw_x = report[6] as u32 | ((report[7] as u32) << 8);
                        let mut btn_idx = (raw_x / btn_width) as usize;
                        if btn_idx >= button_count { btn_idx = button_count - 1; }

                        // 如果按下的按鈕變了（例如剛按下，或劃到隔壁按鈕），立刻切換
                        if current_pressed_btn != Some(btn_idx) {
                            current_pressed_btn = Some(btn_idx);
                            
                            // 重新渲染有反白效果的畫面
                            render_all_buttons(&mut canvas, &valid_buttons, current_pressed_btn);
                            nexus.show_image(&canvas.pixels)?;

                            // 執行對應的指令
                            let target_btn = &valid_buttons[btn_idx];
                            if target_btn.command == "exit 0" { break; }

                            println!("[TRIGGER] Clicked Key #{}. Executing...", target_btn.id);
                            let _ = Command::new("sh").arg("-c").arg(&target_btn.command).spawn();
                        }
                    }
                }
            }
        }

        // ─── 🔴 防抖處理（移出讀取區塊，解決 read_timeout 回傳 0 沒反應的問題） ───
        // 如果目前畫面是「按著」的狀態，且這次迴圈硬體「沒有」明確回傳按著（無論是讀到放開還是沒讀到資料）
        if current_pressed_btn.is_some() && !got_touch_report {
            release_counter += 1;

            // 每一個迴圈 10ms，連續 10 次（約 100ms）沒讀到按下，就判定為真正放開
            if release_counter >= 10 {
                current_pressed_btn = None;
                release_counter = 0; // 重置計數器
                
                // 還原回沒有按鈕被按下的正常畫面
                render_all_buttons(&mut canvas, &valid_buttons, None);
                nexus.show_image(&canvas.pixels)?;
                println!("[RELEASE] Button released successfully.");
            }
        }

        std::thread::sleep(Duration::from_millis(10));
    }

    let _ = nexus.blank_screen();
    Ok(())
}