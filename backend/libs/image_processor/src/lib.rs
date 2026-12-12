use std::io::Cursor;

use bytes::Bytes;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};

pub const AVATAR_MAX_DIMENSION: u32 = 512;
pub const MAX_DECODE_DIMENSION: u32 = 16_384;
pub const MAX_DECODE_ALLOC: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebpOptions {
    pub max_width: u32,
    pub max_height: u32,
}

impl WebpOptions {
    pub const fn new(max_width: u32, max_height: u32) -> Self {
        Self {
            max_width,
            max_height,
        }
    }

    pub const fn square(max_dimension: u32) -> Self {
        Self::new(max_dimension, max_dimension)
    }
}

#[derive(Debug, Clone)]
pub struct WebpImage {
    pub bytes: Bytes,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum ImageProcessError {
    #[error("图片数据为空")]
    Empty,

    #[error("不支持的图片格式")]
    UnsupportedFormat,

    #[error("图片尺寸限制必须大于 0")]
    InvalidOptions,

    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("图片解码失败: {0}")]
    Decode(#[from] ImageError),

    #[error("图片编码失败: {0}")]
    Encode(ImageError),
}

pub fn to_webp(bytes: &[u8], options: WebpOptions) -> Result<WebpImage, ImageProcessError> {
    if bytes.is_empty() {
        return Err(ImageProcessError::Empty);
    }
    if options.max_width == 0 || options.max_height == 0 {
        return Err(ImageProcessError::InvalidOptions);
    }

    let mut decoder = decode(bytes)?;
    let orientation = decoder.orientation().map_err(ImageProcessError::Decode)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(ImageProcessError::Decode)?;
    image.apply_orientation(orientation);

    let image = resize_to_fit(image, options);
    let (width, height) = (image.width(), image.height());

    let mut output = Cursor::new(Vec::new());
    image
        .write_to(&mut output, ImageFormat::WebP)
        .map_err(ImageProcessError::Encode)?;

    Ok(WebpImage {
        bytes: Bytes::from(output.into_inner()),
        width,
        height,
    })
}

fn decode(bytes: &[u8]) -> Result<impl ImageDecoder + '_, ImageProcessError> {
    let mut reader = ImageReader::new(Cursor::new(bytes));

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DECODE_DIMENSION);
    limits.max_image_height = Some(MAX_DECODE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    reader.limits(limits);

    let reader = reader
        .with_guessed_format()
        .map_err(ImageProcessError::from)?;

    let format = reader
        .format()
        .ok_or(ImageProcessError::UnsupportedFormat)?;
    if !matches!(
        format,
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP
    ) {
        return Err(ImageProcessError::UnsupportedFormat);
    }

    reader.into_decoder().map_err(ImageProcessError::Decode)
}

fn resize_to_fit(image: DynamicImage, options: WebpOptions) -> DynamicImage {
    if image.width() <= options.max_width && image.height() <= options.max_height {
        return image;
    }

    image.resize(
        options.max_width,
        options.max_height,
        image::imageops::FilterType::Lanczos3,
    )
}
