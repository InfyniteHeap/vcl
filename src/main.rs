#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{
    AppContext, Context, IntoElement, Render, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowOptions, div,
};
use gpui_platform::application;

struct MainWindow {}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn main() {
    application().run(|cx| {
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Voxel Craft Launcher".into()),
                    ..Default::default()
                }),
                window_background: WindowBackgroundAppearance::MicaBackdrop,
                ..Default::default()
            },
            |_, cx| cx.new(|_| MainWindow {}),
        )
        .detach();
    });
}
