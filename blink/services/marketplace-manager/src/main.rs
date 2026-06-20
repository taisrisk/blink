use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, Method, StatusCode};
use std::convert::Infallible;
use std::net::SocketAddr;
use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::sync::Arc;

struct AppState {
    // ⚡ Bolt Optimization: Reuse reqwest Client
    // Sharing a single client instance allows the application to utilize connection
    // pooling. This avoids the expensive overhead of establishing new TCP connections
    // and TLS handshakes on every single external API request.
    client: Client,
}

#[derive(Deserialize)]
pub struct ProvisionRequest {
    pub api_token: String,
    pub image: String,
    pub disk_space: f64,
}

#[derive(Deserialize)]
pub struct DestroyRequest {
    pub api_token: String,
    pub instance_id: u64,
}

#[derive(Serialize)]
struct StatusResponse {
    status: String,
    instance_id: Option<u64>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct VastOffersResponse {
    offers: Vec<VastOffer>,
}

#[derive(Deserialize, Clone)]
struct VastOffer {
    id: u64,
    #[allow(dead_code)]
    machine_id: u64,
    dph_total: f64,
    #[allow(dead_code)]
    gpu_name: String,
    #[allow(dead_code)]
    num_gpus: u32,
    rentable: bool,
}

#[derive(Serialize)]
struct VastCreateInstanceRequest {
    client_id: String,
    image: String,
    args: Vec<String>,
    env: std::collections::HashMap<String, String>,
    disk: f64,
    runtype: String,
}

#[derive(Deserialize)]
struct VastCreateInstanceResponse {
    success: bool,
    new_contract: Option<u64>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct VastDestroyInstanceResponse {
    success: bool,
    error: Option<String>,
}

async fn handle_request(state: Arc<AppState>, req: Request<Body>) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::POST, "/provision") => {
            let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid body")).unwrap()),
            };

            let prov_req: ProvisionRequest = match serde_json::from_slice(&body_bytes) {
                Ok(r) => r,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap()),
            };

            // Clone is cheap; it only duplicates the Arc pointer, sharing the underlying connection pool.
            let client = state.client.clone();

            let search_url = "https://console.vast.ai/api/v0/bundles/";
            let query = "{\"gpu_name\": {\"eq\": \"RTX 3090\"}, \"rentable\": {\"eq\": true}}";

            let search_res = client.get(search_url)
                .query(&[("q", query)])
                .send()
                .await;

            let offers_resp: VastOffersResponse = match search_res {
                Ok(r) => match r.json().await {
                    Ok(j) => j,
                    Err(e) => return Ok(Response::builder().status(500).body(Body::from(format!("Failed to parse offers: {}", e))).unwrap())
                },
                Err(e) => return Ok(Response::builder().status(500).body(Body::from(format!("Failed to search vast.ai: {}", e))).unwrap())
            };

            let best_offer = offers_resp.offers.into_iter()
                .filter(|o| o.rentable)
                .min_by(|a, b| a.dph_total.partial_cmp(&b.dph_total).unwrap_or(std::cmp::Ordering::Equal));

            match best_offer {
                Some(offer) => {
                    let create_url = format!("https://console.vast.ai/api/v0/asks/{}/", offer.id);
                    let create_payload = VastCreateInstanceRequest {
                        client_id: "me".to_string(),
                        image: prov_req.image,
                        args: vec![],
                        env: std::collections::HashMap::new(),
                        disk: prov_req.disk_space,
                        runtype: "ssh".to_string(),
                    };

                    let create_res = client.put(&create_url)
                        .header("Authorization", format!("Bearer {}", prov_req.api_token))
                        .json(&create_payload)
                        .send()
                        .await;

                    match create_res {
                        Ok(r) => {
                            let resp_text = r.text().await.unwrap_or_default();
                            if let Ok(create_resp) = serde_json::from_str::<VastCreateInstanceResponse>(&resp_text) {
                                if create_resp.success {
                                    let res = StatusResponse {
                                        status: "success".to_string(),
                                        instance_id: create_resp.new_contract,
                                        error: None,
                                    };
                                    Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                                } else {
                                    let res = StatusResponse {
                                        status: "error".to_string(),
                                        instance_id: None,
                                        error: create_resp.error,
                                    };
                                    Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                                }
                            } else {
                                let res = StatusResponse {
                                    status: "error".to_string(),
                                    instance_id: None,
                                    error: Some("Invalid response from Vast".to_string()),
                                };
                                Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                            }
                        },
                        Err(e) => {
                            let res = StatusResponse {
                                status: "error".to_string(),
                                instance_id: None,
                                error: Some(format!("Request failed: {}", e)),
                            };
                            Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                        }
                    }
                },
                None => {
                    let res = StatusResponse {
                        status: "error".to_string(),
                        instance_id: None,
                        error: Some("No suitable offers found".to_string()),
                    };
                    Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                }
            }
        },
        (&Method::POST, "/destroy") => {
            let body_bytes = match hyper::body::to_bytes(req.into_body()).await {
                Ok(b) => b,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid body")).unwrap()),
            };

            let destroy_req: DestroyRequest = match serde_json::from_slice(&body_bytes) {
                Ok(r) => r,
                Err(_) => return Ok(Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap()),
            };

            let client = state.client.clone();
            let destroy_url = format!("https://console.vast.ai/api/v0/instances/{}/", destroy_req.instance_id);

            let destroy_res = client.delete(&destroy_url)
                .header("Authorization", format!("Bearer {}", destroy_req.api_token))
                .send()
                .await;

            match destroy_res {
                Ok(r) => {
                    let resp_text = r.text().await.unwrap_or_default();
                    if let Ok(vast_resp) = serde_json::from_str::<VastDestroyInstanceResponse>(&resp_text) {
                        if vast_resp.success {
                            let res = StatusResponse {
                                status: "success".to_string(),
                                instance_id: Some(destroy_req.instance_id),
                                error: None,
                            };
                            Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                        } else {
                            let res = StatusResponse {
                                status: "error".to_string(),
                                instance_id: None,
                                error: vast_resp.error,
                            };
                            Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                        }
                    } else {
                        let res = StatusResponse {
                            status: "error".to_string(),
                            instance_id: None,
                            error: Some("Invalid response from Vast".to_string()),
                        };
                        Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
                    }
                },
                Err(e) => {
                    let res = StatusResponse {
                        status: "error".to_string(),
                        instance_id: None,
                        error: Some(format!("Request failed: {}", e)),
                    };
                    Ok(Response::new(Body::from(serde_json::to_string(&res).unwrap())))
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
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));

    let state = Arc::new(AppState {
        client: Client::new(),
    });

    let make_svc = make_service_fn(move |_conn| {
        let state = state.clone();
        async move {
            Ok::<_, Infallible>(service_fn(move |req| handle_request(state.clone(), req)))
        }
    });

    let server = Server::bind(&addr).serve(make_svc);
    println!("Marketplace Manager listening on http://{}", addr);

    if let Err(e) = server.await {
        eprintln!("server error: {}", e);
    }
}
