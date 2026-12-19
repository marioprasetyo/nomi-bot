use gpui::{div, prelude::*, px, relative, Div, FontWeight, SharedString};
use gpui_component::{Icon, IconName};

use crate::ds::primitives::badge::{nv_badge, NvBadgeTone};
use crate::ds::primitives::card::{nv_card, NvCardElevation, NvCardPadding};
use crate::ds::tokens::{NomiTokens, TEXT_META};

pub fn nv_code_diff_card(
    title: impl Into<SharedString>,
    output: Option<String>,
    is_error: bool,
    t: &NomiTokens,
) -> Div {
    let mut card = nv_card(NvCardElevation::Flat, NvCardPadding::None, t)
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .py(px(8.0))
                .bg(t.rail)
                .border_b_1()
                .border_color(t.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .min_w_0()
                        .child(
                            Icon::new(IconName::SquareTerminal)
                                .size(px(13.0))
                                .text_color(t.text_3),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_META))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_2)
                                .truncate()
                                .child(title.into()),
                        ),
                )
                .child(if is_error {
                    nv_badge("Needs attention", NvBadgeTone::Danger, true, t)
                } else {
                    nv_badge("Done", NvBadgeTone::Accent, true, t)
                }),
        );

    if let Some(out) = output.filter(|s| !s.trim().is_empty()) {
        card = card.child(
            div()
                .p(px(12.0))
                .text_size(px(TEXT_META))
                .line_height(relative(1.45))
                .text_color(t.text_2)
                .child(out),
        );
    }
    card
}
