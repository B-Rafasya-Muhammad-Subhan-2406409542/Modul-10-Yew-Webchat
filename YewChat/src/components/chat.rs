use reqwasm::websocket::{futures::WebSocket, Message};
use futures::channel::mpsc::{unbounded, UnboundedSender};
use serde::{Deserialize, Serialize};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use futures::{SinkExt, StreamExt};
use yew_router::prelude::*;
use crate::Route;
use crate::User;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MessageData {
    pub from: String,
    pub message: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSocketMessage {
    pub message_type: MsgTypes,
    pub data_array: Option<Vec<String>>,
    pub data: Option<String>,
}

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
}

pub struct Chat {
    users: Vec<String>,
    messages: Vec<MessageData>,
    outgoing: Option<UnboundedSender<Message>>,
    chat_input: NodeRef,
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user_ctx, _) = ctx
            .link()
            .context::<UseStateHandle<User>>(Callback::noop())
            .expect("Context tidak ditemukan");

        let username = user_ctx.username.clone();

        if !username.is_empty() {
            let ws = WebSocket::open("ws://127.0.0.1:8080").unwrap();
            let (mut write, mut read) = ws.split();
            let (outgoing_tx, mut outgoing_rx) = unbounded::<Message>();

            let register_msg = WebSocketMessage {
                message_type: MsgTypes::Register,
                data_array: None,
                data: Some(username),
            };
            
            spawn_local(async move {
                while let Some(message) = outgoing_rx.next().await {
                    write.send(message).await.unwrap();
                }
            });

            let _ = outgoing_tx.unbounded_send(Message::Text(serde_json::to_string(&register_msg).unwrap()));

            let outgoing_for_send = outgoing_tx.clone();
            let link = ctx.link().clone();
            spawn_local(async move {
                while let Some(msg) = read.next().await {
                    if let Ok(Message::Text(text)) = msg {
                        link.send_message(Msg::HandleMsg(text));
                    }
                }
            });

            return Self {
                users: vec![],
                messages: vec![],
                outgoing: Some(outgoing_for_send),
                chat_input: NodeRef::default(),
            };

        }

        Self {
            users: vec![],
            messages: vec![],
            outgoing: None,
            chat_input: NodeRef::default(),
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(&s) {
                    match ws_msg.message_type {
                        MsgTypes::Users => {
                            if let Some(users) = ws_msg.data_array {
                                self.users = users;
                                return true; 
                            }
                        }
                        MsgTypes::Message => {
                            if let Some(data) = ws_msg.data {
                                if let Ok(msg_data) = serde_json::from_str::<MessageData>(&data) {
                                    self.messages.push(msg_data);
                                    return true; 
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Msg::SubmitMessage => {
                if let Some(input) = self.chat_input.cast::<web_sys::HtmlInputElement>() {
                    let text = input.value();
                    if let Some(outgoing) = self.outgoing.as_ref() {
                        let chat_msg = WebSocketMessage {
                            message_type: MsgTypes::Message,
                            data_array: None,
                            data: Some(text.clone()),
                        };
                        let json = serde_json::to_string(&chat_msg).unwrap();
                        let _ = outgoing.unbounded_send(Message::Text(json));
                    }
                    input.set_value("");
                }
            }
        }
        false
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);

        let (user_ctx, _) = ctx
            .link()
            .context::<UseStateHandle<User>>(Callback::noop())
            .expect("Context tidak ditemukan");

        if user_ctx.username.is_empty() {
            return html! {
                <div>
                    <h2>{ "Kamu belum login!" }</h2>
                    <Link<Route> to={Route::Login}>{ "Kembali ke Login" }</Link<Route>>
                </div>
            };
        }

        html! {
            <div style="display: flex; gap: 20px;">
                <div style="border-right: 1px solid black; padding-right: 20px;">
                    <h4>{ "Users Online:" }</h4>
                    <ul>
                        { for self.users.iter().map(|u| html! { <li>{ u }</li> }) }
                    </ul>
                </div>

                <div>
                    <h4>{ "Chat Room" }</h4>
                    <div style="height: 300px; width: 400px; border: 1px solid gray; overflow-y: scroll;">
                        { for self.messages.iter().map(|m| html! { 
                            <p><b>{ &m.from }{ ": " }</b>{ &m.message }</p> 
                        }) }
                    </div>
                    <div style="margin-top: 10px;">
                        <input ref={self.chat_input.clone()} type="text" placeholder="Ketik pesan..." />
                        <button onclick={submit}>{ "Kirim" }</button>
                    </div>
                </div>
            </div>
        }
    }
}