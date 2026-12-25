use engine_app::{App, Binds, Gpu};

use crate::talk;

fn begun<A>(gpu: &mut Gpu, make: impl FnOnce(&mut Gpu) -> A) -> A {
    let device = gpu.device.wgpu();
    device.set_device_lost_callback(|_, why| talk::fail(&format!("the graphics stopped: {why}")));
    device.on_uncaptured_error(std::sync::Arc::new(|why| talk::fail(&why.to_string())));
    make(gpu)
}

/// Draws a demo on the page's canvas with this id. `trouble` says why, if it cannot.
#[cfg(target_family = "wasm")]
pub fn open<A: App + 'static>(canvas: &str, make: impl FnOnce(&mut Gpu) -> A + 'static) {
    use engine_render::wgpu::web_sys::{js_sys::futures::spawn_local, wasm_bindgen::JsCast, window};
    std::panic::set_hook(Box::new(|why| talk::fail(&why.to_string())));
    let page = window().and_then(|window| window.document());
    let found = page.and_then(|page| page.get_element_by_id(canvas));
    let Some(canvas) = found.and_then(|canvas| canvas.dyn_into().ok()) else {
        talk::fail("the page has no such canvas");
        return;
    };
    spawn_local(async move {
        if let Err(why) = engine_app::run_on_canvas(canvas, Binds(Vec::new()), |gpu| begun(gpu, make)).await {
            talk::fail(&why.to_string());
        }
    });
}

/// Opens a demo in a window, to work on it without a browser.
#[cfg(not(target_family = "wasm"))]
pub fn open<A: App + 'static>(title: &str, make: impl FnOnce(&mut Gpu) -> A + 'static) {
    let window = engine_app::WindowSpec { title: title.into(), size: (1240, 744) };
    if engine_app::run(window, Binds(Vec::new()), |gpu| begun(gpu, make)) != std::process::ExitCode::SUCCESS {
        talk::fail("the window did not open");
    }
}
