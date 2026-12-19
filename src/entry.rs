// The SDK supplies renderer code through the shared game host.
extern crate horizon_mod_host as _;
#[path = "lib.rs"]
mod spatial;
use mod_api::__private::native::{BuiltMod, NativeMod};
pub use spatial::math;

fn begin([w, h]: [f32; 2]) -> bool {
    let cursor = math::runtime()
        .lock()
        .map(|rt| rt.raw_cursor)
        .unwrap_or((w * 0.5, h * 0.5));
    let cursor = if cursor == (0., 0.) {
        (w * 0.5, h * 0.5)
    } else {
        cursor
    };
    spatial::on_hud_head(true, w, h, cursor);
    spatial::active_plane().is_some()
}
fn pick(x: f32, y: f32) -> (f32, f32) {
    spatial::on_cursor_moved(x, y);
    let Some((plane, w, h, ..)) = spatial::active_plane() else {
        return (x, y);
    };
    plane
        .unproject(x, y)
        .filter(|&(x, y)| x >= 0. && x <= w && y >= 0. && y <= h)
        .unwrap_or((-1., -1.))
}
fn draw(data: &mut dyn std::any::Any, start: usize) {
    let Some(batch) = data.downcast_mut::<horizon_client_render::hud::HudBatch>() else {
        return;
    };
    let ::core::option::Option::Some((plane, gui_w, gui_h, subdivide, drop_shadow)) =
        spatial::active_plane()
    else {
        return;
    };

    if start >= batch.vertices.len() {
        return;
    }

    let mut verts: ::std::vec::Vec<spatial::transform::GuiVert> = batch
        .vertices
        .iter()
        .map(|v| spatial::transform::GuiVert {
            pos: v.pos,
            uv: v.uv,
            color: v.color,
            cit_tint: v.cit_tint,
            depth: v.depth,
            glint_uv: v.glint_uv,
            text: v.text,
        })
        .collect();

    let mut tags: ::std::vec::Vec<(::core::ops::Range<u32>, spatial::transform::BlendTag)> = batch
        .blends
        .iter()
        .map(|(range, blend)| {
            let tag = match blend {
                horizon_client_render::hud::Blend::Depth(sc) => {
                    spatial::transform::BlendTag::Depth(*sc)
                }
                horizon_client_render::hud::Blend::DepthGlint(sc) => {
                    spatial::transform::BlendTag::DepthGlint(*sc)
                }
                _ => spatial::transform::BlendTag::Other,
            };
            (range.clone(), tag)
        })
        .collect();

    spatial::transform::transform_screen_range(
        &mut verts,
        &mut tags,
        start,
        gui_w,
        gui_h,
        batch.scale,
        &plane,
        subdivide,
        drop_shadow,
    );

    batch.vertices = verts
        .into_iter()
        .map(|v| horizon_client_render::hud::HudVertex {
            pos: v.pos,
            uv: v.uv,
            color: v.color,
            cit_tint: v.cit_tint,
            depth: v.depth,
            glint_uv: v.glint_uv,
            text: v.text,
        })
        .collect();

    for ((range, blend), (new_range, tag)) in batch.blends.iter_mut().zip(tags.into_iter()) {
        *range = new_range;
        match (blend, tag) {
            (
                horizon_client_render::hud::Blend::Depth(sc),
                spatial::transform::BlendTag::Depth(new_sc),
            ) => *sc = new_sc,
            (
                horizon_client_render::hud::Blend::DepthGlint(sc),
                spatial::transform::BlendTag::DepthGlint(new_sc),
            ) => *sc = new_sc,
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn horizon_native_build() -> *const std::ffi::c_char {
    concat!(env!("NATIVE_ID"), "\0").as_ptr().cast()
}
#[unsafe(no_mangle)]
pub fn horizon_native_mod_v1() -> &'static NativeMod {
    static MOD: std::sync::OnceLock<NativeMod> = std::sync::OnceLock::new();
    MOD.get_or_init(|| {
        let mut m = NativeMod::new(
            || vec![mod_api::ModEntry::new("spatial_gui", spatial::hooks())],
            Vec::new,
            &[BuiltMod {
                id: "spatial_gui",
                version: env!("CARGO_PKG_VERSION"),
                side: mod_api::Side::Client,
            }],
            Vec::new,
        );
        m.inventory_panel = Some(mod_api::__private::native::Panel { begin, pick, draw });
        m
    })
}
