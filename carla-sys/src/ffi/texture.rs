//! `carla_rust::rpc::FfiTextureColor` / `FfiTextureFloatColor` (rpc/texture.hpp),
//! CARLA 0.10.0 and later. Before that both are empty stub types with no methods.

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiTextureColor = crate::ffi::types::FfiTextureColor;
        type FfiTextureFloatColor = crate::ffi::types::FfiTextureFloatColor;

        #[cfg(carla_version_0100_plus)]
        #[Self = "FfiTextureColor"]
        #[cxx_name = "make_unique"]
        fn new(width: u32, height: u32) -> UniquePtr<FfiTextureColor>;
        #[cfg(carla_version_0100_plus)]
        fn GetWidth(self: &FfiTextureColor) -> u32;
        #[cfg(carla_version_0100_plus)]
        fn GetHeight(self: &FfiTextureColor) -> u32;
        #[cfg(carla_version_0100_plus)]
        fn SetPixel(self: Pin<&mut FfiTextureColor>, x: u32, y: u32, r: u8, g: u8, b: u8, a: u8);
        #[cfg(carla_version_0100_plus)]
        fn GetPixelR(self: &FfiTextureColor, x: u32, y: u32) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelG(self: &FfiTextureColor, x: u32, y: u32) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelB(self: &FfiTextureColor, x: u32, y: u32) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelA(self: &FfiTextureColor, x: u32, y: u32) -> u8;

        #[cfg(carla_version_0100_plus)]
        #[Self = "FfiTextureFloatColor"]
        #[cxx_name = "make_unique"]
        fn new(width: u32, height: u32) -> UniquePtr<FfiTextureFloatColor>;
        #[cfg(carla_version_0100_plus)]
        fn GetWidth(self: &FfiTextureFloatColor) -> u32;
        #[cfg(carla_version_0100_plus)]
        fn GetHeight(self: &FfiTextureFloatColor) -> u32;
        #[cfg(carla_version_0100_plus)]
        fn SetPixel(
            self: Pin<&mut FfiTextureFloatColor>,
            x: u32,
            y: u32,
            r: f32,
            g: f32,
            b: f32,
            a: f32,
        );
        #[cfg(carla_version_0100_plus)]
        fn GetPixelR(self: &FfiTextureFloatColor, x: u32, y: u32) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelG(self: &FfiTextureFloatColor, x: u32, y: u32) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelB(self: &FfiTextureFloatColor, x: u32, y: u32) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn GetPixelA(self: &FfiTextureFloatColor, x: u32, y: u32) -> f32;
    }
}
