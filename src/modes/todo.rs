// src/modes/todo.rs
use crate::app_mode::AppMode;
use crate::MemoryCanvas;
use crate::icue_nexus::ICueNexus;
use embedded_graphics::{
    mono_font::{ascii::{FONT_6X10, FONT_8X13}, MonoTextStyle},
    pixelcolor::Rgb888,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyleBuilder},
    text::Text,
};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

const JSON_PATH: &str = "todo.json";

// ─── 📦 資料結構定義 ───

#[derive(Serialize, Deserialize, Clone, Debug)]
struct TodoData {
    todo: Vec<String>,
    done: Vec<String>,
}

enum TouchArea {
    Prev,
    Next,
    Complete,
    None,
}

// ─── ⚙️ TodoListMode 主結構體 ───

pub struct TodoListMode {
    data: TodoData,
    current_index: usize,
    
    // 觸控防抖
    last_touch_time: Instant,
    was_pressed_last_frame: bool,

    // 核心邏輯：處理「撳完 Complete 之後等 3 秒」的狀態
    completed_time: Option<Instant>,
}

impl TodoListMode {
    pub fn new() -> Self {
        let data = Self::load_json().unwrap_or_else(|_| {
            TodoData {
                todo: vec![
                    "Buy some milk".to_string(),
                    "Rust coding task".to_string(),
                    "Clean the desk".to_string(),
                ],
                done: vec![],
            }
        });

        Self {
            data,
            current_index: 0,
            last_touch_time: Instant::now(),
            was_pressed_last_frame: false,
            completed_time: None,
        }
    }

    fn load_json() -> Result<TodoData, Box<dyn std::error::Error>> {
        let mut file = File::open(JSON_PATH)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        let data: TodoData = serde_json::from_str(&contents)?;
        Ok(data)
    }

    fn save_json(&self) -> Result<(), Box<dyn std::error::Error>> {
        let json_str = serde_json::to_string_pretty(&self.data)?;
        let mut file = File::create(JSON_PATH)?;
        file.write_all(json_str.as_bytes())?;
        Ok(())
    }

    fn detect_touch_area(&self, x: u32) -> TouchArea {
        if x < 480 {
            TouchArea::Complete
        } else if x >= 480 && x < 560 {
            TouchArea::Prev
        } else if x >= 560 && x <= 640 {
            TouchArea::Next
        } else {
            TouchArea::None
        }
    }

    fn redraw(&self, canvas: &mut MemoryCanvas) {
        canvas.clear(); 

        // 💡 修正：Item 換成較大號的 FONT_8X13 字體（Baseline y 軸從 28 改成 30 看起來更靠中）
        let style_item_text = MonoTextStyle::new(&FONT_8X13, Rgb888::WHITE);
        let style_item_completed = MonoTextStyle::new(&FONT_8X13, Rgb888::new(120, 120, 120));
        
        // 按鈕維持 FONT_6X10
        let style_btn = MonoTextStyle::new(&FONT_6X10, Rgb888::new(0, 255, 255)); 
        let style_empty_text = MonoTextStyle::new(&FONT_6X10, Rgb888::WHITE);

        // 分隔線樣式 (灰色)
        let line_style = PrimitiveStyleBuilder::new()
            .stroke_color(Rgb888::new(80, 80, 80))
            .stroke_width(1)
            .build();

        // ─── 1. 繪製左側的任務內容與 Checkbox ───
        if self.data.todo.is_empty() {
            Text::new("All tasks done!", Point::new(15, 28), style_empty_text).draw(canvas).unwrap();
        } else if let Some(item) = self.data.todo.get(self.current_index) {
            let is_counting_down = self.completed_time.is_some();
            
            // 繪製 Checkbox 圓圈 (圓心 x=20, y=24)
            let circle_center = Point::new(20, 24);
            if is_counting_down {
                let checked_style = PrimitiveStyleBuilder::new()
                    .fill_color(Rgb888::GREEN)
                    .build();
                Circle::with_center(circle_center, 18)
                    .into_styled(checked_style)
                    .draw(canvas)
                    .unwrap();
            } else {
                let unchecked_style = PrimitiveStyleBuilder::new()
                    .stroke_color(Rgb888::WHITE)
                    .stroke_width(2)
                    .build();
                Circle::with_center(circle_center, 18)
                    .into_styled(unchecked_style)
                    .draw(canvas)
                    .unwrap();
            }

            // 繪製任務文字（起點設在 Checkbox 後面的 x=45 像素位置）
            let text_start_x = 45;
            
            // 💡 修正 1：改為 "[ 總數 ] 目前序號. 內容" 的格式
            let display_text = format!("[{}] {}", self.data.todo.len(), item);

            if is_counting_down {
                // 已完成狀態：文字變灰，並畫紅色刪除線
                Text::new(&display_text, Point::new(text_start_x, 30), style_item_completed).draw(canvas).unwrap();
                
                let strike_style = PrimitiveStyleBuilder::new()
                    .stroke_color(Rgb888::RED)
                    .stroke_width(1)
                    .build();
                // FONT_8X13 每個字寬度是 8 像素
                let text_len = display_text.len() as i32 * 8;
                Line::new(Point::new(text_start_x, 24), Point::new(text_start_x + text_len, 24))
                    .into_styled(strike_style)
                    .draw(canvas)
                    .unwrap();
            } else {
                // 正常顯示白色大字
                Text::new(&display_text, Point::new(text_start_x, 30), style_item_text).draw(canvas).unwrap();
            }
        }

        // ─── 2. 繪製右側的按鈕區域（完美置中對齊） ───
        
        // 畫第一條垂直分隔線 (x=480)
        Line::new(Point::new(480, 0), Point::new(480, 47))
            .into_styled(line_style)
            .draw(canvas)
            .unwrap();

        // 💡 修正 3：PREV 置中對齊
        // 按鈕區間為 480 ~ 560，總寬度 80。"< PREV" 共 6 個字，FONT_6X10 總寬 36。
        // 置中起點 = 480 + (80 - 36) / 2 = 502
        Text::new("< PREV", Point::new(502, 28), style_btn).draw(canvas).unwrap();

        // 畫第二條垂直分隔線 (x=560)
        Line::new(Point::new(560, 0), Point::new(560, 47))
            .into_styled(line_style)
            .draw(canvas)
            .unwrap();

        // 💡 修正 3：NEXT 置中對齊
        // 按鈕區間為 560 ~ 640，總寬度 80。"NEXT >" 共 6 個字，FONT_6X10 總寬 36。
        // 置中起點 = 560 + (80 - 36) / 2 = 582
        Text::new("NEXT >", Point::new(582, 28), style_btn).draw(canvas).unwrap();
    }
}

