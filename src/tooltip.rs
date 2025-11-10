// !
  // let font_data: Vec<u8> = include_bytes!("../assets/font/IdreesInc__Minecraft_Font.ttf").to_vec();
  // let font_ab = FontVec::try_from_vec(font_data).unwrap();
  // text_size(PxScale::from(10.10), &font_ab, "abcdef");
// !

use ab_glyph::{PxScale, FontVec};
use image::{ColorType, DynamicImage, GenericImage, ImageBuffer, RgbaImage};
use imageproc::drawing::text_size;

use crate::utils::NineSlicedImage;

pub struct TooltipText<'a> {
  pub text: Vec<String>,
  pub padding_x: u32,
  pub padding_y: u32,
  pub width: u32,
  pub height: u32,
  pub font: &'a FontVec,
  pub font_scale: PxScale,
}

impl<'a> TooltipText<'a> {
  pub fn new(text: &'a str, wrap_width: u32, padding: (u32, u32), font: &'a FontVec, font_scale: PxScale) -> Self {
    let (text, width, height) = Self::wrap_text(&text, wrap_width, &font, font_scale);
    let (padding_x, padding_y) = padding;
    Self {
      text,
      padding_x,
      padding_y,
      width: width + (padding.0 * 2),
      height: height + (padding.1 * 2),
      font, font_scale
    }
  }

  fn wrap_text(text: &'a str, wrap_width: u32, font: &'a FontVec, font_scale: PxScale) -> (Vec<String>, u32, u32) {
    let mut final_text: Vec<String> = vec![];
    let words: Vec<&str> = text.split_whitespace().collect();

    let mut line = String::with_capacity(wrap_width as usize);
    let (mut w, mut h) = (0u32, font_scale.round().y as u32);
    for (i, word) in words.iter().enumerate() {
      let cur_line = format!("{}{} ", line, word);
      let width = text_size(font_scale, &font, &cur_line).0;

      if width > wrap_width && i > 0 {
        final_text.push(std::mem::take(&mut line)); //? moving string out
        line = format!("{} ", word);
        h += font_scale.round().y as u32;
      } else {
        line = cur_line;
        w = w.max(width);
      }
    }
    final_text.push(line);
    (final_text, w, h as u32)
  }
}

pub struct Tooltip<'a> {
  pub background: &'a NineSlicedImage<'a>,
  pub frame: &'a NineSlicedImage<'a>,
  pub text: &'a TooltipText<'a>,
  pub width: u32,
  pub height: u32,
  tooltip_image: DynamicImage
}

impl<'a> Tooltip<'a> {
  pub fn new(background: &'a NineSlicedImage<'a>, frame: &'a NineSlicedImage<'a>, text: &'a TooltipText) -> Self {
    // let (width, height) = Tooltip::calculate_dimensions(&text, &font, PxScale::from(1.0) );
    let (width, height) = (text.width + (2 * text.padding_x), text.height + (2 * text.padding_y));
    let tooltip_image = DynamicImage::new(width, height, ColorType::Rgba8);
    Self {background, frame, text, width, height, tooltip_image}
  }

  fn draw_background(&mut self) -> RgbaImage {
    let (w, h) = (400, 200);
    let mut canvas: RgbaImage = ImageBuffer::new(w, h);
    image::imageops::overlay(&mut canvas, &self.background.to_dynamic_image(w, h), 0, 0);
    image::imageops::overlay(&mut canvas, &self.frame.to_dynamic_image(w, h), 0, 0);
    canvas
  }
  pub fn get_tooltip_image(&mut self) -> DynamicImage {
    self.tooltip_image = self.draw_background().into();
    self.tooltip_image.clone()
  }
}