// src/modes/shortcut.rs
use crate::app_mode::AppMode;
use crate::MemoryCanvas;
use crate::icue_nexus::ICueNexus;
use crate::{calculate_text_width, get_timestamp, parse_csv_line};
use embedded_graphics::{
    pixelcolor::Rgb888,
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::Command;

struct NexusButton {
    id: usize,
    name: String,
    command: String,
    x_start: u32,
    x_end: u32,
}

pub struct ShortcutMode {
    buttons: Vec<NexusButton>,
    btn_width: u32,
    current_pressed_btn: Option<usize>,
    release_counter: u32,
}

impl ShortcutMode {
    pub fn new() -> Self {
        let mut valid_buttons = Self::load_buttons();
        let button_count = valid_buttons.len();
        let btn_width = if button_count > 0 { ICueNexus::SCREEN_WIDTH / button_count as u32 } else { 0 };

        for (i, btn) in valid_buttons.iter_mut().enumerate() {
            btn.x_start = i as u32 * btn_width;
            btn.x_end = if i == button_count - 1 { ICueNexus::SCREEN_WIDTH } else { btn.x_start + btn_width };
        }

        Self {
            buttons: valid_buttons,
            btn_width,
            current_pressed_btn: None,
            release_counter: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.buttons.is_empty()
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

        if lines.next().is_some() {
            let mut count = 0;
            for line_result in lines {
                if let Ok(line) = line_result {
                    let trimmed = line.trim();
                    if trimmed.is_empty() { continue; }
                    let fields = parse_csv_line(trimmed);
                    
                    if fields.len() >= 2 {
                        let name = fields[0].trim().to_string();
                        let cmd = fields[1].trim().to_string();
                        if !name.is_empty() && !cmd.is_empty() {
                            count += 1;
                            buttons.push(NexusButton {
                                id: count,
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

    fn render_all_buttons(&self, canvas: &mut MemoryCanvas, pressed_idx: Option<usize>) {
        canvas.clear();
        let border_color = Rgb888::new(85, 85, 85);
        let normal_bg = Rgb888::new(0, 0, 0);
        let normal_text = Rgb888::new(204, 204, 204);
        let invert_bg = Rgb888::new(220, 220, 220);
        let invert_text = Rgb888::new(0, 0, 0);

        for (i, btn) in self.buttons.iter().enumerate() {
            let is_this_pressed = pressed_idx == Some(i);
            let bg_color = if is_this_pressed { invert_bg } else { normal_bg };
            let current_text_color = if is_this_pressed { invert_text } else { normal_text };

            let gap_style = PrimitiveStyleBuilder::new().fill_color(border_color).build();
            let bg_style = PrimitiveStyleBuilder::new().fill_color(bg_color).build();

            Rectangle::new(Point::new(btn.x_start as i32 + 1, 1), Size::new(btn.x_end - btn.x_start - 2, 46))
                .into_styled(gap_style)
                .draw(canvas)
                .unwrap();

            Rectangle::new(Point::new(btn.x_start as i32 + 2, 2), Size::new(btn.x_end - btn.x_start - 4, 44))
                .into_styled(bg_style)
                .draw(canvas)
                .unwrap();

            let font_size = 14.0;
            let text_w = calculate_text_width(&btn.name, font_size);
            let btn_w = (btn.x_end - btn.x_start) as i32;
            
            let text_x = btn.x_start as i32 + (btn_w - text_w) / 2;
            let text_y = (ICueNexus::SCREEN_HEIGHT as i32 - font_size as i32) / 2 - 1; 

            canvas.draw_text_rusttype(&btn.name, text_x, text_y, font_size, current_text_color);
        }
    }
}

impl AppMode for ShortcutMode {
    fn init(&mut self, canvas: &mut MemoryCanvas, nexus: &ICueNexus) -> Result<(), Box<dyn std::error::Error>> {
        self.render_all_buttons(canvas, None);
        nexus.show_image(&canvas.pixels)?;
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
        if self.buttons.is_empty() { return Ok(()); }

        if got_touch && is_pressed {
            self.release_counter = 0;
            let mut btn_idx = (touch_x / self.btn_width) as usize;
            if btn_idx >= self.buttons.len() { btn_idx = self.buttons.len() - 1; }

            if self.current_pressed_btn != Some(btn_idx) {
                self.current_pressed_btn = Some(btn_idx);
                self.render_all_buttons(canvas, self.current_pressed_btn);
                nexus.show_image(&canvas.pixels)?;

                let target_btn = &self.buttons[btn_idx];
                println!("[TRIGGER] Clicked Key #{}. Executing...", target_btn.id);
                let _ = Command::new("sh").arg("-c").arg(&target_btn.command).spawn();
            }
        }

        if self.current_pressed_btn.is_some() && !(got_touch && is_pressed) {
            self.release_counter += 1;
            if self.release_counter >= 10 {
                self.current_pressed_btn = None;
                self.release_counter = 0;
                
                self.render_all_buttons(canvas, None);
                nexus.show_image(&canvas.pixels)?;
                println!("[RELEASE] Button released successfully.");
            }
        }

        Ok(())
    }
}