use gpui::{div, prelude::*, px, Context, FontWeight, IntoElement, SharedString};
use gpui_component::scroll::ScrollableElement;
use gpui_component::IconName;

use crate::ds::blocks::{
    nv_agent_shape, nv_approval_card, nv_clarify_card, nv_code_diff_card, nv_crew_row,
    nv_inbox_row, nv_mascot, nv_plan_card, nv_starter_chip, nv_state_banner, nv_summary_divider,
    nv_thinking_timeline, CrewRowStatus, NvStateKind, ThinkingStepView,
};
use crate::ds::shapes::{AgentShapeName, AgentTone};
use crate::ds::primitives::segmented::{nv_segmented_option, nv_segmented_track};
use crate::ds::primitives::{
    nv_badge, nv_button, nv_card, nv_choice_chip, NvBadgeTone, NvButtonSize, NvButtonVariant,
    NvCardElevation, NvCardPadding,
};
use crate::ds::shells::nv_top_bar;
use crate::ds::tokens::{apply_nomi_theme, CrewId, NomiTokens, R_MD, TEXT_KPI, TEXT_META};
use crate::NomiBotApp;

impl NomiBotApp {
    pub fn render_ds_gallery(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = NomiTokens::for_mode(self.state.dark_mode);

        let topbar = nv_top_bar(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(nv_mascot(CrewId::Nomi, 22.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .child("Nomi Design System v4"),
                )
                .child(nv_badge("GPUI Native", NvBadgeTone::Accent, true, &t))
                .into_any_element(),
            nv_button(
                "ds-theme-toggle",
                if self.state.dark_mode { "Light mode" } else { "Dark mode" },
                NvButtonVariant::Secondary,
                NvButtonSize::Sm,
                Some(if self.state.dark_mode {
                    IconName::Sun
                } else {
                    IconName::Moon
                }),
                None,
                &t,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.state.dark_mode = !this.state.dark_mode;
                apply_nomi_theme(this.state.dark_mode, Some(window), cx);
                cx.notify();
            }))
            .into_any_element(),
            true,
            &t,
        );

