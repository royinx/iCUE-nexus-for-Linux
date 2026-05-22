// src/app_mode.rs
use crate::MemoryCanvas;
use crate::icue_nexus::ICueNexus;

pub trait AppMode {
    /// 當切換到此模式時進行初始化渲染（例如初次畫出所有按鈕）
    fn init(&mut self, _canvas: &mut MemoryCanvas, _nexus: &ICueNexus) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    /// 核心主迴圈每 10ms 執行一次的狀態更新與觸控監聽
    /// * `canvas`: 記憶體畫布
    /// * `nexus`: 硬體控制實例
    /// * `got_touch`: 該輪迴圈是否有讀到有效觸控報告
    /// * `is_pressed`: 觸控狀態是否為「按壓中」
    /// * `touch_x`: 觸控的 X 座標
    fn update(
        &mut self,
        canvas: &mut MemoryCanvas,
        nexus: &ICueNexus,
        got_touch: bool,
        is_pressed: bool,
        touch_x: u32,
    ) -> Result<(), Box<dyn std::error::Error>>;
}