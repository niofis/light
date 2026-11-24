use ilios_types::{camera::Camera, color::Color, section::Section, world::World};
use kosmos::SceneDescriptor;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct RenderParams {
    pub width: u32,
    pub height: u32,
    pub world: World,
    pub camera: Camera,
    pub samples: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum LensOperation {
    Init(RenderParams),
    Render(Section),
}

pub struct Lens {
    workers: Vec<Arc<Mutex<Box<dyn Worker>>>>,
    render_params: Option<RenderParams>,
    image: Arc<Mutex<Vec<Color>>>,
}

trait Worker: Send {
    fn init(&mut self, render_arams: &RenderParams);
    fn render(&mut self, section: &Section) -> Vec<Color>;
}

struct RemoteWorker {
    address: String,
    stream: TcpStream,
}

impl RemoteWorker {
    fn new(addr: &str) -> Self {
        let stream = TcpStream::connect(addr).unwrap();
        RemoteWorker {
            address: addr.to_owned(),
            stream,
        }
    }
}
impl Worker for RemoteWorker {
    fn init(&mut self, render_params: &RenderParams) {
        let operation = LensOperation::Init(render_params.clone());
        let bytes = postcard::to_stdvec_cobs(&operation).expect("serializing init operation");
        let stream = &mut self.stream;
        stream.write_all(&bytes).expect("write_all");
        let mut buffer = [0u8, 1];
        stream.read(&mut buffer).expect("ready");
    }
    fn render(&mut self, section: &Section) -> Vec<Color> {
        let operation = LensOperation::Render(section.clone());
        let bytes = postcard::to_stdvec_cobs(&operation).unwrap();
        let stream = &mut self.stream;
        stream.write_all(&bytes).expect("sending to worker");
        let mut buffer: Vec<u8> = vec![];
        let mut bf = BufReader::new(stream);
        bf.read_until(0, &mut buffer)
            .expect("render receiving result");
        let section: Vec<Color> = postcard::from_bytes_cobs(&mut buffer).expect("render section");
        section
    }
}

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    sync::{
        Arc, LockResult, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::{self, JoinHandle},
};

pub struct ReqResChannel<T, U> {
    pub req_sender: Arc<Sender<T>>,
    pub req_receiver: Receiver<T>,
    pub res_sender: Arc<Sender<U>>,
    pub res_receiver: Receiver<U>,
}

impl<T: Clone, U: Clone> ReqResChannel<T, U> {
    pub fn new() -> Self {
        let (req_sender, req_receiver): (Sender<T>, Receiver<T>) = channel();
        let (res_sender, res_receiver): (Sender<U>, Receiver<U>) = channel();
        ReqResChannel {
            req_sender: Arc::new(req_sender),
            req_receiver: (req_receiver),
            res_sender: Arc::new(res_sender),
            res_receiver: (res_receiver),
        }
    }
}

impl Lens {
    pub fn initialize(&mut self, render_params: &RenderParams) -> Result<(), String> {
        self.render_params = Some(render_params.clone());
        self.image = Arc::new(Mutex::new(vec![
            Color::default();
            (render_params.width * render_params.height)
                as usize
        ]));
        self.workers
            .iter_mut()
            .for_each(|w| w.lock().expect("lock w").init(render_params));
        Ok(())
    }

    fn from_builder(builder: &LensBuilder) -> Lens {
        Lens {
            workers: builder
                .workers
                .iter()
                .map(|w| match w {
                    WorkerType::Local => RemoteWorker::new(""),
                    WorkerType::Remote(addr) => RemoteWorker::new(addr),
                })
                .map(|w| Box::new(w) as Box<dyn Worker>)
                .map(Mutex::new)
                .map(Arc::new)
                .collect(),
            render_params: None,
            image: Arc::new(Mutex::new(vec![])),
        }
    }

    pub fn render(&mut self) -> Vec<Color> {
        let width = self.render_params.as_ref().map_or(0, |prms| prms.width);
        let height = self.render_params.as_ref().map_or(0, |prms| prms.height);
        let v_delta = height / self.workers.len() as u32;
        let workers = &mut self.workers;
        let image = &self.image;
        let samples = self.render_params.as_ref().map_or(1, |prms| prms.samples);
        println!("samples: {}", samples);
        let threads: Vec<JoinHandle<()>> = workers
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let w = w.clone();
                let image = image.clone();
                thread::spawn(move || {
                    let section = Section {
                        left: 0,
                        top: (i as u32) * v_delta,
                        width: width,
                        height: v_delta,
                    };
                    for si in 0..samples {
                        println!(
                            "worker: {} sample: {} start: {} end: {}",
                            i,
                            si,
                            section.top,
                            section.top + v_delta
                        );
                        let img = w.lock().unwrap().render(&section);
                        img.into_iter().enumerate().for_each(|(idx, px)| {
                            let x = idx % section.width as usize + section.left as usize;
                            let y = idx / section.width as usize + section.top as usize;
                            let pixel = x + y * width as usize;
                            if let LockResult::Ok(mut image) = image.lock() {
                                image[pixel] = image[pixel] + px;
                            }
                        });
                    }
                })
            })
            .collect();
        threads
            .into_iter()
            .for_each(|t| t.join().expect("thread join"));
        self.image
            .lock()
            .unwrap()
            .clone()
            .into_iter()
            .map(|c| c / samples as f32)
            .collect()
    }
}

#[derive(Clone)]
pub struct LensBuilder {
    pub workers: Vec<WorkerType>,
    pub scene: Option<SceneDescriptor>,
}

impl LensBuilder {
    pub fn new() -> LensBuilder {
        LensBuilder {
            workers: vec![],
            scene: None,
        }
    }
    pub fn add_worker(&mut self, worker: WorkerType) -> &mut LensBuilder {
        self.workers.push(worker);
        self
    }
    pub fn build(&mut self) -> Lens {
        Lens::from_builder(self)
    }
}

#[derive(Clone)]
pub enum WorkerType {
    Local,
    Remote(String),
}
