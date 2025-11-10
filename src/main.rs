use ab_glyph::{FontVec, PxScale};
use show_image::{WindowOptions, create_window};

use crate::{tooltip::{Tooltip, TooltipText}, utils::{NineSlicedImage, load_image}};

mod tooltip;
mod utils;

#[show_image::main]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  unsafe {std::env::set_var("RUST_BACKTRACE", "1"); };

  let bg_image = load_image("./assets/item/tooltip/background.png").into();
  let frame_image = load_image("./assets/item/tooltip/frame.png").into();
  let font = FontVec::try_from_vec(include_bytes!("../assets/font/IdreesInc__Minecraft_Font.ttf").to_vec()).unwrap();

	let background = NineSlicedImage::new((9, 9, 9, 9), &bg_image);
	let frame = NineSlicedImage::new((10, 10, 10, 10), &frame_image);
  let text = TooltipText::new("Hello world", 400, (5, 5), &font, PxScale::from(10.0));
	let mut tooltip = Tooltip::new(&background, &frame, &text);

  let image = tooltip.get_tooltip_image();

  let window = create_window("Image Preview", WindowOptions::new().set_background_color(show_image::Color { red: 0.164, green: 0.164, blue: 0.164, alpha: 1_f64 }))?;
  window.set_image("image-002", image)?;
	window.wait_until_destroyed()?;

  Ok(())
}