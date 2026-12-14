use gpui_kit::{
    Context, ParentElement, Render, Styled, Window,
    base::v_flex,
    component::{ActiveTheme, button::Button},
    div,
};

pub struct StartupErrorView {
    message: String,
}

impl StartupErrorView {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Render for StartupErrorView {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let danger = cx.theme().danger;

        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .p_8()
            .child(div().text_xl().child("应用启动失败"))
            .child(
                div()
                    .text_sm()
                    .text_color(danger)
                    .child(self.message.clone()),
            )
            .child(
                Button::new("startup-error-quit")
                    .label("退出")
                    .on_click(|_, _, cx| cx.quit()),
            )
    }
}
