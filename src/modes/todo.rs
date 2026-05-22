// src/modes/todo.rs
use crate::app_mode::AppMode;
use crate::MemoryCanvas;
use crate::icue_nexus::ICueNexus;

pub struct TodoListMode;

impl TodoListMode {
    pub fn new() -> Self {
        Self
    }
}

impl AppMode for TodoListMode {
    fn update(
        &mut self, 
        _canvas: &mut MemoryCanvas, 
        _nexus: &ICueNexus, 
        _got_touch: bool, 
        _is_pressed: bool, 
        _touch_x: u32
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Soon to be implemented...
        Ok(())
    }
}