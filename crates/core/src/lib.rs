pub mod error;
pub mod state;
pub mod types;

pub use error::Error;
pub use state::{EngineSM, EngineEvent, FrameData, SurfaceTextureWrapper};
pub use state::{BufferSM, BufferUsage, MapMode};
pub use state::{TextureSM, TextureFormat, TextureUsage};

/// Result type used throughout the Hokusai engine.
pub type Result<T> = std::result::Result<T, Error>; 