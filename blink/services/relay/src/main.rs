use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use hyper::client::HttpConnector;
use std::convert::Infallible;
use std::net::SocketAddr;
use hyper::Client;

async fn handle_request(req: Request<Body>, client: Client<HttpConnector>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::POST, "/relay") => {
            // Relays the proxy payload downstream to the target node
            // Target is normally provided by auth headers or body mapping, here we proxy to daemon
            let uri: hyper::Uri = "http://127.0.0.1:3000/stream".parse().unwrap();

            let mut proxy_req = Request::new(req.into_body());
            *proxy_req.method_mut() = Method::POST;
            *proxy_req.uri_mut() = uri;

            match client.request(proxy_req).await {
                Ok(res) => Ok(res),
                Err(_) => {
                    let mut server_error = Response::default();
                    *server_error.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                    Ok(server_error)
                }
            }
        },
        _ => {
            let mut not_found = Response::default();
            *not_found.status_mut() = StatusCode::NOT_FOUND;
            Ok(not_found)
        }
    }
}

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 8082));
    let client = Client::new();

    let make_svc = make_service_fn(move |_conn| {
        let client = client.clone();
        async move {
            Ok::<_, Infallible>(service_fn(move |req| handle_request(req, client.clone())))
        }
    });

    let server = Server::bind(&addr).serve(make_svc);
    println!("Relay listening on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
