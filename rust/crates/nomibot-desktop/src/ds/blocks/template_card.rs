use gpui::{div, prelude::*, px, Div, FontWeight, SharedString, Stateful};

use crate::ds::blocks::mascot::nv_mascot;
use crate::ds::primitives::badge::{nv_badge, NvBadgeTone};
use crate::ds::tokens::{CrewId, NomiTokens, R_LG, TEXT_CONTROL, TEXT_META};

pub fn nv_template_card(
    id: impl Into<SharedString>,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    category: impl Into<SharedString>,
    crew: CrewId,
    t: &NomiTokens,
) -> Stateful<Div> {
    let preview_bg = if t.dark { t.surface_2 } else { t.rail };

    div()
        .id(id.into())
        .flex_1()
        .min_w(px(200.0))
        .rounded(px(R_LG))
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .hover(|s| s.border_color(t.border_strong).bg(t.surface_hover))
        .cursor_pointer()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .h(px(116.0))
                .bg(preview_bg)
                .border_b_1()
                .border_color(t.border)
                .p(px(14.0))
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(t.border_strong))
                                .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(t.border_strong))
                                .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(t.border_strong)),
                        )
                        .child(nv_mascot(crew, 24.0)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(gpui::relative(0.68))
                                .h(px(8.0))
                                .rounded_full()
                                .bg(t.border_strong),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .w(gpui::relative(0.45))
                                        .h(px(26.0))
                                        .rounded(px(6.0))
                                        .bg(t.surface)
                                        .border_1()
                                        .border_color(t.border),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .h(px(26.0))
                                        .rounded(px(6.0))
                                        .bg(crew.color())
                                        .opacity(0.28),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .p(px(12.0))
                .flex()
                .items_end()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(TEXT_CONTROL))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text)
                                .truncate()
                                .child(title.into()),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_META))
                                .text_color(t.text_3)
                                .truncate()
                                .child(subtitle.into()),
                        ),
                )
                .child(nv_badge(category, NvBadgeTone::Neutral, false, t)),
        )
}
