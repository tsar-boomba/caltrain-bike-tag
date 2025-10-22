use std::time::Duration;

use common::Station;
use embedded_graphics::{pixelcolor::BinaryColor, prelude::*};
use embedded_graphics_simulator::{
    BinaryColorTheme, OutputSettingsBuilder, SimulatorDisplay, Window,
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut display: SimulatorDisplay<BinaryColor> =
        SimulatorDisplay::new(Size::new(common::DISPLAY_WIDTH, common::DISPLAY_HEIGHT));

    let output_settings = OutputSettingsBuilder::new()
        .theme(BinaryColorTheme::Default)
        .max_fps(60)
        .build();

    let mut window = Window::new("Bike Tag Sim", &output_settings);
    window.update(&display);

    graphics::draw_station_name(&mut display, Station::SF22ndStreet);
    window.update(&display);

    loop {
        for event in window.events() {
            match event {
                embedded_graphics_simulator::SimulatorEvent::Quit => std::process::exit(0),
                _ => {}
            }
        }

        std::thread::sleep(Duration::from_millis(100));
    }
}
