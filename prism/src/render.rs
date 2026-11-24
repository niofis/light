use ilios::{Accelerator, Algorithm, BvhBuildMethod, RenderMethod, Renderer, demos};
use ilios_types::{camera::Camera, color::Color, geometry::Point, section::Section};

pub fn render(width: usize, height: usize) -> Vec<Color> {
    let mut renderer_builder = Renderer::builder();
    let camera = Camera::new(
        Point(0.0, 0.75, -36.0),
        Point(-1.0, 1.5, -35.0),
        Point(-1.0, 0.0, -35.0),
        Point(1.0, 1.5, -35.0),
    );
    renderer_builder
        .width(width as u32)
        .height(height as u32)
        .camera(camera.clone())
        .algorithm(Algorithm::PathTracing)
        .render_method(RenderMethod::Tiles)
        .world(demos::cornell())
        .bvh_build_method(BvhBuildMethod::Sah)
        .accelerator(Accelerator::BoundingVolumeHierarchy);
    let mut renderer = renderer_builder.build();
    let section = Section::new(0, 0, width as u32, height as u32);
    renderer.render(&section)
}
