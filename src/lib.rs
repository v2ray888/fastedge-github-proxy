use fastedge::{
    body::Body,
    http::{Request, Response, Error},
};

#[fastedge::http]
fn main(req: Request<Body>) -> Result<Response<Body>, Error> {
    // 这是一个基础的返回模板，后续可在此处补充 GitHub 转发逻辑
    Response::builder()
        .status(fastedge::http::StatusCode::OK)
        .body(Body::from("Hello from FastEdge!"))
}
