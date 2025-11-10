use std::fmt::Debug;

// ! Imports
use image::{ColorType, DynamicImage, GenericImage, GenericImageView, ImageReader, RgbaImage};
use image::imageops::FilterType;
use imageproc::image::SubImage;

// ! Structs and impl
pub struct NineSlicedImage<'a> {
  pub border: (u32, u32, u32, u32),
  pub slices: [SubImage<&'a RgbaImage>; 9]
}

impl<'a> std::ops::Index<usize> for NineSlicedImage<'a> {
  type Output = SubImage<&'a RgbaImage>;
  fn index(&self, index: usize) -> &Self::Output {
      &self.slices[index]
  }
}

impl<'a> NineSlicedImage<'a> {
  pub fn new(border: (u32, u32, u32, u32), image: &'a RgbaImage) -> Self {
    let (width, height) = image.dimensions();
    let (left, right, top, bottom) = border;

    let slices: [SubImage<&'a RgbaImage>; 9] = [
      // (x, y, dx, dy)
      image.view( 0, 0, left, top ),                                        // 1 (top-left corner)
      image.view( left, 0, width - left - right, top ),                     // 2 (top edge)
      image.view( width - right, 0, right, top ),                           // 3 (top-right corner)
      image.view( 0, top, left, height - top - bottom ),                    // 4 (left edge)
      image.view( left, top, width - left - right, height - top - bottom ), // 5 (center)
      image.view( width - right, top, right, height - top - bottom ),       // 6 (right edge)
      image.view( 0, height - bottom, left, bottom ),                       // 7 (bottom-left corner)
      image.view( left, height - bottom, width - left - right, bottom ),    // 8 (bottom edge)
      image.view( width - right, height - bottom, right, bottom )           // 9 (bottom-right corner)
    ];

    Self { border, slices }
  }

  pub fn get_slice_n(&self, n: usize) -> Option<&SubImage<&'a RgbaImage>> {
    // ideally should use image[n] if image: NineSlicedImage and 0 <= n <= 8
    self.slices.get(n) // may panic so returning Option<&SubImage<&'a RgbaImage>> instead of &SubImage<&'a RgbaImage>
  }
  pub fn get_edges(&self) -> [&SubImage<&'a RgbaImage>; 4] {
    [
      &self.slices[1], // top
      &self.slices[3], // left
      &self.slices[5], // right
      &self.slices[7] // bottom
    ]
  }
  pub fn get_corners(&self) -> [&SubImage<&'a RgbaImage>; 4] {
    [
      &self.slices[0], // top left
      &self.slices[2], // top right
      &self.slices[6], // bottom left
      &self.slices[8] // bottom right
    ]
  }
  pub fn get_center(&self) -> &SubImage<&'a RgbaImage> {
    &self.slices[4]
  }

  pub fn to_dynamic_image(&self, width: u32, height: u32) -> DynamicImage {
    let mut canvas = DynamicImage::new_rgba8(width, height);

    let corners = self.get_corners();
    let edges = self.get_edges();
    let center = self.get_center();

    canvas.copy_from(&corners[0].to_image(), 0, 0).expect("Failed to copy corner 0 to image");
    canvas.copy_from(&corners[1].to_image(), width - corners[1].width(), 0).expect("Failed to copy corner 1 to image");
    canvas.copy_from(&corners[2].to_image(), 0, height - corners[2].height()).expect("Failed to copy corner 2 to image");
    canvas.copy_from(&corners[3].to_image(), width - corners[3].width(), height - corners[3].height()).expect("Failed to copy corner 3 to image");

    let (
      edge_0,
      edge_1,
      edge_2,
      edge_3
    ) = (
      image::imageops::resize(
        &edges[0].to_image(),
        width - (corners[0].width() + corners[1].width()),
        edges[0].height(),
        FilterType::Nearest
      ),
      image::imageops::resize(
        &edges[1].to_image(),
        edges[1].width(),
        height - (corners[0].height() + corners[2].height()),
        FilterType::Nearest
      ),
      image::imageops::resize(
        &edges[2].to_image(),
        edges[2].width(),
        height - (corners[1].height() + corners[3].height()),
        FilterType::Nearest
      ),
      image::imageops::resize(
        &edges[3].to_image(),
        width - (corners[2].width() + corners[3].width()),
        edges[3].height(),
        FilterType::Nearest
      )
    );

    canvas.copy_from(&edge_0, corners[0].width(), 0).expect("Failed to copy edge 0 to image");
    canvas.copy_from(&edge_1, 0, corners[0].height()).expect("Failed to copy edge 1 to image");
    canvas.copy_from(&edge_2, width - corners[1].width(), corners[1].height()).expect("Failed to copy edge 2 to image");
    canvas.copy_from(&edge_3, corners[0].width(), height - corners[3].height()).expect("Failed to copy edge 3 to image");

    let center = image::imageops::resize(&center.to_image(), width - (corners[0].width() + corners[1].width()), height - (corners[0].height() + corners[2].height()), FilterType::Nearest);

    canvas.copy_from(&center, corners[0].width(), corners[0].height()).expect("Failed to copy center to image");

    canvas
  }
}

impl<'a> Debug for NineSlicedImage<'a> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let corners_dim: Vec<(u32, u32)> = self.get_corners()
    .iter()
    .map(|c| (c.width(), c.height()))
    .collect();

    let edges_dim: Vec<(u32, u32)> = self.get_edges()
    .iter()
    .map(|c| (c.width(), c.height()))
    .collect();

    let center_dim = (self.get_center().width(), self.get_center().height());

    let slices_repr = (
      ("corners", corners_dim),
      ("edges", edges_dim),
      ("center", center_dim),
    );

    f.debug_struct("NineSlicedImage")
      .field("border", &self.border)
      .field("slices", &slices_repr)
      .finish()
  }
}


// ! Functions
pub fn load_image(image_path: &str) -> DynamicImage {
  ImageReader::open(&image_path)
  .expect(&format!("Failed to read image at {}", &image_path))
  .decode()
  .expect(&format!("Failed to decode image at {}", &image_path))
}