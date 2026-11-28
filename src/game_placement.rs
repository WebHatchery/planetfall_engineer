//! Player-facing placement preview derived from authoritative footprint rules.

use crate::devices::DeviceError;
use crate::game::Game;
use macroquad::prelude::*;

impl Game {
    pub(crate) fn placement_preview(&self) -> (bool, &'static str) {
        let world = &self.session.simulation;
        match world.devices.validate_queue(
            world,
            self.placement_device,
            self.session.selected,
            self.placement_rotation,
            &world.fabrication,
        ) {
            Ok(()) => (true, "ready"),
            Err(error) => (
                false,
                match error {
                    DeviceError::OutOfBounds => "out of bounds",
                    DeviceError::Occupied => "occupied or queued",
                    DeviceError::InsufficientFabrication => "fabrication exhausted",
                    DeviceError::Protected => "protected cell",
                    DeviceError::InvalidRotation => "invalid rotation",
                },
            ),
        }
    }

    pub(crate) fn draw_placement_ghost(&self) {
        let anchor = self.session.selected;
        let (width, height) = self.placement_device.footprint();
        let (valid, _) = self.placement_preview();
        if anchor.x + width > self.session.simulation.width
            || anchor.y + height > self.session.simulation.height
        {
            return;
        }
        let Some(index) = self.session.simulation.index(anchor) else {
            return;
        };
        let cell = &self.session.simulation.cells[index];
        let base = cell.height_hu as f32 * 0.0005;
        let center = vec3(
            anchor.x as f32 + width as f32 * 0.5,
            base + 0.38,
            anchor.y as f32 + height as f32 * 0.5,
        );
        draw_cube(
            center,
            vec3(width as f32 * 0.68, 0.18, height as f32 * 0.68),
            None,
            if valid {
                Color::new(0.35, 0.82, 0.96, 0.38)
            } else {
                Color::new(0.95, 0.3, 0.25, 0.38)
            },
        );
        draw_cube_wires(
            center,
            vec3(width as f32 * 0.76, 0.22, height as f32 * 0.76),
            if valid {
                Color::new(0.55, 0.92, 1.0, 0.95)
            } else {
                Color::new(1.0, 0.45, 0.35, 0.95)
            },
        );
    }
}
