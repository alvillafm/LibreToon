//! Shared release identity for the application and native executable metadata.
pub(crate) const EDITION: &str = "UI & Workflow Edition";

pub(crate) fn application_title() -> String {
    format!("LibreToon {} — {}", env!("CARGO_PKG_VERSION"), EDITION)
}
