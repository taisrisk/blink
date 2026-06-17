use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use std::convert::Infallible;
use std::net::SocketAddr;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ProvisionRequest {
    pub provider: String,
    pub gpu_type: String,
}

#[derive(Serialize)]
struct ProvisionResponse {
    status: String,
    node_id: String,
    ip_address: String,
}

async fn handle_request(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::POST, "/provision") => {
            let res = ProvisionResponse {
                status: "provisioning".to_string(),
                node_id: "node_123".to_string(),
                ip_address: "1.2.3.4".to_string(),
            };
            Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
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
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let make_svc = make_service_fn(|_conn| async {
        Ok::<_, Infallible>(service_fn(handle_request))
    });

    let server = Server::bind(&addr).serve(make_svc);
    println!("Marketplace Manager listening on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