        let section = |title: &'static str| {
            div()
                .pt(px(8.0))
                .text_size(px(TEXT_META))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_3)
                .child(title)
        };

        let swatches = [
            ("--nv-bg", t.bg),
            ("--nv-rail", t.rail),
            ("--nv-surface", t.surface),
            ("--nv-surface-2", t.surface_2),
            ("--nv-accent", t.accent),
            ("--nv-warn", t.warn_badge_bg),
            ("--nv-danger", t.danger),
            ("--nv-info", t.info),
            ("--nv-violet", t.violet),
        ];
        let mut swatch_row = div().flex().flex_wrap().gap(px(10.0));
        for (name, color) in swatches {
            swatch_row = swatch_row.child(
                nv_card(NvCardElevation::Flat, NvCardPadding::Sm, &t)
                    .w(px(116.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w_full()
                            .h(px(36.0))
                            .rounded(px(R_MD))
                            .bg(color)
                            .border_1()
                            .border_color(t.border),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_2)
                            .child(name),
                    ),
            );
        }

        let mut mascot_row = div().flex().flex_wrap().gap(px(10.0));
        for crew in CrewId::ALL {
            mascot_row = mascot_row.child(
                nv_card(NvCardElevation::Flat, NvCardPadding::Sm, &t)
                    .w(px(92.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(nv_mascot(*crew, 32.0))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text)
                            .child(crew.display_name()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(t.text_3)
                            .child(crew.role_hint()),
                    ),
            );
        }

        let steps = vec![
            ThinkingStepView {
                tool: "Read".into(),
                target: Some("tokens.css".into()),
                detail: Some("Loaded OKLCH palette and radii.".into()),
                is_done: true,
                is_error: false,
            },
            ThinkingStepView {
                tool: "Rendered".into(),
                target: Some("12 crew mascots".into()),
                detail: None,
                is_done: true,
                is_error: false,
            },
        ];
        let (tl_trig, tl_panel) = nv_thinking_timeline(
            "ds-tl-demo",
            "Worked for 3s",
            &steps,
            true,
            false,
            &t,
        );

        let (inbox_r, inbox_ck) = nv_inbox_row(
            "ds-inbox-ck",
            "Follow up with Roastery Malang",
            "Mentioned in Launch Room yesterday",
            "11:15",
            CrewId::Kala,
            false,
            Some(
                nv_button(
                    "ds-inbox-open",
                    "Open",
                    NvButtonVariant::Ghost,
                    NvButtonSize::Sm,
                    None,
                    Some(IconName::ArrowRight),
                    &t,
                )
                .into_any_element(),
            ),
            &t,
        );

        let mut shapes_grid = div().flex().flex_col().gap(px(8.0));
        for shape in AgentShapeName::ALL {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(76.0))
                        .flex_shrink_0()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_3)
                        .child(shape.label()),
                );
            for tone in AgentTone::ALL {
                row = row.child(nv_agent_shape(*shape, *tone, 32.0, false));
            }
            shapes_grid = shapes_grid.child(row);
        }

        let body = div()
            .w_full()
            .max_w(px(920.0))
            .mx_auto()
            .px(px(32.0))
            .py(px(28.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(TEXT_KPI))
                            .font_weight(FontWeight::BOLD)
                            .text_color(t.text)
                            .child("Component Library"),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(t.text_2)
                            .child("Live tokens, 12 bare vector mascots, primitives, blocks, and shells ported natively to GPUI."),
                    ),
            )
            .child(section("OKLCH TOKENS"))
            .child(swatch_row)
            .child(section("CREW MASCOTS (POLAR SHAPES + GRADIENTS + PILL EYES)"))
            .child(mascot_row)
            .child(section("AGENT SHAPE MATRIX (15 POLAR SHAPES × 8 TONES)"))
            .child(
                nv_card(NvCardElevation::Flat, NvCardPadding::Md, &t)
                    .child(shapes_grid),
            )
            .child(section("PRIMITIVES — BUTTONS, BADGES, CHIPS & SEGMENTED"))
            .child(
                nv_card(NvCardElevation::Flat, NvCardPadding::Md, &t)
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(nv_button("ds-b1", "Ask Nomi", NvButtonVariant::Primary, NvButtonSize::Md, None, Some(IconName::ArrowUp), &t))
                            .child(nv_button("ds-b2", "Secondary", NvButtonVariant::Secondary, NvButtonSize::Md, None, None, &t))
                            .child(nv_button("ds-b3", "Ghost", NvButtonVariant::Ghost, NvButtonSize::Md, None, None, &t))
                            .child(nv_button("ds-b4", "Decline", NvButtonVariant::Danger, NvButtonSize::Md, None, None, &t)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(nv_badge("Neutral", NvBadgeTone::Neutral, false, &t))
                            .child(nv_badge("Ready", NvBadgeTone::Accent, true, &t))
                            .child(nv_badge("Needs you", NvBadgeTone::Warn, true, &t))
                            .child(nv_badge("Error", NvBadgeTone::Danger, true, &t))
                            .child(nv_badge("Thinking", NvBadgeTone::Violet, true, &t)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(nv_choice_chip("ds-c1", "All", Some(3), true, &t))
                            .child(nv_choice_chip("ds-c2", "Crew", Some(1), false, &t))
                            .child(nv_choice_chip("ds-c3", "Plugins", Some(1), false, &t)),
                    )
                    .child(
                        div().w(px(280.0)).child(
                            nv_segmented_track(&t)
                                .child(nv_segmented_option("ds-s1", "Crew", Some(IconName::Bot), true, &t))
                                .child(nv_segmented_option("ds-s2", "Studio", Some(IconName::Settings2), false, &t)),
                        ),
                    ),
            )
            .child(section("STARTER CHIPS & CREW ROW & PLAN CARD"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(nv_starter_chip("ds-sc1", CrewId::Koda, "Build HTTP tool", &t))
                    .child(nv_starter_chip("ds-sc2", CrewId::Dana, "Monthly recap", &t))
                    .child(nv_starter_chip("ds-sc3", CrewId::Sora, "Promo deck", &t)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(14.0))
                    .child(
                        nv_card(NvCardElevation::Flat, NvCardPadding::Sm, &t)
                            .w(px(300.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(nv_crew_row(
                                "ds-cr1",
                                "Nomi",
                                Some("Team lead"),
                                "Ready to publish Warung Kopi",
                                "14:26",
                                CrewId::Nomi,
                                None,
                                CrewRowStatus::NeedsYou,
                                true,
                                &t,
                            ))
                            .child(nv_crew_row(
                                "ds-cr2",
                                "warung_ops",
                                Some("Crew room"),
                                "Koda: Receipt page ready",
                                "14:18",
                                CrewId::Nomi,
                                Some(&[CrewId::Nomi, CrewId::Koda, CrewId::Dana, CrewId::Sora]),
                                CrewRowStatus::Unread(3),
                                false,
                                &t,
                            )),
                    )
                    .child(
                        div()
                            .w(px(260.0))
                            .child(nv_plan_card("ds-pc", "Local Host", "Manage", 0.62, "62% ready", "0 mobile", &t)),
                    ),
            )
            .child(section("CONVERSATION BLOCKS"))
            .child(
                nv_card(NvCardElevation::Flat, NvCardPadding::Md, &t)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(tl_trig)
                    .when_some(tl_panel, |d, p| d.child(p)),
            )
            .child(nv_approval_card(
                CrewId::Nomi,
                "Run workspace command",
                "Via Local Shell",
                "Waiting for your OK",
                NvBadgeTone::Warn,
                &[
                    ("Target".into(), "rust/crates/nomibot-desktop".into()),
                    ("Action".into(), "Check build health".into()),
                ],
                Some(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(nv_button("ds-ap-no", "Decline", NvButtonVariant::Secondary, NvButtonSize::Sm, None, None, &t))
                        .child(nv_button("ds-ap-ok", "Approve", NvButtonVariant::Primary, NvButtonSize::Sm, Some(IconName::Check), None, &t))
                        .into_any_element(),
                ),
                &t,
            ))
            .child(nv_clarify_card(
                CrewId::Dana,
                "Which provider should handle summaries?",
                Some("You can switch this anytime in Plugins Studio.".into()),
                false,
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(nv_choice_chip("ds-q1", "Ollama Local", None, true, &t))
                    .child(nv_choice_chip("ds-q2", "OpenAI", None, false, &t))
                    .child(nv_choice_chip("ds-q3", "Anthropic", None, false, &t))
                    .into_any_element(),
                &t,
            ))
            .child(nv_code_diff_card(
                "fetch_weather",
                Some("200 OK · Temperature 27°C in Jakarta".into()),
                false,
                &t,
            ))
            .child(nv_summary_divider("12 earlier messages summarized", &t))
            .child(
                nv_card(NvCardElevation::Flat, NvCardPadding::None, &t)
                    .overflow_hidden()
                    .child(div().flex().items_center().pl(px(16.0)).child(inbox_ck).child(inbox_r)),
            )
            .child(section("SYSTEM STATES"))
            .child(nv_state_banner(
                NvStateKind::Empty,
                "Nothing here yet",
                Some("Start a chat with your crew or add your first plugin.".into()),
                None,
                &t,
            ))
            .child(nv_state_banner(NvStateKind::Loading, "Loading", None, None, &t))
            .child(nv_state_banner(
                NvStateKind::Offline,
                "Offline — changes queued locally",
                Some("Messages send automatically once connection returns.".into()),
                None,
                &t,
            ))
            .child(nv_state_banner(
                NvStateKind::Error,
                "Could not reach endpoint",
                Some("Check that Ollama is running on localhost and try again.".into()),
                None,
                &t,
            ))
            .child(nv_state_banner(
                NvStateKind::Cost,
                "Local run — zero API credits",
                Some("Executed directly on your machine via Ollama.".into()),
                None,
                &t,
            ));

        let _ = SharedString::from("");

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .bg(t.bg)
            .flex()
            .flex_col()
            .child(topbar)
            .child(div().flex_1().min_h_0().overflow_y_scrollbar().child(body))
    }
}
