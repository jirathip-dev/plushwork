use std::cell::RefCell;

use crate::sound::Sound;

#[derive(Default)]
struct Told {
    rang: Vec<u32>,
    wound: f32,
    friends: u32,
    way: f32,
    edge: f32,
}

thread_local! {
    static TOLD: RefCell<Told> = RefCell::default();
}

pub(crate) fn ring(sound: Sound) {
    TOLD.with_borrow_mut(|told| {
        if told.rang.len() < 16 {
            told.rang.push(sound.number());
        }
    });
}

pub(crate) fn rang() -> Vec<u32> {
    TOLD.with_borrow_mut(|told| std::mem::take(&mut told.rang))
}

pub(crate) fn tell(wound: f32, friends: u32, way: f32, edge: f32) {
    TOLD.with_borrow_mut(|told| {
        (told.wound, told.friends, told.way, told.edge) = (wound, friends, way, edge);
    });
}

pub(crate) fn far() -> Vec<f32> {
    TOLD.with_borrow(|told| {
        let friends = f32::from(u16::try_from(told.friends).unwrap_or(0));
        vec![told.wound, friends, told.way, told.edge]
    })
}
