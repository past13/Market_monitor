use dioxus::prelude::*;

#[cfg(feature = "server")]
fn main() -> ! {
    use dioxus_server::{axum, DioxusRouterExt, ServeConfig};

    dioxus_server::serve(|| async move {
        Ok(axum::Router::new().serve_dioxus_application(ServeConfig::new(), App))
    })
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut input = use_signal(|| String::from("Hello from frontend!"));
    let mut response = use_signal(|| String::from(""));
    
    rsx! {
        div {
            style: "padding: 20px; font-family: sans-serif;",
            h1 { "Fullstack Dioxus Demo" }
            
            input {
                value: "{input()}",
                oninput: move |e| input.set(e.value()),
                style: "padding: 8px; margin: 10px 0; width: 300px;",
            }
            
            button {
                onclick: move |_| {
                    let input_value = input();
                    spawn(async move {
                        // Call the server function from the frontend
                        match echo_server(input_value).await {
                            Ok(result) => {
                                response.set(format!("Server echoed: {}", result));
                            }
                            Err(e) => {
                                response.set(format!("Error: {}", e));
                            }
                        }
                    });
                },
                style: "padding: 8px 16px; margin: 10px;",
                "Send to Server"
            }
            
            div {
                style: "margin-top: 20px; padding: 10px; background: #f0f0f0;",
                {response()}
            }
        }
    }
}

/// Echo the user input on the server.
#[post("/api/echo")]
async fn echo_server(input: String) -> Result<String, ServerFnError> {
    // Add some logging to debug on the backend
    println!("Backend received: {}", input);
    
    // Simulate some processing
    let result = format!("{} (processed by server)", input);
    
    println!("Backend responding: {}", result);
    Ok(result)
}