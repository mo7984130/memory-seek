use gpui_kit::{
    App, AppContext, ReadGlobal, WindowOptions,
    component::{Theme, TitleBar},
};
use std::borrow::Cow;
use tracing::error;

use crate::{
    assets::AppAssets,
    error::AppResult,
    libs::{client::Client, error_enter::ErrorCenter},
    root::Root,
    state::{router::NavState, session::SessionState},
    view::StartupErrorView,
};

mod assets;
mod component;
mod config;
pub mod error;
mod ext;
mod libs;
mod root;
mod state;
mod util;
mod view;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    libs::log::init();

    gpui_kit::application()
        .with_assets(AppAssets::default())
        .run(move |cx| match init(cx) {
            Ok(()) => {
                let options = WindowOptions {
                    ..TitleBar::window_options()
                };
                gpui_kit::open_window(options, cx, move |window, cx| {
                    ErrorCenter::flush(window, cx);
                    NavState::init(window, cx);

                    let root = Root::new(window, cx).unwrap();
                    cx.new(|_cx| root)
                })
                .detach();
            }
            Err(e) => {
                error!("App启动失败: {e}");

                let msg = e.to_string();
                let options = WindowOptions {
                    titlebar: Some(gpui_kit::TitlebarOptions {
                        title: Some("启动失败".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                };

                let task = gpui_kit::open_window(options, cx, move |_, cx| {
                    cx.new(|_| StartupErrorView::new(msg))
                });

                cx.spawn(async move |cx| {
                    if let Err(err) = task.await {
                        error!("打开启动错误窗口失败: {err}");
                        cx.update(|cx| {
                            cx.quit();
                        });
                    }
                })
                .detach();
            }
        });

    Ok(())
}

fn init(cx: &mut App) -> AppResult<()> {
    // 初始化 gpui_kit
    gpui_kit::init(cx);

    // 初始化字体
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/MapleMono-NF-CN-Regular.ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/MapleMono-NF-CN-Bold.ttf").as_slice()),
        ])
        .unwrap();
    Theme::update(cx, |theme| {
        theme.font_family = "Maple Mono NF CN".into();
    });

    // 初始化libs
    let mut rx = Client::init(cx)?;
    ErrorCenter::init(cx);
    SessionState::init(cx)?;
    let session = SessionState::global(cx).session.clone();

    // 后台任务
    cx.spawn(async move |cx| {
        while rx.recv().await.is_some() {
            session.update(cx, |s, cx| {
                s.reset(cx);
            })
        }
    })
    .detach();

    Ok(())
}
