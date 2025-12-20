use clay_layout::{Declaration, fixed, grow, layout::{LayoutDirection, Padding}, math::Vector2, text::TextConfig};

use super::{Layout, UiState, theme};

pub fn main_page<'a>(clay: &mut Layout<'a>, state: &'a UiState) {
    let mut root = Declaration::new();
    root.id(clay.id("OuterContainer"))
        .layout()
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(16))
            .child_gap(16)
            .end()
        .background_color(theme::ROOT_BG);

    clay.with(&root, |clay| {
        sidebar(clay, state);
        main_content(clay);
    });
}

fn sidebar<'a>(clay: &mut Layout<'a>, state: &'a UiState) {
    let mut sidebar = Declaration::new();
    sidebar.id(clay.id("SideBar"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(fixed!(300.0))
            .height(grow!())
            .padding(Padding::all(16))
            .child_gap(16)
            .end()
        .background_color(theme::PANEL_BG);

    clay.with(&sidebar, |clay| {
        profile_block(clay, state);
        sidebar_scroll(clay);
    });
}

fn profile_block<'a>(clay: &mut Layout<'a>, state: &'a UiState) {
    let mut profile = Declaration::new();
    profile.id(clay.id("ProfilePictureOuter"))
        .layout()
            .width(grow!())
            .padding(Padding::all(16))
            .child_gap(16)
            .end()
        .background_color(theme::ACCENT);

    clay.with(&profile, |clay| {
        let mut avatar = Declaration::new();
        avatar.id(clay.id("ProfilePicture"))
            .layout()
                .width(fixed!(60.0))
                .height(fixed!(60.0))
                .end()
            .background_color(theme::NEUTRAL)
            .corner_radius()
                .all(8.0)
                .end()
            .image()
                .data(&state.images.profile)
                .end();
        clay.with(&avatar, |_| {});

        let mut title = Declaration::new();
        title.id(clay.id("TitleText"))
            .layout()
                .width(grow!())
                .height(fixed!(24.0))
                .end()
            .background_color((255, 255, 255).into());
        clay.with(&title, |clay| {
            let mut text_cfg = TextConfig::new();
            text_cfg
                .font_id(0)
                .font_size(16)
                .line_height(20)
                .color(theme::ACCENT);
            clay.text("Profile", text_cfg.end());
        });
    });
}

fn sidebar_scroll<'a>(clay: &mut Layout<'a>) {
    let mut scroll = Declaration::new();
    scroll.id(clay.id("ScrollContainer"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .end()
        .clip(false, true, Vector2::new(0.0, clay.scroll_offset().y));

    clay.with(&scroll, |clay| {
        for i in 0..20 {
            let mut item = Declaration::new();
            item.id(clay.id(&format!("SidebarItem{}", i)))
                .layout()
                    .width(grow!())
                    .height(fixed!(50.0))
                    .end()
                .background_color(theme::ITEM_BG);
            clay.with(&item, |_| {});
        }
    });
}

fn main_content<'a>(clay: &mut Layout<'a>) {
    let mut content = Declaration::new();
    content.id(clay.id("MainContent"))
        .layout()
            .width(grow!())
            .height(grow!())
            .end()
        .background_color(theme::PANEL_BG);

    clay.with(&content, |_| {});
}
