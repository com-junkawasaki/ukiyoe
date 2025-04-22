use sycamore::prelude::*;

#[component]
pub fn Navbar<G: GenericNode>() -> Template<G> {
    template! {
        nav(class="hokusai-navbar") {
            div(class="navbar-brand") {
                h1 { "GFTD UI Framework" }
            }
            div(class="navbar-links") {
                a(href="#", class="navbar-link") { "Home" }
                a(href="#", class="navbar-link") { "Documentation" }
                a(href="#", class="navbar-link") { "GitHub" }
            }
        }
    }
}
