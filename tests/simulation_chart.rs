//! Exercise the chart without App, menu, browser or hardware integration.
#![allow(dead_code)]
pub use stardust_blackjack::{canvas, render, text};
#[path = "../src/simulation_chart.rs"]
mod chart;

#[test]
fn chart_view_state_is_small_and_separate_from_run_configuration() {
    assert!(core::mem::size_of::<chart::Viewport>() <= 112);
}
