//! The entry control in HUD_SingleRace. The enclosing ring is shared with infractions.
//! See docs/specs/world-markers.md section 4.

use blackbox_feng::{ObjectRef, PackageId, Runtime, fe_hash_upper};

const UP: u32 = 0x0A72_9B1B;
const APPEAR: u32 = 0x5079_C8F8;
const LEAVE: u32 = 0x0331_13AC;

pub(super) struct Binding {
    icon: Option<ObjectRef>,
    up: Option<ObjectRef>,
    ring: Option<ObjectRef>,
    infraction: Option<ObjectRef>,
    active: Option<u32>,
}

impl Binding {
    pub fn new(rt: &Runtime, package: PackageId) -> Self {
        let find = |name| rt.find(package, fe_hash_upper(name));
        Self {
            icon: find("EventIcon"),
            up: rt.find(package, UP),
            ring: find("Engage_Mechanic"),
            infraction: find(super::infractions::ICON),
            active: None,
        }
    }

    pub fn apply(&mut self, rt: &mut Runtime, texture: Option<u32>) {
        if self.active == texture {
            return;
        }
        let was_up = self.active.is_some();
        self.active = texture;
        let Some(icon) = self.icon else { return };
        if let Some(texture) = texture {
            rt.set_texture(icon, texture);
            if was_up {
                return;
            }
        }
        let script = if texture.is_some() { APPEAR } else { LEAVE };
        rt.run_script(icon, script);
        if let Some(button) = self.up {
            rt.run_script(button, script);
        }
        if texture.is_none()
            && self.infraction.is_some_and(|mark| matches!(rt.script_of(mark), Some(APPEAR | 0x0382_6A28)))
        {
            return;
        }
        if let Some(ring) = self.ring {
            rt.run_script(ring, script);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{HudState, bind::HudBinding};
    use crate::ui::{Catalog, UiAssets};

    #[test]
    #[ignore = "requires installed HUD and textures"]
    fn installed_zone_badge_pulses_changes_texture_and_leaves() {
        let dir = game_install::GameDir::open(std::env::var_os("NFSMW_GAME_DIR").unwrap()).unwrap();
        let catalog = Catalog::load(&dir, &["GLOBAL/InGameB.bun", "GLOBAL/INGAMEC.BUN"]);
        let assets = UiAssets::load(&dir).unwrap();
        let mut rt = crate::ui::runtime();
        let id = rt.load(catalog.find("HUD_SingleRace.fng").unwrap().clone());
        let mut binding = HudBinding::new(&mut rt, id);
        let icon = rt.find(id, fe_hash_upper("EventIcon")).unwrap();
        let up = rt.find(id, UP).unwrap();
        let mut state = HudState::default();
        for texture in [None, Some(0x0ed3_9f69), Some(0x0cf0_7089), Some(0x4eae_e18b), Some(0xe963_8d3e), None] {
            state.context.engage_texture = texture;
            for _ in 0..40 {
                binding.apply(&mut rt, &state);
                rt.update(1.0 / 60.0);
                binding.finish_frame(&mut rt, &state);
            }
            let tree = rt.tree(id);
            let visible =
                |hash| tree.nodes.iter().any(|node| node.name_hash == hash && node.visible && node.world_colour[3] > 0);
            assert_eq!(visible(fe_hash_upper("EventIcon")), texture.is_some(), "{texture:?}");
            assert_eq!(visible(UP), texture.is_some(), "ring for {texture:?}");
            if let Some(texture) = texture {
                assert!(assets.texture(texture).is_some(), "missing {texture:#x}");
                assert_eq!(rt.object(icon).unwrap().texture, Some(texture));
                assert_eq!(rt.script_of(up), Some(0x0382_6a28));
            }
        }
    }
}
