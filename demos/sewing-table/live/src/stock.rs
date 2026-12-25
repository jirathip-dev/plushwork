use plush_sewn::{Fabric, Outfit, Pattern, Stuff};

type Shelf<T> = &'static [(&'static str, fn() -> T)];

include!(concat!(env!("OUT_DIR"), "/stock.rs"));

/// What the visitor asked for, by the names of the folders. An empty fabric or no dye keeps the pattern's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    pub toy: String,
    pub outfit: String,
    pub fabric: String,
    pub dye: Option<u32>,
}

fn found<T: Copy>(list: &[(&str, T)], name: &str) -> Option<T> {
    list.iter().find(|(own, _)| *own == name).map(|(_, one)| *one)
}

impl Order {
    /// The toy and outfit to sew, or nothing if there is no such toy.
    pub fn filled(&self) -> Option<(Pattern, Outfit)> {
        let pattern = found(TOYS, &self.toy)?();
        let outfit = found(OUTFITS, &self.outfit).map_or_else(Outfit::default, |outfit| outfit());
        let dye = self.dye.map(plush_sewn::dye);
        Some((redone(pattern, found(FABRICS, &self.fabric), dye), outfit))
    }
}

fn alike(one: [f32; 3], other: [f32; 3]) -> bool {
    one.map(f32::to_bits) == other.map(f32::to_bits)
}

fn redone(mut pattern: Pattern, fabric: Option<Fabric>, dye: Option<[f32; 3]>) -> Pattern {
    let was = pattern.stuff;
    let redo = |stuff: &mut Stuff| {
        let own = *stuff;
        if own.fabric == was.fabric {
            stuff.fabric = fabric.unwrap_or(own.fabric);
        }
        if alike(own.colour, was.colour) {
            stuff.colour = dye.unwrap_or(own.colour);
        }
    };
    redo(&mut pattern.stuff);
    pattern.pieces.iter_mut().filter_map(|piece| piece.stuff.as_mut()).for_each(redo);
    pattern.patches.iter_mut().map(|patch| &mut patch.stuff).for_each(redo);
    pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(toy: &str, fabric: &str, dye: Option<u32>) -> Pattern {
        let (outfit, fabric) = (String::new(), fabric.to_owned());
        let order = Order { toy: toy.to_owned(), outfit, fabric, dye };
        order.filled().unwrap().0
    }

    #[test]
    fn an_order_with_no_changes_is_the_pattern_as_drawn() {
        for (name, pattern) in TOYS {
            assert_eq!(order(name, "", None), pattern());
        }
    }

    #[test]
    fn new_cloth_reaches_every_part_that_had_the_old_one_and_no_other() {
        let dye = 0x003a_6ea5;
        for (name, pattern) in TOYS {
            let (old, new) = (pattern(), order(name, "tin", Some(dye)));
            assert_eq!(new.stuff, Fabric::TIN.dyed(plush_sewn::dye(dye)));
            for (old_patch, patch) in old.patches.iter().zip(&new.patches) {
                let kept = old_patch.stuff.fabric != old.stuff.fabric;
                let expected = if kept { old_patch.stuff.fabric } else { Fabric::TIN };
                assert_eq!(patch.stuff.fabric, expected, "{name}");
                let same_dye = alike(old_patch.stuff.colour, old.stuff.colour);
                assert_eq!(alike(patch.stuff.colour, new.stuff.colour), same_dye, "{name}");
            }
            assert_eq!(new.hair, old.hair);
        }
    }

    #[test]
    fn a_toy_nobody_drew_is_refused_and_an_unknown_outfit_is_bare() {
        assert!(Order::default().filled().is_none());
        let bare = Order { toy: "knitted".into(), outfit: "bare".into(), ..Order::default() };
        assert_eq!(bare.filled().unwrap().1, Outfit::default());
    }
}
