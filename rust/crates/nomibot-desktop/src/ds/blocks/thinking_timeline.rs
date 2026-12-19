use gpui::{div, prelude::*, px, relative, Div, FontWeight, SharedString};
use gpui_component::{Icon, IconName};

use crate::ds::tokens::{NomiTokens, R_PILL, TEXT_META};

pub struct ThinkingStepView {
    pub tool: String,
    pub target: Option<String>,
    pub detail: Option<String>,
    pub is_done: bool,
    pub is_error: bool,
}

pub fn nv_thinking_timeline(
    id: impl Into<SharedString>,
    summary: impl Into<SharedString>,
    steps: &[ThinkingStepView],
    open: bool,
    working: bool,
    t: &NomiTokens,
) -> (gpui::Stateful<Div>, Option<Div>) {
    let trigger = div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(2.0))
        .cursor_pointer()
        .child(
            div()
                .text_size(px(TEXT_META))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if working { t.accent_text } else { t.text_2 })
                .child(summary.into()),
        )
        .when(!steps.is_empty(), |d| {
            d.child(
                div()
                    .text_size(px(TEXT_META))
                    .text_color(t.text_3)
                    .child(format!(
                        "· {} {}",
                        steps.len(),
                        if steps.len() == 1 { "step" } else { "steps" }
                    )),
            )
        })
        .child(
            Icon::new(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size(px(13.0))
            .text_color(t.text_3),
        );

    let panel = if open {
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .pl(px(4.0))
            .pt(px(4.0));

        for step in steps {
            list = list.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(16.0))
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .pt(px(4.0))
                            .child(
                                div()
                                    .w(px(6.0))
                                    .h(px(6.0))
                                    .rounded(px(R_PILL))
                                    .bg(if step.is_error {
                                        t.danger
                                    } else if step.is_done {
                                        t.accent
                                    } else {
                                        t.text_3
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(px(TEXT_META))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text)
                                            .child(step.tool.clone()),
                                    )
                                    .when_some(step.target.clone(), |d, tgt| {
                                        d.child(
                                            div()
                                                .text_size(px(TEXT_META))
                                                .text_color(t.text_3)
                                                .truncate()
                                                .child(tgt),
                                        )
                                    }),
                            )
                            .when_some(step.detail.clone(), |d, det| {
                                d.child(
                                    div()
                                        .text_size(px(TEXT_META))
                                        .line_height(relative(1.45))
                                        .text_color(t.text_3)
                                        .child(det),
                                )
                            }),
                    ),
            );
        }

        if !working {
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(16.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(IconName::Check)
                                    .size(px(12.0))
                                    .text_color(t.accent_text),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_META))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.accent_text)
                            .child("Finished"),
                    ),
            );
        }
        Some(list)
    } else {
        None
    };

    (trigger, panel)
}
