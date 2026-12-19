use gpui::{div, prelude::*, px, relative, AnyElement, Div, FontWeight, SharedString};

use crate::ds::blocks::mascot::nv_mascot;
use crate::ds::tokens::{CrewId, NomiTokens, R_MD, R_XL, TEXT_BODY, TEXT_CONTROL, TEXT_META};

pub fn nv_user_turn(
    text: impl Into<SharedString>,
    time: Option<SharedString>,
    t: &NomiTokens,
) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(4.0))
        .child(
            div()
                .max_w(px(560.0))
                .px(px(15.0))
                .py(px(10.0))
                .rounded(px(R_XL - 2.0))
                .rounded_br(px(4.0))
                .bg(t.surface_2)
                .border_1()
                .border_color(t.border)
                .text_size(px(TEXT_BODY))
                .line_height(relative(1.5))
                .text_color(t.text)
                .child(text.into()),
        )
        .when_some(time, |d, ts| {
            d.child(
                div()
                    .pr(px(4.0))
                    .text_size(px(11.0))
                    .text_color(t.text_3)
                    .child(ts),
            )
        })
}

pub fn nv_crew_turn(
    crew: CrewId,
    speaker: impl Into<SharedString>,
    role: Option<&'static str>,
    elapsed: Option<SharedString>,
    body_elements: Vec<AnyElement>,
    actions: Option<AnyElement>,
    t: &NomiTokens,
) -> Div {
    let mut col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(TEXT_CONTROL))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child(speaker.into()),
                )
                .when_some(role, |d, r| {
                    d.child(
                        div()
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(px(5.0))
                            .bg(t.surface_2)
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_3)
                            .child(r),
                    )
                })
                .when_some(elapsed, |d, el| {
                    d.child(
                        div()
                            .text_size(px(TEXT_META))
                            .text_color(t.text_3)
                            .child(el),
                    )
                }),
        );

    for el in body_elements {
        col = col.child(el);
    }

    if let Some(act) = actions {
        col = col.child(div().pt(px(2.0)).flex().items_center().gap(px(4.0)).child(act));
    }

    div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(12.0))
        .child(
            div()
                .pt(px(2.0))
                .flex_shrink_0()
                .rounded(px(R_MD))
                .child(nv_mascot(crew, 22.0)),
        )
        .child(col)
}
