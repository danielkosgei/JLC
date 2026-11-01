//! The snapshot preview. After a snapshot is taken it opens in its own small
//! window, when "Show a preview after capture" is on.

use std::path::PathBuf;

use gpui::{prelude::*, *};

use crate::theme::{ActiveTheme, Theme};

const PREVIEW_SIZE: Size<Pixels> = size(px(640.), px(360.));

/// Opens a window that shows the snapshot at `path`.
pub fn open(cx: &mut App, path: PathBuf) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            PREVIEW_SIZE,
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some("Snapshot".into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    };
    cx.open_window(options, move |_, cx| cx.new(|_| Preview { path }))
        .expect("failed to open snapshot preview");
}

struct Preview {
    path: PathBuf,
}

impl Render for Preview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: &Theme = cx.theme();
        div().size_full().bg(theme.sidebar_background).child(
            img(self.path.as_path())
                .size_full()
                .object_fit(ObjectFit::Contain),
        )
    }
}
