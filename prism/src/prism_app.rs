use core::fmt;
use std::{
    fmt::{Display, Formatter},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread,
    time::Instant,
};

use eframe::CreationContext;
use egui::{ColorImage, ImageData};
use lens::{LensBuilder, RenderParams, WorkerType};

use crate::req_res_channel::ReqResChannel;

pub struct PrismApp {
    show_render_window: Arc<AtomicBool>,
    render_result: Arc<Mutex<RenderingStatus>>,
    request_sender: Arc<Sender<RenderRequest>>,
    rendering: bool,
    rendering_settings: RenderingSettings,
}

#[derive(Clone, PartialEq)]
enum RenderRequest {
    Start(usize, usize),
    Clear,
}

#[derive(Clone)]
enum RenderingStatus {
    Idle,
    Working {
        image: ColorImage,
    },
    Done {
        image: ColorImage,
        stats: RenderStats,
    },
}

#[derive(Clone, Default)]
struct RenderStats {
    elapsed_time: f32,
}

impl PrismApp {
    pub fn new(cc: &CreationContext) -> Self {
        let req_res_channel: ReqResChannel<RenderRequest, RenderingStatus> = ReqResChannel::new();

        let app = PrismApp {
            show_render_window: Default::default(),
            render_result: Arc::new(Mutex::new(RenderingStatus::Idle)),
            request_sender: req_res_channel.req_sender.clone(),
            rendering: false,
            rendering_settings: RenderingSettings {
                resolution: Resolutions::H1080,
                samples: 1,
            },
        };

        let request_receiver = req_res_channel.req_receiver;
        let response_sender = req_res_channel.res_sender.clone();

        let frame = cc.egui_ctx.clone();
        thread::spawn(move || {
            while let Ok(request) = request_receiver.recv() {
                if let RenderRequest::Start(width, height) = request {
                    let mut lens = LensBuilder::new()
                        // .add_worker(WorkerType::Remote("127.0.0.1:2997".to_string()))
                        // .add_worker(WorkerType::Remote("cluster-00.local:2997".to_string()))
                        .add_worker(WorkerType::Remote("cluster-01.local:2997".to_string()))
                        .add_worker(WorkerType::Remote("cluster-02.local:2997".to_string()))
                        .add_worker(WorkerType::Remote("cluster-03.local:2997".to_string()))
                        .add_worker(WorkerType::Remote("cluster-04.local:2997".to_string()))
                        .build();
                    let params = RenderParams {
                        width: width as u32,
                        height: height as u32,
                        world: ilios::demos::cornell(),
                        camera: ilios_types::camera::Camera::new(
                            ilios_types::geometry::Point(0.0, 0.75, -36.0),
                            ilios_types::geometry::Point(-1.0, 1.5, -35.0),
                            ilios_types::geometry::Point(-1.0, 0.0, -35.0),
                            ilios_types::geometry::Point(1.0, 1.5, -35.0),
                        ),
                        samples: 1,
                    };
                    lens.initialize(&params).unwrap();
                    let timer = Instant::now();
                    let result = lens.render();
                    let bpp = 4;
                    let mut pixels: Vec<u8> = vec![0; width * height * bpp];
                    for y in 0..height {
                        for x in 0..width {
                            let pixel = y * width + x;
                            let offset = pixel * bpp;
                            let color = result[pixel].as_gamma_corrected_rgb_u8();
                            pixels[offset] = color.0;
                            pixels[offset + 1] = color.1;
                            pixels[offset + 2] = color.2;
                            pixels[offset + 3] = 255;
                        }
                    }

                    let image = ColorImage::from_rgba_unmultiplied([width, height], &pixels);
                    let result = RenderingStatus::Done {
                        image,
                        stats: RenderStats {
                            elapsed_time: timer.elapsed().as_secs_f32(),
                        },
                    };
                    response_sender.send(result).unwrap();
                }
            }
        });

        let response_receiver = req_res_channel.res_receiver;
        let render_result = Arc::clone(&app.render_result);
        thread::spawn(move || {
            while let Ok(response) = response_receiver.recv() {
                *render_result.lock().unwrap() = response;
                frame.request_repaint();
            }
        });

        return app;
    }
}

struct RenderingSettings {
    resolution: Resolutions,
    samples: usize,
}

