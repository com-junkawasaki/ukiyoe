use log::info;
use sycamore::prelude::*;
use wasm_bindgen::prelude::*;

mod components;

#[wasm_bindgen(start)]
pub fn start() {
    wasm_logger::init(wasm_logger::Config::default());
    info!("GFTD Web Frontend initialized with Sycamore 0.8");
}

#[wasm_bindgen]
pub fn render() {
    sycamore::render(|| {
        template! {
            div(class="gftd-app") {
                components::navbar::Navbar()
                div(class="gftd-content") {
                    components::demos::DemoSelector()
                }
            }
        }
    });
}
