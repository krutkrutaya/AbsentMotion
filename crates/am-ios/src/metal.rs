//! Metal backend configuration and error types for `am-ios`.

/// Rendering backend selected by the iOS host shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum IosBackend {
    #[default]
    Metal = 0,
    Software = 1,
}

impl IosBackend {
    /// Convert a C integer selector into an [`IosBackend`].
    pub fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Metal),
            1 => Some(Self::Software),
            _ => None,
        }
    }

    /// Lowercase backend identifier used in status JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Software => "software",
        }
    }

    /// Whether this backend prefers GPU rendering.
    pub fn uses_gpu(self) -> bool {
        matches!(self, Self::Metal)
    }
}

/// Pixel format used for `CAMetalLayer` drawables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MetalPixelFormat {
    #[default]
    Bgra8Unorm,
    Bgra8UnormSrgb,
    Rgba16Float,
}

/// Configuration describing the iOS Metal render target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetalConfig {
    pub backend: IosBackend,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
    pub pixel_format: MetalPixelFormat,
    pub sample_count: u32,
}

impl Default for MetalConfig {
    fn default() -> Self {
        Self {
            backend: IosBackend::Metal,
            width: 1170,
            height: 2532,
            scale_factor: 3.0,
            pixel_format: MetalPixelFormat::Bgra8Unorm,
            sample_count: 1,
        }
    }
}

impl MetalConfig {
    /// Effective drawable width in physical pixels (minimum 1).
    pub fn clamped_width(&self) -> u32 {
        self.width.max(1)
    }

    /// Effective drawable height in physical pixels (minimum 1).
    pub fn clamped_height(&self) -> u32 {
        self.height.max(1)
    }

    /// Validate that drawable dimensions and scale factor are usable.
    pub fn validate(&self) -> Result<(), IosError> {
        if self.width == 0 || self.height == 0 {
            return Err(IosError::InvalidDimensions {
                width: self.width,
                height: self.height,
            });
        }
        if !self.scale_factor.is_finite() || self.scale_factor <= 0.0 {
            return Err(IosError::InvalidScale(self.scale_factor));
        }
        Ok(())
    }
}

/// Errors returned by the iOS engine bridge.
#[derive(Debug, Clone, PartialEq)]
pub enum IosError {
    InvalidHandle(u64),
    InvalidBackend(i32),
    InvalidDimensions { width: u32, height: u32 },
    InvalidScale(f32),
    NullPointer,
    InvalidUtf8,
    SceneParse(String),
    NoSceneLoaded,
    Render(String),
    Export(String),
    UnsupportedFormat(String),
}

impl std::fmt::Display for IosError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHandle(h) => write!(f, "invalid iOS engine handle: {h}"),
            Self::InvalidBackend(b) => write!(f, "invalid iOS backend: {b}"),
            Self::InvalidDimensions { width, height } => {
                write!(f, "invalid dimensions: {width}x{height}")
            }
            Self::InvalidScale(s) => write!(f, "invalid scale factor: {s}"),
            Self::NullPointer => write!(f, "null pointer argument"),
            Self::InvalidUtf8 => write!(f, "invalid UTF-8 string"),
            Self::SceneParse(msg) => write!(f, "scene parse failed: {msg}"),
            Self::NoSceneLoaded => write!(f, "no scene loaded"),
            Self::Render(msg) => write!(f, "render failed: {msg}"),
            Self::Export(msg) => write!(f, "export failed: {msg}"),
            Self::UnsupportedFormat(fmt) => write!(f, "unsupported export format: {fmt}"),
        }
    }
}

impl std::error::Error for IosError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_and_config_validation() {
        assert_eq!(IosBackend::from_raw(0), Some(IosBackend::Metal));
        assert_eq!(IosBackend::from_raw(1), Some(IosBackend::Software));
        assert_eq!(IosBackend::from_raw(7), None);
        assert!(MetalConfig::default().validate().is_ok());

        let bad_dims = MetalConfig {
            width: 0,
            ..MetalConfig::default()
        };
        assert_eq!(
            bad_dims.validate(),
            Err(IosError::InvalidDimensions {
                width: 0,
                height: 2532
            })
        );

        let bad_scale = MetalConfig {
            scale_factor: f32::NAN,
            ..MetalConfig::default()
        };
        assert!(matches!(
            bad_scale.validate(),
            Err(IosError::InvalidScale(_))
        ));
    }
}
