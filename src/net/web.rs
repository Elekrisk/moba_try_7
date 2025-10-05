use bevy::utils::default;


pub fn new_client() -> xwt_erased::Client {
    let options = xwt_web::WebTransportOptions {
        ..default()
    };
    let endpoint = xwt_web::Endpoint {
        options: options.to_js()
    };

    xwt_erased::Client::new(endpoint)
}
