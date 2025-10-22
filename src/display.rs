use common::Station;
use embassy_rp::{
    Peri, gpio::{self, Input, Output}, spi::{self, ClkPin, MisoPin, MosiPin, Spi}
};
use uc8151::Uc8151;

pub fn create<'d, T: spi::Instance>(
    spi_peri: Peri<'d, T>,
    clk: Peri<'d, impl ClkPin<T> + 'd>,
    mosi: Peri<'d, impl MosiPin<T> + 'd>,
    miso: Peri<'d, impl MisoPin<T> + 'd>,
	cs: Peri<'d, impl gpio::Pin>,
	dc: Peri<'d, impl gpio::Pin>,
	busy: Peri<'d, impl gpio::Pin>,
	reset: Peri<'d, impl gpio::Pin>,
) {
    let mut spi = Spi::new_blocking(
        spi_peri,
        clk,
        mosi,
        miso,
        Default::default(),
    );
    spi.set_frequency(1_000_000);

    let cs = Output::new(cs, embassy_rp::gpio::Level::High);
    let dc = Output::new(dc, embassy_rp::gpio::Level::High);
    let busy = Input::new(busy, embassy_rp::gpio::Pull::Up);
    let reset = Output::new(reset, embassy_rp::gpio::Level::High);
	
    let mut display = Uc8151::new(spi, cs, dc, busy, reset);
	display.reset(&mut embassy_time::Delay);
    if let Err(err) = display.setup(&mut embassy_time::Delay, uc8151::LUT::Internal) {
        log::error!("error setup display: {err:?}");
        return;
    };

	// graphics::fill_screen(&mut display);
	graphics::draw_station_name(&mut display, Station::SanMateo);
    if let Err(err) = display.update() {
        log::error!("error updating display: {err:?}");
        return;
    };
}
