use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use std::convert::Infallible;
use std::net::SocketAddr;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct RouteRequest {
    session_id: String,
    prompt: String,
    context: String,
    mode: String,
}

#[derive(Serialize)]
struct RouteResponse {
    status: String,
    target_node: String,
}

async fn handle_request(req: Request<Body>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::POST, "/route") => {
            let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid body")).unwrap()),
            };

            let _route_req: RouteRequest = match serde_json::from_slice(&body_bytes) {
                Ok(r) => r,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap()),
            };

            // In a real system, the Orchestrator would track sessions to nodes via Redis or Memory
            // and determine the optimal node for execution based on health metrics.
            let res = RouteResponse {
                status: "success".to_string(),
                target_node: "127.0.0.1:3000".to_string(), // In this local monorepo, route to the daemon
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
    let addr = SocketAddr::from(([0, 0, 0, 0], 8081));
    let make_svc = make_service_fn(|_conn| async {
        Ok::<_, Infallible>(service_fn(handle_request))
    });

    let server = Server::bind(&addr).serve(make_svc);
    println!("Orchestrator listening on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
