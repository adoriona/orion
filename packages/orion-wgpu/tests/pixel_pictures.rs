use std::sync::{LazyLock, Mutex, PoisonError};

use orion_core::{StyleSheet, Ui};
use orion_wgpu::{OFFSCREEN_FORMAT, Offscreen, Renderer};

const SIDE: u32 = 32;
const SHEET: &str = "sheet.png";
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const PIECE: u32 = 2;
const NO_GPU: &str = "the test needs a GPU or a software one";

/// One for the whole program, as in a real host: opening the driver from several threads at once can crash it.
static GPU: LazyLock<Mutex<(wgpu::Device, wgpu::Queue)>> = LazyLock::new(|| {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect(NO_GPU);
    Mutex::new(
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap(),
    )
});

/// A row of the first two texels of a sheet, `width` pixels wide; the third texel is green.
fn row(width: f32, rendering: &str) -> Vec<[u8; 4]> {
    let mut ui = Ui::new();
    ui.set_viewport(SIDE as f32, SIDE as f32, 1.0);
    let table = format!(
        r#"{{"version": 0, "rules": [{{"selector": [{{"classes": ["icon"]}}], "declarations": [
            ["width", {{"px": {width}}}], ["height", {{"px": {width}}}],
            ["object-view-box", {{"view_box": [[0,0],[0,0],[{PIECE},0],[{PIECE},0]]}}],
            ["image-rendering", "{rendering}"]]}}]}}"#
    );
    ui.set_style_sheet("app.css", StyleSheet::from_json(&table).unwrap());
    ui.apply_ops(&format!(
        r#"[["c",1,"img"],["a",1,"src","{SHEET}"],["a",1,"class","icon"],["i",0,1,null]]"#
    ))
    .unwrap();
    let texels = [RED, BLUE, GREEN, GREEN].concat().repeat(4);
    ui.set_image(SHEET, 4, 4, Some(texels)).unwrap();
    ui.update();
    let pixels = draw(&mut ui);
    let middle = (width as u32 / 4 * SIDE) as usize;
    pixels[middle..middle + width as usize].to_vec()
}

fn draw(ui: &mut Ui) -> Vec<[u8; 4]> {
    let gpu = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let (device, queue) = &*gpu;
    let target = Offscreen::new(device, SIDE, SIDE);
    let mut renderer = Renderer::new(device, OFFSCREEN_FORMAT);
    renderer.prepare(device, queue, ui);
    renderer.draw(device, queue, &target.view, wgpu::Color::BLACK);
    let bytes = target.read_rgba(device, queue);
    bytes.as_chunks::<4>().0.to_vec()
}

#[test]
fn whole_sizes_have_flat_texels() {
    assert_eq!(row(6.0, "pixelated"), [RED, RED, RED, BLUE, BLUE, BLUE]);
}

#[test]
fn other_sizes_mix_only_the_pixel_on_an_edge() {
    let pixels = row(5.0, "pixelated");
    assert_eq!(pixels[..2], [RED, RED]);
    assert_eq!(pixels[3..], [BLUE, BLUE]);
    assert!(pixels[2][0].abs_diff(pixels[2][2]) <= 1);
}

#[test]
fn a_smooth_picture_mixes_texels_but_not_its_neighbours() {
    let pixels = row(6.0, "auto");
    assert!(pixels[2][2] > 0);
    assert!(pixels.iter().all(|pixel| pixel[1] == 0));
}
