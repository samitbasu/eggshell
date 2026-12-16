//! The eggshell examples as a library. Each example's `main` under
//! `examples/` is a thin wrapper over what is here, and the tests and the
//! documentation site embed the same views.

pub mod common;
pub mod counter;
pub mod hello;
pub mod menu;

/// This crate has no `taffy` dependency, so these build only if eggshell's
/// public signatures name taffy through eggshell's own re-exports.
#[cfg(test)]
mod without_taffy {
    use eggshell_ui::layout::Size;
    use eggshell_ui::prelude::*;
    use eggshell_ui::theme::{Palette, Shadcn, ShadcnStyle};
    use eggshell_ui::{LayoutState, SharedLook};

    #[derive(Default)]
    struct App {
        drawn: Option<egui::Vec2>,
    }

    fn view(b: &mut Builder<'_, '_, App>) {
        b.div(tw().flex().items_start(), |b| {
            b.custom("dial", tw())
                .measure(|_| Size {
                    width: 120.0,
                    height: 30.0,
                })
                .ui(|app, ui| app.drawn = Some(ui.max_rect().size()));
        });
    }

    #[test]
    fn a_custom_measure_sizes_its_node() {
        let look = SharedLook::new(Shadcn::themed(ShadcnStyle::Vega, Palette::new()));
        let mut layout = LayoutState::new(&look);
        let mut app = App::default();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            layout
                .build(ui.ctx(), |b| view(b))
                .layout(ui.max_rect())
                .draw(&mut app, ui);
        })
        .drop_without_applying_deltas();
        assert_eq!(app.drawn, Some(egui::vec2(120.0, 30.0)));
    }
}
