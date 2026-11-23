mod api;

use utoipa_swagger_ui::SwaggerUi;

#[tokio::main]
async fn main() {
    let (router, openapi) = api::router().split_for_parts();

    let app = router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Listening on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
