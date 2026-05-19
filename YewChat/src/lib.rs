#![recursion_limit = "512"]

use wasm_bindgen::prelude::*;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

pub mod components;
use components::chat::Chat;
use components::login::Login;

#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/chat")]
    Chat,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: &Route) -> Html {
    match routes {
        Route::Login => html! { <Login /> },
        Route::Chat => html! { <Chat /> },
        Route::NotFound => html! { <h1>{ "404 - Page Not Found" }</h1> },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct User {
    pub username: String,
}

#[function_component(Main)]
fn app() -> Html {
    let ctx = use_state(|| User {
        username: "".into(),
    });

    html! {
        <ContextProvider<UseStateHandle<User>> context={ctx}>
            <BrowserRouter>
                <Switch<Route> render={Switch::render(switch)} />
            </BrowserRouter>
        </ContextProvider<UseStateHandle<User>>>
    }
}

#[wasm_bindgen(start)]
pub fn run_app() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::start_app::<Main>();
}