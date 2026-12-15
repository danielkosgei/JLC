//! The root view of the main window.

use gpui::{prelude::*, *};

use crate::{
    APP_NAME,
    player::PlayerView,
    theme::ActiveTheme,
    window_frame::{client_side_decorations, set_native_border_color},
};

const DEFAULT_WINDOW_SIZE: Size<Pixels> = size(px(1280.), px(800.));
/// Same minimum as Zed, so the titlebar controls never overlap.
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(360.), px(240.));

pub struct Workspace {
    player: Entity<PlayerView>,
}

impl Workspace {
    /// Opens the main window. Windows open asynchronously in GPUI, so this returns
    /// a task that resolves to the window handle once it exists.
    pub fn open_window(cx: &mut App) -> Task<Result<WindowHandle<Self>>> {
        cx.open_window(window_options(cx), |window, cx| {
            set_native_border_color(window, cx);
            crate::theme::follow_system(window);
            crate::topmost::set(window, crate::prefs::keep_above());
            window.on_window_should_close(cx, |window, _| {
                if crate::prefs::remember_window()
                    && let WindowBounds::Windowed(bounds) = window.window_bounds()
                {
                    crate::prefs::save_window_bounds(crate::prefs::SavedBounds {
                        x: f32::from(bounds.origin.x),
                        y: f32::from(bounds.origin.y),
                        width: f32::from(bounds.size.width),
                        height: f32::from(bounds.size.height),
                    });
                }
                true
            });
            let player = cx.new(PlayerView::new);
            // The keyboard shortcuts need the player to have focus from the start.
            window.focus(&player.read(cx).focus_handle(), cx);
            cx.new(|_| Self { player })
        })
    }
}

fn window_options(cx: &App) -> WindowOptions {
    let saved = crate::prefs::remember_window()
        .then(crate::prefs::window_bounds)
        .flatten();
    let bounds = match saved {
        Some(saved) => Bounds::new(
            point(px(saved.x), px(saved.y)),
            size(px(saved.width), px(saved.height)),
        ),
        None => Bounds::centered(None, DEFAULT_WINDOW_SIZE, cx),
    };
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some(APP_NAME.into()),
            // Hides the native caption; the player draws its own top bar.
            appears_transparent: true,
            traffic_light_position: None,
        }),
        // Linux only; Windows and macOS ignore this.
        window_decorations: Some(window_decorations()),
        app_id: Some(env!("CARGO_PKG_NAME").to_string()),
        window_min_size: Some(MIN_WINDOW_SIZE),
        ..Default::default()
    }
}

/// Prefer the desktop's own frame (KDE, wlroots, X11 window managers).
/// Compositors without xdg-decoration support, like GNOME, fall back to
/// client-side, which `client_side_decorations` handles.
/// Set `JLC_WINDOW_DECORATIONS=client` to force our own frame, the
/// counterpart of Zed's `ZED_WINDOW_DECORATIONS`.
fn window_decorations() -> WindowDecorations {
    match std::env::var(concat!(env!("APP_NAME"), "_WINDOW_DECORATIONS")).as_deref() {
        Ok("client") => WindowDecorations::Client,
        _ => WindowDecorations::Server,
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        // Text sizes are in rems, and `text_sm` is 0.875 rem, so this makes the small
        // text the configured font size.
        window.set_rem_size(px(theme.typography.font_size / 0.875));

        let content = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.background)
            .text_color(theme.fg_primary)
            .when(!theme.font.family.is_empty(), |content| {
                content.font_family(theme.font.family.clone())
            })
            // Windows drags the window from this strip over the title bar, as in the
            // template. It is painted first, so the player's controls sit above it and
            // block it: they click, and everything else in the bar drags.
            .when(cfg!(target_os = "windows"), |content| {
                content.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(theme.sizes.title_bar_height))
                        .window_control_area(WindowControlArea::Drag),
                )
            })
            .child(self.player.clone());

        client_side_decorations(content, window, cx)
    }
}
