use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    Declaration,
    fixed,
};

use crate::modules::Category;
use crate::ui::{sizing::*, theme, ImageAsset, Layout, UiState};

static ICONS: [ImageAsset; 6] = [
    ImageAsset { id: 1 },
    ImageAsset { id: 2 },
    ImageAsset { id: 3 },
    ImageAsset { id: 4 },
    ImageAsset { id: 5 },
    ImageAsset { id: 6 },
];

pub fn category_sidebar<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    height: f32,
) {
    let s        = state.scales;
    let w        = s.f(ScaleType::X, 32.0);
    let icon_sz  = s.f(ScaleType::Square, 20.0);
    let clicked  = state.mouse_clicked();

    let mut sidebar = Declaration::new();
    sidebar
        .id(clay.id("CategorySidebar"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(w))
        .height(fixed!(height))
        .padding(s.pad(PAD_XS, PAD_XS, PAD_MD, PAD_MD))
        .child_gap(s.u(ScaleType::Y, GAP_MD))
        .child_alignment(Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Top))
        .end();

    let mut new_cat = state.sel_cat;

    clay.with(&sidebar, |clay| {
        for (idx, cat) in Category::ALL.iter().enumerate() {
            let sel     = state.sel_cat == *cat;
            let id      = clay.id_index("CategoryIcon", idx as u32);
            let hovered = clay.pointer_over(id);

            if hovered && clicked {
                new_cat = *cat;
            }

            let tint = if sel {
                theme::ICON_ACTIVE
            } else if hovered {
                theme::ICON_HOVER
            } else {
                theme::ICON_INACTIVE
            };

            let mut icon = Declaration::new();
            icon.id(id)
                .layout()
                .width(fixed!(icon_sz))
                .height(fixed!(icon_sz))
                .end()
                .image()
                .data(&ICONS[idx])
                .end()
                .background_color(tint);

            clay.with(&icon, |_| {});
        }
    });

    state.sel_cat = new_cat;
}
