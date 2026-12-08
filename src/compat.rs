use gpui::Pixels;

pub(crate) trait PixelsExt {
    fn as_f32(self) -> f32;
}

impl PixelsExt for Pixels {
    #[inline]
    fn as_f32(self) -> f32 {
        f32::from(self)
    }
}
