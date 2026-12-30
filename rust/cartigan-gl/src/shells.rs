//! The meshes of cartridges and cards. Each kind has one for the large ones, and one with less
//! relief for the many small ones on a shelf.

use std::cell::OnceCell;

use cartigan_ui::media::Die;
use cartigan_ui::paint::Fold;
use glow::HasContext;

use crate::replicas::read;
use crate::uploads::Echo;

const KINDS: usize = Die::ALL.len() - 1;

fn file(die: Die) -> Option<&'static [u8]> {
    Some(match die {
        Die::Standard => include_bytes!("../replicas/shell-standard.png"),
        Die::App => include_bytes!("../replicas/shell-app.png"),
        Die::Pocket => include_bytes!("../replicas/shell-pocket.png"),
        Die::Advance => include_bytes!("../replicas/shell-advance.png"),
        Die::Ds => include_bytes!("../replicas/shell-ds.png"),
        Die::Tab => include_bytes!("../replicas/shell-tab.png"),
        Die::Switch => include_bytes!("../replicas/shell-switch.png"),
        Die::Tower => include_bytes!("../replicas/shell-tower.png"),
        Die::Super => include_bytes!("../replicas/shell-super.png"),
        Die::Arch => include_bytes!("../replicas/shell-arch.png"),
        Die::Mega => include_bytes!("../replicas/shell-mega.png"),
        Die::Card => include_bytes!("../replicas/shell-card.png"),
        Die::Lip => include_bytes!("../replicas/shell-lip.png"),
        Die::Block => include_bytes!("../replicas/shell-block.png"),
        Die::Gear => include_bytes!("../replicas/shell-gear.png"),
        Die::Bar => include_bytes!("../replicas/shell-bar.png"),
        Die::Disc => return None,
    })
}

fn folder(fold: Fold) -> &'static [u8] {
    match fold {
        Fold::Tray => include_bytes!("../replicas/fold-tray.png"),
        Fold::Front => include_bytes!("../replicas/fold-front.png"),
    }
}

struct Mesh {
    vao: glow::VertexArray,
    /// Where the triangles of the fine and of the coarse one begin, and how many there are.
    parts: [(i32, i32); 2],
    echo: Option<Echo>,
}

/// They are read when they first show, and then stay.
#[derive(Default)]
pub(crate) struct Shells {
    meshes: [OnceCell<Option<Mesh>>; KINDS],
    folds: [OnceCell<Option<Mesh>>; 2],
}

impl Shells {
    /// Binds the mesh for a kind, and returns where its triangles begin and how many there are.
    ///
    /// # Safety
    /// The context must be current on this thread, and always the same.
    pub unsafe fn bind(&self, gl: &glow::Context, die: Die, small: bool) -> Option<(i32, i32)> {
        let slot = self.meshes.get(die as usize)?;
        let mesh = slot.get_or_init(|| unsafe { Mesh::new(gl, file(die)?) }).as_ref()?;
        unsafe { gl.bind_vertex_array(Some(mesh.vao)) };
        Some(mesh.parts[usize::from(small)])
    }

    /// The same for a part of a folder.
    ///
    /// # Safety
    /// As for [`Shells::bind`].
    pub unsafe fn bind_fold(
        &self,
        gl: &glow::Context,
        fold: Fold,
        small: bool,
    ) -> Option<(i32, i32)> {
        let slot = &self.folds[fold as usize];
        let mesh = slot.get_or_init(|| unsafe { Mesh::new(gl, folder(fold)) }).as_ref()?;
        unsafe { gl.bind_vertex_array(Some(mesh.vao)) };
        Some(mesh.parts[usize::from(small)])
    }

    /// Called after each frame. They stay until the app ends, so one that a driver lost would be
    /// missing for as long. Returns whether there is still something to do.
    ///
    /// # Safety
    /// As for [`Self::bind`].
    pub unsafe fn after(&mut self, gl: &glow::Context) -> bool {
        let all = self.meshes.iter_mut().chain(&mut self.folds);
        let meshes = all.filter_map(|mesh| mesh.get_mut()?.as_mut());
        let mut more = false;
        for mesh in meshes {
            more |= unsafe { Echo::again(&mut mesh.echo, gl) };
        }
        more
    }
}

impl Mesh {
    unsafe fn new(gl: &glow::Context, file: &[u8]) -> Option<Self> {
        let shape = read(file)?;
        let [fine, coarse] = shape.look.parts[..] else { return None };
        unsafe {
            let triangles = crate::bytes(&shape.triangles).to_vec();
            let echo = Echo::new(gl, shape.corners, triangles).ok()?;
            crate::replicas::corners(gl);
            // The rest says where each one is, as for every other body.
            for index in 3..16 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_divisor(index, 1);
            }
            let parts = [fine, coarse].map(|(from, to)| (from, to - from));
            Some(Self { vao: echo.vao, parts, echo: Some(echo) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shell_can_be_read_and_the_small_ones_are_cheap() {
        for die in &Die::ALL[..KINDS] {
            assert_eq!(Die::ALL[*die as usize], *die);
            let shape = read(file(*die).expect("a file")).expect("a mesh");
            let [fine, coarse] = shape.look.parts[..] else { panic!("{die:?}") };
            let [fine, coarse] = [fine, coarse].map(|(from, to)| (to - from) / 3);
            assert!(fine < 14_000 && coarse < 2_800, "{die:?}: {fine}, {coarse}");
        }
        assert!(file(Die::Disc).is_none());
    }

    #[test]
    fn the_shader_knows_every_front() {
        use cartigan_ui::paint::Finish::{
            Apps, Arrows, Cloth, Dots, Hearts, Night, Party, Toys, Tunes, Waves,
        };
        let shader = include_str!("../replicas/fold.frag");
        for finish in [Toys, Hearts, Tunes, Apps, Cloth, Waves, Arrows, Party, Night, Dots] {
            let line = format!("{} = {}", format!("{finish:?}").to_uppercase(), finish as u8);
            assert!(shader.contains(&line), "{line}");
        }
    }

    #[test]
    fn a_small_folder_is_as_cheap_as_before() {
        let mut all = [0, 0];
        for fold in [Fold::Tray, Fold::Front] {
            let shape = read(folder(fold)).expect("a mesh");
            let [fine, coarse] = shape.look.parts[..] else { panic!("{fold:?}") };
            for (sum, (from, to)) in all.iter_mut().zip([fine, coarse]) {
                *sum += (to - from) / 3;
            }
        }
        // It was three slabs, and there can be dozens of folders on a screen.
        let mesh = crate::solid::mesh();
        let slabs = 3 * (mesh.from[3] - mesh.from[2]) / 3;
        assert!(all[0] < 22_000 && (all[1] as usize) < slabs, "{all:?}, {slabs}");
    }
}
