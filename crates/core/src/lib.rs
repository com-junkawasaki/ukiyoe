//! Rendering Core for GFTD Render Engine
//!
//! This module implements the core of the rendering engine, including the ELM architecture
//! (Model-View-Update) and the scene graph management.

mod app;
mod model;
mod message;
mod scene;
mod renderer;
mod elm;

pub use app::{App, AppBuilder};
pub use model::Model;
pub use message::Message;
pub use scene::{Scene, Node, NodeId};
pub use renderer::{Renderer, RenderContext};
pub use elm::{ElmApp, Update, View};