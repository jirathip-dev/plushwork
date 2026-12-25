use engine_app::Gpu;
use plush_pose::BodyShape;
use plush_sewn::toy::Stride;
use plush_sewn::{Baking, Fabrics, Pattern, Sewn, SewnMesh, Toy};

use crate::stock::Order;

/// How big one finished toy is, for the page to print.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    pub near: usize,
    pub far: usize,
    pub fibres: usize,
    pub joints: usize,
}

pub struct Worn {
    pub sewn: Sewn,
    pub toy: Toy,
    pub shape: BodyShape,
    pub stride: Stride,
    pub cost: Cost,
}

struct Job {
    pattern: Pattern,
    baking: Baking,
}

/// Sews one toy at a time, a step a frame, and keeps the last one until the next is ready.
#[derive(Default)]
pub struct Tailor {
    fabrics: Fabrics,
    job: Option<Job>,
    pub worn: Option<Worn>,
}

fn counted(sewn: &Sewn) -> Cost {
    let triangles = |near| sewn.meshes(near).iter().map(SewnMesh::triangles).sum();
    let coats = sewn.meshes(true).iter().filter_map(|mesh| mesh.coat.as_ref());
    let pose = plushspec::PlushRigPose::default();
    Cost {
        near: triangles(true),
        far: triangles(false),
        fibres: coats.map(|(_, roots)| roots.len()).sum(),
        joints: sewn.far_palette(&pose, &plush_pose::Look::default()).len(),
    }
}

impl Tailor {
    pub fn take(&mut self, order: &Order) {
        if let Some((pattern, outfit)) = order.filled() {
            let baking = Baking::new(&pattern, &outfit);
            self.job = Some(Job { pattern, baking });
        }
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Takes one step. True when that finished a toy, which is then the one worn.
    pub fn stitch(&mut self, gpu: &mut Gpu) -> bool {
        let Some(mut job) = self.job.take() else {
            return false;
        };
        if job.baking.step() {
            self.job = Some(job);
            return false;
        }
        let sewn = job.baking.finish();
        let new = Worn {
            toy: sewn.upload(&mut gpu.device, &mut self.fabrics),
            shape: job.pattern.shape(),
            stride: Stride::of(&job.pattern),
            cost: counted(&sewn),
            sewn,
        };
        if let Some(old) = self.worn.replace(new) {
            old.toy.free(&mut gpu.device);
        }
        true
    }
}
