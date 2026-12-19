use gpui::{
    div, linear_color_stop, linear_gradient, prelude::*, px, relative, Context, FontWeight,
    IntoElement, SharedString,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;
use gpui_component::{Icon, IconName};

use crate::ds::blocks::{nv_mascot, nv_prompt_composer, nv_starter_chip, nv_template_card};
use crate::ds::primitives::{nv_choice_chip, NvButtonSize, NvButtonVariant, nv_button};
use crate::ds::shells::nv_top_bar;
use crate::ds::tokens::{CrewId, NomiTokens, R_PILL, TEXT_BODY, TEXT_META};
use crate::state::{NavPage, PluginTab};
use crate::NomiBotApp;

impl NomiBotApp {
    pub fn render_home_stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = NomiTokens::for_mode(self.state.dark_mode);
        let agent_count = self
            .state
            .overview
            .as_ref()
            .map(|o| o.agents.len())
            .unwrap_or(0);

        let topbar = nv_top_bar(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(t.accent))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text)
                        .child("Personal"),
                )
                .into_any_element(),
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .id("home-search-pill")
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(R_PILL))
                        .bg(t.surface)
                        .border_1()
                        .border_color(t.border)
                        .hover(|s| s.bg(t.surface_hover))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_command_palette(window, cx);
                        }))
                        .child(
                            Icon::new(IconName::Search)
                                .size(px(13.0))
                                .text_color(t.text_3),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_META))
                                .text_color(t.text_2)
                                .child("Search"),
                        )
                        .child(
                            div()
                                .px(px(5.0))
                                .py(px(1.0))
                                .rounded(px(4.0))
                                .bg(t.surface_2)
                                .text_size(px(10.5))
                                .text_color(t.text_3)
                                .child("⌘K"),
                        ),
                )
                .child(
                    nv_button(
                        "home-ds-btn",
                        format!("My crew {agent_count}"),
                        NvButtonVariant::Secondary,
                        NvButtonSize::Sm,
                        Some(IconName::Bot),
                        None,
                        &t,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.active_page = NavPage::Chats;
                        this.state.refresh_all();
                        cx.notify();
                    })),
                )
                .into_any_element(),
            false,
            &t,
        );

        let (tb_left, tb_right) = self.render_composer_toolbars("Ask Nomi", cx);
        let composer = nv_prompt_composer(
            !self.state.streaming_draft.is_empty(),
            self.render_attachments_strip(cx),
            Input::new(&self.composer).appearance(false).into_any_element(),
            tb_left,
            tb_right,
            true,
            &t,
        );

        let starters = [
            (
                CrewId::Koda,
                "Build a custom HTTP tool",
                "Help me design a custom HTTP tool manifest for NomiBot.",
                NavPage::Chats,
            ),
            (
                CrewId::Dana,
                "Summarize today's notes",
                "Summarize my priorities and turn them into a crisp action list.",
                NavPage::Chats,
            ),
            (
                CrewId::Sora,
                "Plan a multi-agent workflow",
                "Design a 3-step DAG workflow with an approval step.",
                NavPage::Chats,
            ),
        ];

        let mut starter_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(8.0));
        for (idx, (crew, label, prompt, _page)) in starters.into_iter().enumerate() {
            let prompt_owned = prompt.to_owned();
            starter_row = starter_row.child(
                nv_starter_chip(SharedString::from(format!("hs-{idx}")), crew, label, &t)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.send_chat_message(prompt_owned.clone());
                        cx.notify();
                    })),
            );
        }

        let categories = [
            ("All", 3usize),
            ("Crew", 1),
            ("Scout", 1),
            ("Plugins", 1),
        ];
        let mut cat_row = div().flex().flex_wrap().items_center().gap(px(6.0));
        for (cat, count) in categories {
            let active = self.state.showcase_filter == cat;
            let cat_owned = cat.to_owned();
            cat_row = cat_row.child(
                nv_choice_chip(
                    SharedString::from(format!("hcat-{cat}")),
                    cat,
                    Some(count),
                    active,
                    &t,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.showcase_filter = cat_owned.clone();
                    cx.notify();
                })),
            );
        }

        let all_templates = [
            (
                "tpl-crew",
                "Multi-Agent Launch Room",
                "Nomi · Koda · Dana",
                "Crew",
                CrewId::Koda,
                NavPage::Channels,
                None,
            ),
            (
                "tpl-scout",
                "Workspace Health Check",
                "Quiet interval routine",
                "Scout",
                CrewId::Kala,
                NavPage::Scout,
                None,
            ),
            (
                "tpl-plug",
                "Plugins & MCP Studio",
                "Tools, skills & memory",
                "Plugins",
                CrewId::Rena,
                NavPage::Plugins,
                Some(PluginTab::Tools),
            ),
        ];

        let mut card_row = div().w_full().flex().flex_wrap().gap(px(14.0));
        for (id, title, sub, cat, crew, target_page, plugin_tab) in all_templates {
            if self.state.showcase_filter != "All" && self.state.showcase_filter != cat {
                continue;
            }
            card_row = card_row.child(
                nv_template_card(id, title, sub, cat, crew, &t).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.state.active_page = target_page;
                        if let Some(pt) = plugin_tab {
                            this.state.active_plugin_tab = pt;
                        }
                        this.state.refresh_all();
                        cx.notify();
                    },
                )),
            );
        }

        div()
            .relative()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .bg(t.bg)
            .flex()
            .flex_col()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(280.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(t.aura_wash, 0.0),
                        linear_color_stop(gpui::rgba(0x00000000), 1.0),
                    )),
            )
            .child(topbar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(760.0))
                            .mx_auto()
                            .px(px(28.0))
                            .pt(px(56.0))
                            .pb(px(40.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(20.0))
                            .child(nv_mascot(CrewId::Nomi, 56.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(28.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text)
                                            .child("What are we building?"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .line_height(relative(1.5))
                                            .text_color(t.text_2)
                                            .text_center()
                                            .child(
                                                "Describe a task for your crew, attach context, or pick a prompt below.",
                                            ),
                                    ),
                            )
                            .child(div().w_full().pt(px(4.0)).child(composer))
                            .child(starter_row)
                            .child(
                                div()
                                    .w_full()
                                    .pt(px(28.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_size(px(14.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(t.text)
                                                    .child("Quick starts & templates"),
                                            )
                                            .child(
                                                div()
                                                    .id("home-open-ds")
                                                    .cursor_pointer()
                                                    .text_size(px(TEXT_META))
                                                    .text_color(t.accent_text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.state.active_page = NavPage::DesignSystem;
                                                        cx.notify();
                                                    }))
                                                    .child("Open Design System ↗"),
                                            ),
                                    )
                                    .child(cat_row)
                                    .child(card_row),
                            ),
                    ),
            )
    }
}
