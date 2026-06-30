use dioxus::prelude::*;

fn main() {
    launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        div {
            h1 { "Rusty Crossword" }
            p { "Welcome to the crossword app!" }
        }
    }
}
