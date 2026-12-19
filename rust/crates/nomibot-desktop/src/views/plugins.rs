use gpui::{div, prelude::*, px, ClipboardItem, Context, FontWeight, IntoElement, SharedString};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;
use gpui_component::IconName;
use nomibot_core::{Command, MemoryDraft, MemoryKind, MemoryScopeKind};

use crate::ds::blocks::{nv_setting_row, nv_state_banner, NvStateKind};
use crate::ds::primitives::segmented::{nv_segmented_option, nv_segmented_track};
use crate::ds::primitives::{
    nv_badge, nv_button, nv_card, NvBadgeTone, NvButtonSize, NvButtonVariant, NvCardElevation,
    NvCardPadding,
};
use crate::ds::shells::nv_top_bar;
use crate::ds::tokens::{
    grant_preset_label, memory_backend_label, provider_kind_label, tool_kind_label, NomiTokens,
    TEXT_META,
};
use crate::state::PluginTab;
use crate::NomiBotApp;

impl NomiBotApp {
    pub fn render_plugins_stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = NomiTokens::for_mode(self.state.dark_mode);
        let plugins = self.state.plugins.clone();
        let mem = self.state.memory.clone();

        let topbar = nv_top_bar(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text)
                .child("Plugins Studio")
                .into_any_element(),
            div().into_any_element(),
            true,
            &t,
        );

        let tabs = [
            (PluginTab::Tools, "Tools"),
            (PluginTab::Mcp, "MCP"),
            (PluginTab::Skills, "Skills"),
            (PluginTab::Providers, "Providers"),
            (PluginTab::Context, "Context"),
            (PluginTab::Memory, "Memory"),
        ];

        let mut seg = nv_segmented_track(&t);
        for (tab, label) in tabs {
            seg = seg.child(
                nv_segmented_option(
                    SharedString::from(format!("pl-tab-{label}")),
                    label,
                    None,
                    self.state.active_plugin_tab == tab,
                    &t,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.active_plugin_tab = tab;
                    cx.notify();
                })),
            );
        }

        let mut body = div()
            .w_full()
            .max_w(px(860.0))
            .mx_auto()
            .px(px(32.0))
            .py(px(28.0))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(div().flex().child(seg));

        match self.state.active_plugin_tab {
            PluginTab::Tools => {
                body = body.child(
                    nv_card(NvCardElevation::Flat, NvCardPadding::Sm, &t)
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().w(px(180.0)).child(Input::new(&self.tool_name_input)))
                        .child(div().flex_1().min_w_0().child(Input::new(&self.tool_url_input)))
                        .child(
                            nv_button(
                                "pl-add-tool",
                                "Add Tool",
                                NvButtonVariant::Primary,
                                NvButtonSize::Sm,
                                Some(IconName::Plus),
                                None,
                                &t,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                let name = this.tool_name_input.read(cx).value().to_string();
                                let url = this.tool_url_input.read(cx).value().to_string();
                                this.state.create_sample_http_tool(&name, &url);
                                this.tool_name_input
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                                this.tool_url_input
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                                cx.notify();
                            })),
                        ),
                );
                let tools = plugins.map(|p| p.custom_tools).unwrap_or_default();
                if tools.is_empty() {
                    body = body.child(nv_state_banner(
                        NvStateKind::Empty,
                        "No custom tools installed",
                        Some("Add an HTTP endpoint above or drop a WASM/script manifest into your plugins folder.".into()),
                        None,
                        &t,
                    ));
                } else {
                    let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                    let last = tools.len().saturating_sub(1);
                    for (i, tool) in tools.into_iter().enumerate() {
                        list = list.child(nv_setting_row(
                            tool.name,
                            Some(tool.description.into()),
                            nv_badge(tool_kind_label(tool.kind), NvBadgeTone::Accent, false, &t)
                                .into_any_element(),
                            i == last,
                            &t,
                        ));
                    }
                    body = body.child(list);
                }
            }
            PluginTab::Mcp => {
                body = body.child(
                    div().flex().child(
                        nv_button(
                            "pl-add-mcp",
                            "Create Incoming MCP Grant",
                            NvButtonVariant::Primary,
                            NvButtonSize::Sm,
                            Some(IconName::Plus),
                            None,
                            &t,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.create_mcp_grant("External MCP Client");
                            cx.notify();
                        })),
                    ),
                );
                if let Some(tok) = &self.state.last_mcp_grant_token {
                    let tok_copy = tok.clone();
                    body = body.child(nv_state_banner(
                        NvStateKind::Cost,
                        "New MCP bearer token ready",
                        Some(tok.clone().into()),
                        Some(
                            nv_button(
                                "pl-copy-tok",
                                "Copy",
                                NvButtonVariant::Secondary,
                                NvButtonSize::Sm,
                                Some(IconName::Copy),
                                None,
                                &t,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(tok_copy.clone()));
                                this.state.toast_message = Some("Copied MCP bearer token".into());
                                cx.notify();
                            }))
                            .into_any_element(),
                        ),
                        &t,
                    ));
                }
                let grants = plugins.map(|p| p.mcp_grants).unwrap_or_default();
                if grants.is_empty() {
                    body = body.child(nv_state_banner(
                        NvStateKind::Empty,
                        "No MCP grants yet",
                        Some("Issue a scoped bearer token so Cursor, Obsidian, or other MCP clients can reach your crew.".into()),
                        None,
                        &t,
                    ));
                } else {
                    let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                    let last = grants.len().saturating_sub(1);
                    for (i, g) in grants.into_iter().enumerate() {
                        let gid = g.id.clone();
                        list = list.child(nv_setting_row(
                            g.client_name,
                            Some(grant_preset_label(g.preset).into()),
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(if g.revoked {
                                    nv_badge("Revoked", NvBadgeTone::Danger, true, &t)
                                } else {
                                    nv_badge("Active", NvBadgeTone::Accent, true, &t)
                                })
                                .when(!g.revoked, |d| {
                                    d.child(
                                        nv_button(
                                            SharedString::from(format!("rev-g-{gid}")),
                                            "Revoke",
                                            NvButtonVariant::Ghost,
                                            NvButtonSize::Sm,
                                            None,
                                            None,
                                            &t,
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let _ = this.state.dispatch(
                                                Command::RevokeMcpServerGrant {
                                                    grant_id: gid.clone(),
                                                },
                                            );
                                            cx.notify();
                                        })),
                                    )
                                })
                                .into_any_element(),
                            i == last,
                            &t,
                        ));
                    }
                    body = body.child(list);
                }
            }
            PluginTab::Skills => {
                let skills = plugins.map(|p| p.skills).unwrap_or_default();
                if skills.is_empty() {
                    body = body.child(nv_state_banner(
                        NvStateKind::Empty,
                        "No skills discovered",
                        Some("Drop SKILL.md folders into your workspace skills directory to invoke them with $slug.".into()),
                        None,
                        &t,
                    ));
                } else {
                    let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                    let last = skills.len().saturating_sub(1);
                    for (i, s) in skills.into_iter().enumerate() {
                        list = list.child(nv_setting_row(
                            format!("${}", s.slug),
                            Some(s.description.into()),
                            nv_badge(s.source_root, NvBadgeTone::Neutral, false, &t)
                                .into_any_element(),
                            i == last,
                            &t,
                        ));
                    }
                    body = body.child(list);
                }
            }
            PluginTab::Providers => {
                let providers = plugins.map(|p| p.providers).unwrap_or_default();
                if providers.is_empty() {
                    body = body.child(nv_state_banner(
                        NvStateKind::Empty,
                        "No providers configured",
                        Some("Add OpenAI-compatible, Anthropic, Gemini, or local Ollama endpoints.".into()),
                        None,
                        &t,
                    ));
                } else {
                    let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                    let last = providers.len().saturating_sub(1);
                    for (i, pr) in providers.into_iter().enumerate() {
                        list = list.child(nv_setting_row(
                            pr.label,
                            Some(format!("{} · {}", pr.default_model, pr.base_url).into()),
                            nv_badge(provider_kind_label(pr.kind), NvBadgeTone::Neutral, false, &t)
                                .into_any_element(),
                            i == last,
                            &t,
                        ));
                    }
                    body = body.child(list);
                }
            }
            PluginTab::Context => {
                let ctx_list = plugins.map(|p| p.context_providers).unwrap_or_default();
                if ctx_list.is_empty() {
                    body = body.child(nv_state_banner(
                        NvStateKind::Empty,
                        "No context providers registered",
                        Some("Register local files, docs, or dynamic sources to reference with @ in chat.".into()),
                        None,
                        &t,
                    ));
                } else {
                    let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                    let last = ctx_list.len().saturating_sub(1);
                    for (i, cp) in ctx_list.into_iter().enumerate() {
                        list = list.child(nv_setting_row(
                            cp.name,
                            Some(cp.description.into()),
                            nv_badge(
                                format!("{} tok", cp.token_budget),
                                NvBadgeTone::Neutral,
                                false,
                                &t,
                            )
                            .into_any_element(),
                            i == last,
                            &t,
                        ));
                    }
                    body = body.child(list);
                }
            }
            PluginTab::Memory => {
                body = body.child(
                    nv_card(NvCardElevation::Flat, NvCardPadding::Sm, &t)
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().flex_1().min_w_0().child(Input::new(&self.memory_input)))
                        .child(
                            nv_button(
                                "pl-save-mem",
                                "Save",
                                NvButtonVariant::Primary,
                                NvButtonSize::Sm,
                                Some(IconName::Plus),
                                None,
                                &t,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit_memory(window, cx);
                            })),
                        ),
                );
                if let Some(m) = mem {
                    body = body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(nv_badge(
                                memory_backend_label(m.backend.kind),
                                NvBadgeTone::Neutral,
                                false,
                                &t,
                            ))
                            .child(
                                div()
                                    .text_size(px(TEXT_META))
                                    .text_color(t.text_3)
                                    .child(format!("{} stored item(s)", m.total_count)),
                            ),
                    );
                    if m.items.is_empty() {
                        body = body.child(nv_state_banner(
                            NvStateKind::Empty,
                            "No memories saved yet",
                            Some("Save facts, preferences, or goals so your crew remembers them across sessions.".into()),
                            None,
                            &t,
                        ));
                    } else {
                        let mut list = nv_card(NvCardElevation::Flat, NvCardPadding::None, &t).overflow_hidden();
                        let last = m.items.len().saturating_sub(1);
                        for (i, item) in m.items.into_iter().enumerate() {
                            let mid = item.id.clone();
                            list = list.child(nv_setting_row(
                                item.content,
                                None,
                                nv_button(
                                    SharedString::from(format!("del-m-{mid}")),
                                    "",
                                    NvButtonVariant::Ghost,
                                    NvButtonSize::Sm,
                                    Some(IconName::Delete),
                                    None,
                                    &t,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let _ = this.state.dispatch(Command::DeleteMemory {
                                        memory_id: mid.clone(),
                                    });
                                    cx.notify();
                                }))
                                .into_any_element(),
                                i == last,
                                &t,
                            ));
                        }
                        body = body.child(list);
                    }
                }
            }
        }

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

    pub fn submit_memory(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let val = self.memory_input.read(cx).value().to_string();
        if !val.trim().is_empty() {
            let _ = self.state.dispatch(Command::UpsertMemory {
                draft: MemoryDraft {
                    id: None,
                    content: val,
                    kind: MemoryKind::Fact,
                    scope: MemoryScopeKind::GlobalUser,
                    scope_id: None,
                    pinned: false,
                },
            });
            self.memory_input
                .update(cx, |s, cx| s.set_value("", window, cx));
            self.state.toast_message = Some("Saved to memory".into());
            cx.notify();
        }
    }
}
