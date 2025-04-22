use thiserror::Error;

/// Error type for Hokusai engine operations.
#[derive(Debug, Error)]
pub enum Error {
    /// Errors from the wgpu library.
    #[error("GPU error: {0}")]
    Gpu(#[from] wgpu::Error),

    /// Device request errors.
    #[error("Device request error: {0}")]
    DeviceRequest(#[from] wgpu::RequestDeviceError),

    /// State machine errors.
    #[error("State machine error: Invalid transition from {from} with event {event}")]
    InvalidStateTransition {
        from: String,
        event: String,
    },

    /// Resource not found errors.
    #[error("Resource not found: {0}")]
    ResourceNotFound(String),

    /// Initialization errors.
    #[error("Initialization error: {0}")]
    InitializationFailed(String),

    /// Generic errors.
    #[error("Internal error: {0}")]
    Internal(String),
} 