// src/icue_nexus.rs
use hidapi::{HidApi, HidDevice};
use std::error::Error;

pub struct ICueNexus {
    device: HidDevice,
}

impl ICueNexus {
    pub const SCREEN_WIDTH: u32 = 640;
    pub const SCREEN_HEIGHT: u32 = 48;
    pub const IMAGE_SIZE: usize = (Self::SCREEN_WIDTH * Self::SCREEN_HEIGHT * 4) as usize;

    const VENDOR_ID: u16 = 0x1b1c;
    const PRODUCT_ID: u16 = 0x1b8e;

    pub fn new() -> Result<Self, Box<dyn Error>> {
        let api = HidApi::new()?;
        let device = api.open(Self::VENDOR_ID, Self::PRODUCT_ID)?;
        Ok(ICueNexus { device })
    }

    pub fn get_device(&self) -> &HidDevice {
        &self.device
    }

    pub fn set_brightness(&self, mut brightness: u8) -> Result<(), Box<dyn Error>> {
        if brightness > 100 { brightness = 100; }
        self.device.send_feature_report(&[3, 1, brightness])?;
        Ok(())
    }

    pub fn blank_screen(&self) -> Result<(), Box<dyn Error>> {
        self.device.send_feature_report(&[3, 4])?;
        Ok(())
    }

    pub fn show_image(&self, image: &[u8]) -> Result<(), Box<dyn Error>> {
        let mut buffer = [0u8; 1024];
        let max_payload = buffer.len() - 8;
        let mut image_offset = 0;
        let mut remaining = Self::IMAGE_SIZE;
        let mut block_number: u16 = 0;

        while remaining > 0 {
            let is_last = remaining <= max_payload;
            let payload_len = if is_last { remaining } else { max_payload };

            buffer[0] = 0x02;
            buffer[1] = 0x05;
            buffer[2] = 0x40;
            buffer[3] = if is_last { 1 } else { 0 };
            buffer[4..6].copy_from_slice(&block_number.to_le_bytes());
            buffer[6..8].copy_from_slice(&(payload_len as u16).to_le_bytes());

            let src_end = image_offset + payload_len;
            buffer[8..8 + payload_len].copy_from_slice(&image[image_offset..src_end]);

            self.device.write(&buffer)?;

            block_number += 1;
            image_offset += payload_len;
            remaining -= payload_len;
        }
        Ok(())
    }
}