// ─── 🏃 實現 AppMode Trait ───

impl AppMode for TodoListMode {
    fn init(&mut self, canvas: &mut MemoryCanvas, nexus: &ICueNexus) -> Result<(), Box<dyn std::error::Error>> {
        println!("[TodoList] Initialized. Items count: {}", self.data.todo.len());
        self.redraw(canvas);
        
        nexus.show_image(canvas.pixels())?; 
        Ok(())
    }

    fn update(
        &mut self,
        canvas: &mut MemoryCanvas,
        nexus: &ICueNexus,
        got_touch: bool,
        is_pressed: bool,
        touch_x: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut need_refresh = false;

        // 1. 處理完成任務後的 3 秒倒數與自動移到 Done 清單
        if let Some(triggered_at) = self.completed_time {
            if triggered_at.elapsed() >= Duration::from_secs(3) {
                if !self.data.todo.is_empty() && self.current_index < self.data.todo.len() {
                    let done_item = self.data.todo.remove(self.current_index);
                    self.data.done.push(done_item);
                    let _ = self.save_json();
                }

                self.completed_time = None;

                if self.data.todo.is_empty() {
                    self.current_index = 0;
                } else if self.current_index >= self.data.todo.len() {
                    self.current_index = self.data.todo.len() - 1;
                }

                need_refresh = true;
            }
        }

        // 2. 處理觸控點擊事件
        if self.completed_time.is_none() && got_touch {
            if is_pressed && !self.was_pressed_last_frame {
                if self.last_touch_time.elapsed() > Duration::from_millis(300) {
                    self.last_touch_time = Instant::now();
                    
                    match self.detect_touch_area(touch_x) {
                        TouchArea::Prev => {
                            if !self.data.todo.is_empty() {
                                if self.current_index == 0 {
                                    self.current_index = self.data.todo.len() - 1;
                                } else {
                                    self.current_index -= 1;
                                }
                                need_refresh = true;
                            }
                        }
                        TouchArea::Next => {
                            if !self.data.todo.is_empty() {
                                self.current_index = (self.current_index + 1) % self.data.todo.len();
                                need_refresh = true;
                            }
                        }
                        TouchArea::Complete => {
                            if !self.data.todo.is_empty() && self.current_index < self.data.todo.len() {
                                self.completed_time = Some(Instant::now());
                                need_refresh = true;
                            }
                        }
                        TouchArea::None => {}
                    }
                }
            }
        }

        self.was_pressed_last_frame = is_pressed;

        if need_refresh {
            self.redraw(canvas);
            nexus.show_image(canvas.pixels())?;
        }

        Ok(())
    }
}