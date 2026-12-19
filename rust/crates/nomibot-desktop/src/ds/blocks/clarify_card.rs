use gpui::{div, prelude::*, px, AnyElement, Div, FontWeight, SharedString};

use crate::ds::blocks::mascot::nv_mascot;
use crate::ds::primitives::badge::{nv_badge, NvBadgeTone};
use crate::ds::primitives::card::{nv_card, NvCardElevation, NvCardPadding};
use crate::ds::tokens::{CrewId, NomiTokens, TEXT_META, TEXT_TITLE};

pub fn nv_clarify_card(
    crew: CrewId,
    question: impl Into<SharedString>,
    detail: Option<SharedString>,
    answered: bool,
    options_row: AnyElement,
    t: &NomiTokens,
) -> Div {
    nv_card(NvCardElevation::Flat, NvCardPadding::None, t)
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .min_w_0()
                                .child(nv_mascot(crew, 24.0))
                                .child(
                                    div()
                                        .text_size(px(TEXT_TITLE))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.text)
                                        .child(question.into()),
                                ),
                        )
                        .child(if answered {
                            nv_badge("Answered", NvBadgeTone::Accent, true, t)
                        } else {
                            nv_badge("Needs input", NvBadgeTone::Warn, true, t)
                        }),
                )
                .when_some(detail, |d, det| {
                    d.child(
                        div()
                            .text_size(px(TEXT_META))
                            .text_color(t.text_3)
                            .child(det),
                    )
                })
                .child(options_row),
        )
}
