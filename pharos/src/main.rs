use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

use ilios::{Accelerator, Algorithm, BvhBuildMethod, RenderMethod, Renderer};
use lens::LensOperation;

fn handle_client(mut stream: TcpStream, renderer: Arc<Mutex<Option<Renderer>>>) {
    loop {
        let mut buffer: Vec<u8> = vec![];
        let mut bf = BufReader::new(&mut stream);
        match bf.read_until(0, &mut buffer) {
            Ok(0) => {
                println!("connection closed");
                return;
            }
            Err(err) => {
                println!("connection error: {:?}", err);
                return;
            }
            _ => {}
        };

        let operation: LensOperation =
            postcard::from_bytes_cobs(&mut buffer).expect("operation parse");
        match operation {
            LensOperation::Init(render_params) => {
                println!("Init");
                let mut renderer_builder = Renderer::builder();
                renderer_builder
                    .width(render_params.width)
                    .height(render_params.height)
                    .camera(render_params.camera)
                    .algorithm(Algorithm::PathTracing)
                    .render_method(RenderMethod::Tiles)
                    .world(render_params.world)
                    .bvh_build_method(BvhBuildMethod::Sah)
                    .accelerator(Accelerator::BoundingVolumeHierarchy);
                renderer
                    .lock()
                    .expect("renderer lock")
                    .replace(renderer_builder.build());
                let bytes = [1];
                stream.write_all(&bytes).expect("ready");
            }
            LensOperation::Render(section) => {
                println!("Render -> section: {:?}", section);
                let mut option_r = renderer.lock().expect("renderer lock");
                let image = if let Some(renderer) = option_r.as_mut() {
                    renderer.render(&section)
                } else {
                    vec![]
                };
                let bytes: Vec<u8> = postcard::to_allocvec_cobs(&image).unwrap();
                stream.write_all(&bytes).expect("handle_client write_all");
                println!("Response sent");
            }
        };
    }
}

fn main() {
    let addr = "0.0.0.0:2997";
    let listener = TcpListener::bind(addr).unwrap();
    println!("Listening to {}", addr);
    let renderer: Arc<Mutex<Option<Renderer>>> = Arc::new(Mutex::new(None));

    for stream in listener.incoming() {
        println!("Incoming client");
        handle_client(stream.unwrap(), renderer.clone());
    }
}
