pub mod error;
pub mod state;
pub mod types;

pub use error::Error;
pub use state::{BufferSM, BufferUsage, MapMode};
pub use state::{EngineEvent, EngineSM, FrameData, SurfaceTextureWrapper};
pub use state::{TextureFormat, TextureSM, TextureUsage};

/// Result type used throughout the Hokusai engine.
pub type Result<T> = std::result::Result<T, Error>;
