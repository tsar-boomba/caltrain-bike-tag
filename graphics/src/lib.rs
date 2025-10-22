#![no_std]

use core::fmt::Debug;

use common::Station;
use embedded_graphics::{
    mono_font::{
        MonoTextStyleBuilder,
        ascii::FONT_10X20,
    },
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};

pub fn draw_station_name<D: DrawTargetExt<Color = BinaryColor>>(target: &mut D, station: Station)
where
    D::Error: Debug,
{
    let name_text_style = MonoTextStyleBuilder::new()
        .font(&FONT_10X20)
        .text_color(BinaryColor::Off)
        .build();

    let name = Text::with_baseline(
        station.as_ref(),
        Point::zero(),
        name_text_style,
        Baseline::Top,
    );

    name.draw(target).unwrap();
}
