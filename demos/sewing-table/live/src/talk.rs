use std::cell::RefCell;

use engine_render::Vec2;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::play::Act;
use crate::stock::Order;
use crate::tailor::Cost;

/// What the page asked for since the last frame, and what it holds down.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub order: Option<Order>,
    pub turn: Vec2,
    pub tap: Option<Vec2>,
    pub act: Option<Act>,
    pub stick: Vec2,
    pub hurry: bool,
    pub playing: bool,
}

#[derive(Clone, Debug, Default)]
struct Told {
    busy: bool,
    cost: Option<Cost>,
    plain: u8,
    afloat: bool,
    frames: u32,
    failed: Option<String>,
}

thread_local! {
    static HEARD: RefCell<Heard> = RefCell::default();
    static TOLD: RefCell<Told> = RefCell::default();
}

pub fn hear() -> Heard {
    HEARD.with_borrow_mut(|heard| {
        let (stick, hurry, playing) = (heard.stick, heard.hurry, heard.playing);
        std::mem::replace(heard, Heard { stick, hurry, playing, ..Heard::default() })
    })
}

pub fn tell(busy: bool, cost: Option<Cost>, plain: u8, afloat: bool) {
    TOLD.with_borrow_mut(|told| {
        let asked = HEARD.with_borrow(|heard| heard.order.is_some());
        (told.busy, told.cost, told.plain, told.afloat) = (busy || asked, cost, plain, afloat);
        told.frames = if cost.is_some() { told.frames.saturating_add(1) } else { 0 };
    });
}

pub fn fail(why: &str) {
    TOLD.with_borrow_mut(|told| {
        told.failed.get_or_insert_with(|| why.to_owned());
    });
}

/// Sews this toy in this outfit. An empty fabric or a dye under 0 keeps the pattern's own.
#[wasm_bindgen]
pub fn wear(toy: String, outfit: String, fabric: String, dye: i32) {
    let dye = u32::try_from(dye).ok();
    HEARD.with_borrow_mut(|heard| heard.order = Some(Order { toy, outfit, fabric, dye }));
    TOLD.with_borrow_mut(|told| told.busy = true);
}

/// Turns the view, in radians.
#[wasm_bindgen]
pub fn look(across: f32, up: f32) {
    HEARD.with_borrow_mut(|heard| heard.turn += Vec2::new(across, up));
}

/// Walks to a place on the picture, each side counted 0 to 1 from the top left.
#[wasm_bindgen]
pub fn tap(across: f32, down: f32) {
    HEARD.with_borrow_mut(|heard| heard.tap = Some(Vec2::new(across, down)));
}

/// Holds a way to go: right and ahead, each -1 to 1.
#[wasm_bindgen]
pub fn steer(right: f32, ahead: f32, hurry: bool) {
    HEARD.with_borrow_mut(|heard| (heard.stick, heard.hurry) = (Vec2::new(right, ahead), hurry));
}

#[wasm_bindgen]
pub fn play(playing: bool) {
    HEARD.with_borrow_mut(|heard| heard.playing = playing);
}

/// Does `jump`, `wave` or `sit`.
#[wasm_bindgen]
pub fn act(name: &str) {
    let act = match name {
        "jump" => Act::Jump,
        "wave" => Act::Wave,
        "sit" => Act::Sit,
        _ => return,
    };
    HEARD.with_borrow_mut(|heard| heard.act = Some(act));
}

/// Whether it is sewing, how many frames have shown a toy, how plain the picture is, whether it swims, then triangles close and far, fibres and joints.
#[wasm_bindgen]
pub fn told() -> Vec<u32> {
    TOLD.with_borrow(|told| {
        let Cost { near, far, fibres, joints } = told.cost.unwrap_or_default();
        let sizes = [near, far, fibres, joints].map(|n| u32::try_from(n).unwrap_or(u32::MAX));
        let mut all = vec![u32::from(told.busy), told.frames, u32::from(told.plain), u32::from(told.afloat)];
        all.extend(sizes);
        all
    })
}

/// Why it stopped, if it did.
#[wasm_bindgen]
pub fn trouble() -> Option<String> {
    TOLD.with_borrow(|told| told.failed.clone())
}
