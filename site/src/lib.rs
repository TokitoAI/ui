//! The TokitoUI website, built with TokitoUI.
//!
//! One copy of the words, in [`content`], feeds two renderings: the egui app that runs in the
//! browser, and the HTML, Markdown and structured data that crawlers and screen readers read.
pub mod app;
pub mod catalog;
pub mod config;
pub mod content;
pub mod demos;
pub mod host;
pub mod layout;
pub mod sections;
pub mod widgets;

#[cfg(not(target_arch = "wasm32"))]
pub mod render;

#[cfg(target_arch = "wasm32")]
mod web;
