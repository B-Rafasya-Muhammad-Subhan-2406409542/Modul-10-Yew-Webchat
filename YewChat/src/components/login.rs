use yew::prelude::*;
use yew_router::prelude::*;
use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(String::new);

    let user_ctx = use_context::<UseStateHandle<User>>().expect("Context tidak ditemukan");
    let history = use_history().expect("History tidak ditemukan");

    

    let oninput = {
        let current_username = username.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onmousedown = {
        let username = username.clone();
        let user_ctx = user_ctx.clone();
        let history = history.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            user_ctx.set(User {
                username: (*username).clone(),
            });
            history.push(Route::Chat);
        })
    };

    html! {
        <div>
            <h1>{ "Selamat Datang di YewChat!" }</h1>
            <input 
                type="text" 
                {oninput} 
                placeholder="Masukkan username kamu..." 
            />
            
            <button onmousedown={onmousedown} disabled={username.len() < 2}>
                { "Connect" }
            </button>
        </div>
    }
}