#[derive(PartialEq, Clone, Copy)]
enum Resolutions {
    H180,
    H360,
    H720,
    H1080,
    H1440,
    H2160,
    H4320,
}

impl Resolutions {
    fn tuple(&self) -> (usize, usize) {
        match self {
            Resolutions::H180 => (320, 180),
            Resolutions::H360 => (640, 360),
            Resolutions::H720 => (1280, 720),
            Resolutions::H1080 => (1920, 1080),
            Resolutions::H1440 => (2560, 1440),
            Resolutions::H2160 => (3840, 2160),
            Resolutions::H4320 => (7680, 4320),
        }
    }
}

impl Display for Resolutions {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (w, h) = self.tuple();
        write!(f, "{}x{}", w, h)
    }
}

impl eframe::App for PrismApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (width, height) = self.rendering_settings.resolution.tuple();
        let render_result = Arc::clone(&self.render_result);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label("A front end for the Light renderer");
                ui.separator();
                ui.label("Render settings");
                egui::Grid::new("grid").num_columns(2).show(ui, |ui| {
                    ui.label("Resolution");
                    egui::ComboBox::from_id_salt("resolution")
                        .selected_text(self.rendering_settings.resolution.to_string())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H180,
                                Resolutions::H180.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H360,
                                Resolutions::H360.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H720,
                                Resolutions::H720.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H1080,
                                Resolutions::H1080.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H1440,
                                Resolutions::H1440.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H2160,
                                Resolutions::H2160.to_string(),
                            );
                            ui.selectable_value(
                                &mut self.rendering_settings.resolution,
                                Resolutions::H4320,
                                Resolutions::H4320.to_string(),
                            );
                        });
                    ui.end_row();

                    let mut samples_string: String = self.rendering_settings.samples.to_string();
                    ui.text_edit_singleline(&mut samples_string);
                    self.rendering_settings.samples = samples_string
                        .parse()
                        .unwrap_or(self.rendering_settings.samples);
                    ui.end_row();
                });
            });

            if ui
                .add(egui::Button::new("Render").min_size(egui::vec2(ui.available_width(), 0.0)))
                .clicked()
            {
                self.show_render_window.store(true, Ordering::Relaxed);
                // if !self.rendering {
                self.rendering = true;
                self.request_sender
                    .send(RenderRequest::Start(width, height))
                    .unwrap();
                // let response_receiver = Arc::clone(&self.response_receiver);
                // let render_result = Arc::clone(&self.render_result);
                // thread::spawn(move || {
                //     let response = response_receiver.lock().unwrap().recv().unwrap();
                //     *render_result.lock().unwrap() = response;
                // });
                // }
            }
            let elaped = match render_result.lock().unwrap().clone() {
                RenderingStatus::Done { image: _, stats } => stats.elapsed_time,
                _ => 0.0,
            };
            egui::Grid::new("grid").num_columns(2).show(ui, |ui| {
                ui.label("Render Stats");
                ui.end_row();
                ui.label("Elapsed");
                ui.label(format!("{}s", elaped));
                ui.end_row();
            });

            if self.show_render_window.load(Ordering::Relaxed) {
                let show_render_window = Arc::clone(&self.show_render_window);
                let render_result = Arc::clone(&self.render_result);
                ui.ctx().show_viewport_immediate(
                    egui::ViewportId::from_hash_of("rendering_result"),
                    egui::ViewportBuilder::default()
                        .with_title("Rendering Result")
                        .with_inner_size([1280.0, 720.0])
                        .with_position([0.0, 0.0]),
                    move |ui, _class| {
                        let image = match render_result.lock().unwrap().clone() {
                            RenderingStatus::Done { image, stats: _ } => image,
                            _ => ColorImage::example(),
                        };
                        egui::CentralPanel::default().show(ui, |ui| {
                            let image = ImageData::Color(Arc::new(image));
                            let texture =
                                ui.ctx().load_texture("render", image, Default::default());
                            ui.add(egui::Image::from(&texture).shrink_to_fit());

                            if ui.input(|i| i.viewport().close_requested()) {
                                show_render_window.store(false, Ordering::Relaxed);
                            }
                        });
                    },
                );
            }
            // }
        });
    }
}
