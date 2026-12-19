use gpui::{
    div, prelude::*, px, relative, AnyElement, Context, FontWeight, IntoElement, SharedString,
    Window,
};
use gpui_component::input::Input;
use gpui_component::scroll::ScrollableElement;
use gpui_component::text::TextView;
use gpui_component::IconName;
use nomibot_core::{
    AgentPhase, ApprovalDecision, ApprovalStatus, Command, ContentBlock, MessageRole, QueueAction,
    StopScope, SubagentStatus,
};
use std::collections::HashMap;

use crate::ds::blocks::{
    nv_agent_shape, nv_approval_card, nv_clarify_card, nv_code_diff_card, nv_crew_turn,
    nv_mascot_cluster, nv_prompt_composer, nv_starter_chip, nv_thinking_timeline, nv_user_turn,
    ThinkingStepView,
};
use crate::ds::primitives::{
    nv_badge, nv_button, nv_choice_chip, NvBadgeTone, NvButtonSize, NvButtonVariant,
};
use crate::ds::shells::nv_top_bar;
use crate::ds::tokens::{
    approval_status_label, phase_label, runtime_label, subagent_status_label, CrewId, NomiTokens,
    TEXT_BODY, TEXT_META,
};
use crate::state::NavPage;
use crate::NomiBotApp;

impl NomiBotApp {
    pub fn render_chat_stage(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = NomiTokens::for_mode(self.state.dark_mode);
        let is_channel = self.state.active_page == NavPage::Channels;

        let active_agent = self.state.selected_agent().cloned();
        let active_channel = if is_channel {
            self.state.overview.as_ref().and_then(|o| {
                o.channels
                    .iter()
                    .find(|c| Some(&c.id) == self.state.selected_channel_id.as_ref())
                    .cloned()
            })
        } else {
            None
        };

        let active_crew = self.state.selected_crew_id();
        let (active_shape, active_tone) = self.state.selected_agent_look();
        let agent_phase = active_agent
            .as_ref()
            .map(|a| a.phase)
            .unwrap_or(AgentPhase::Idle);
        let is_busy = !is_channel
            && !matches!(
                agent_phase,
                AgentPhase::Idle | AgentPhase::Stopped | AgentPhase::Failed
            );

        let header_leading = if is_channel {
            let name = active_channel
                .as_ref()
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Room".into());
            let members = [CrewId::Nomi, CrewId::Koda, CrewId::Dana, CrewId::Sora];
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_w_0()
                .child(nv_mascot_cluster(&members))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text)
                                .truncate()
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(t.text_3)
                                .child("Crew room · shared workspace"),
                        ),
                )
                .into_any_element()
        } else {
            let name = active_agent
                .as_ref()
                .map(|a| a.agent.name.clone())
                .unwrap_or_else(|| "Nomi".into());
            let subtitle = active_agent
                .as_ref()
                .map(|a| {
                    format!(
                        "{} · {}",
                        runtime_label(a.agent.runtime_kind, a.agent.acp_flavor),
                        a.agent.model_id
                    )
                })
                .unwrap_or_default();
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_w_0()
                .child(nv_agent_shape(active_shape, active_tone, 28.0, true))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.text)
                                        .truncate()
                                        .child(name),
                                )
                                .child(nv_badge(
                                    active_crew.role_hint(),
                                    NvBadgeTone::Neutral,
                                    false,
                                    &t,
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(t.text_3)
                                .truncate()
                                .child(subtitle),
                        ),
                )
                .into_any_element()
        };

        let phase_tone = match agent_phase {
            AgentPhase::Idle => NvBadgeTone::Accent,
            AgentPhase::WaitingApproval | AgentPhase::WaitingAnswer => NvBadgeTone::Warn,
            AgentPhase::Failed => NvBadgeTone::Danger,
            AgentPhase::Thinking | AgentPhase::WritingReply | AgentPhase::Compacting => {
                NvBadgeTone::Violet
            }
            _ => NvBadgeTone::Neutral,
        };

        let header_trailing = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(!is_channel, |d| {
                d.child(nv_badge(phase_label(agent_phase), phase_tone, true, &t))
            })
            .when(is_busy, |d| {
                d.child(
                    nv_button(
                        "chat-stop",
                        "Stop",
                        NvButtonVariant::Danger,
                        NvButtonSize::Sm,
                        None,
                        None,
                        &t,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        let _ = this.state.dispatch(Command::StopAgent {
                            scope: StopScope::Agent {
                                agent_id: this.state.selected_agent_id.clone(),
                            },
                        });
                        cx.notify();
                    })),
                )
            })
            .child(
                nv_button(
                    "chat-inspector-toggle",
                    "",
                    NvButtonVariant::Ghost,
                    NvButtonSize::Sm,
                    Some(if self.state.inspector_open {
                        IconName::PanelRightClose
                    } else {
                        IconName::PanelRight
                    }),
                    None,
                    &t,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.inspector_open = !this.state.inspector_open;
                    cx.notify();
                })),
            )
            .into_any_element();

        let messages = self
            .state
            .conversation
            .as_ref()
            .map(|c| c.messages.clone())
            .unwrap_or_default();
        let queue = self
            .state
            .conversation
            .as_ref()
            .map(|c| c.queue.clone())
            .unwrap_or_default();

        let mut stream = div()
            .w_full()
            .max_w(px(760.0))
            .mx_auto()
            .px(px(28.0))
            .py(px(24.0))
            .flex()
            .flex_col()
            .gap(px(20.0));

        if messages.is_empty() && self.state.streaming_draft.is_empty() {
            let name = active_agent
                .as_ref()
                .map(|a| a.agent.name.clone())
                .unwrap_or_else(|| "Crew".into());
            let sub = if is_channel {
                "Coordinate multiple crew members in one shared room."
            } else {
                active_agent
                    .as_ref()
                    .map(|a| a.agent.title.as_str())
                    .unwrap_or("Local-first specialist")
            };

            let starters = [
                (CrewId::Nomi, "Summarize workspace", "Summarize what we can build together."),
                (CrewId::Koda, "Draft an HTTP tool", "Draft a clean declarative HTTP tool."),
                (CrewId::Kala, "Check routines", "Suggest a quiet health check routine."),
            ];
            let mut chips = div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(8.0))
                .pt(px(8.0));
            for (i, (c, label, prompt)) in starters.into_iter().enumerate() {
                let p_own = prompt.to_owned();
                chips = chips.child(
                    nv_starter_chip(SharedString::from(format!("cs-{i}")), c, label, &t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.send_chat_message(p_own.clone());
                            cx.notify();
                        })),
                );
            }

            stream = stream.child(
                div()
                    .w_full()
                    .py(px(64.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(nv_agent_shape(active_shape, active_tone, 48.0, true))
                    .child(
                        div()
                            .text_size(px(22.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(t.text)
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .text_color(t.text_2)
                            .text_center()
                            .child(sub.to_owned()),
                    )
                    .child(chips),
            );
        } else {
            for msg in messages {
                if msg.role == MessageRole::User {
                    stream = stream.child(nv_user_turn(msg.text, None, &t));
                } else {
                    let msg_crew = CrewId::from_agent(&msg.sender_name, &msg.sender_name);
                    let mut bodies: Vec<AnyElement> = Vec::new();

                    if !msg.text.trim().is_empty() {
                        bodies.push(
                            div()
                                .w_full()
                                .min_w_0()
                                .text_size(px(TEXT_BODY))
                                .line_height(relative(1.55))
                                .text_color(t.text)
                                .child(
                                    TextView::markdown(
                                        SharedString::from(format!("md-{}", msg.id)),
                                        msg.text.clone(),
                                        window,
                                        cx,
                                    )
                                    .selectable(true),
                                )
                                .into_any_element(),
                        );
                    }

                    for (bi, block) in msg.blocks.into_iter().enumerate() {
                        match block {
                            ContentBlock::Reasoning { text } => {
                                let key = format!("{}-r-{bi}", msg.id);
                                let open = self.state.expanded_reasoning.contains(&key);
                                let key_click = key.clone();
                                let steps = vec![ThinkingStepView {
                                    tool: "Thought".into(),
                                    target: None,
                                    detail: Some(text),
                                    is_done: true,
                                    is_error: false,
                                }];
                                let (trigger, panel) = nv_thinking_timeline(
                                    SharedString::from(format!("tl-{key}")),
                                    "Reasoning",
                                    &steps,
                                    open,
                                    false,
                                    &t,
                                );
                                bodies.push(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(trigger.on_click(cx.listener(
                                            move |this, _, _, cx| {
                                                this.state.toggle_reasoning(key_click.clone());
                                                cx.notify();
                                            },
                                        )))
                                        .when_some(panel, |d, p| d.child(p))
                                        .into_any_element(),
                                );
                            }
                            ContentBlock::ToolCall {
                                name,
                                output,
                                is_error,
                                ..
                            } => {
                                bodies.push(
                                    nv_code_diff_card(name, output, is_error, &t).into_any_element(),
                                );
                            }
                            ContentBlock::SubagentCard {
                                title,
                                status,
                                summary,
                                ..
                            } => {
                                let tone = match status {
                                    SubagentStatus::Running => NvBadgeTone::Violet,
                                    SubagentStatus::Completed => NvBadgeTone::Accent,
                                    SubagentStatus::Failed => NvBadgeTone::Danger,
                                    SubagentStatus::Cancelled => NvBadgeTone::Neutral,
                                };
                                let fields = summary
                                    .map(|s| vec![("Summary".into(), s)])
                                    .unwrap_or_default();
                                bodies.push(
                                    nv_approval_card(
                                        CrewId::Koda,
                                        title,
                                        "Specialist crew task",
                                        subagent_status_label(status),
                                        tone,
                                        &fields,
                                        None,
                                        &t,
                                    )
                                    .into_any_element(),
                                );
                            }
                            ContentBlock::Approval {
                                request_id,
                                tool_name,
                                summary,
                                status,
                                ..
                            } => {
                                let tone = match status {
                                    ApprovalStatus::Pending => NvBadgeTone::Warn,
                                    ApprovalStatus::Accepted => NvBadgeTone::Accent,
                                    ApprovalStatus::Declined => NvBadgeTone::Danger,
                                    ApprovalStatus::Expired => NvBadgeTone::Neutral,
                                };
                                let fields = vec![
                                    ("Action".into(), tool_name.clone()),
                                    ("Details".into(), summary),
                                ];
                                let footer = if status == ApprovalStatus::Pending {
                                    let rid_a = request_id.clone();
                                    let rid_d = request_id.clone();
                                    Some(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                nv_button(
                                                    SharedString::from(format!("dec-{rid_d}")),
                                                    "Decline",
                                                    NvButtonVariant::Secondary,
                                                    NvButtonSize::Sm,
                                                    Some(IconName::Close),
                                                    None,
                                                    &t,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let _ = this.state.dispatch(
                                                        Command::ResolveApproval {
                                                            request_id: rid_d.clone(),
                                                            decision: ApprovalDecision::Decline,
                                                        },
                                                    );
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                nv_button(
                                                    SharedString::from(format!("acc-{rid_a}")),
                                                    "Approve",
                                                    NvButtonVariant::Primary,
                                                    NvButtonSize::Sm,
                                                    Some(IconName::Check),
                                                    None,
                                                    &t,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let _ = this.state.dispatch(
                                                        Command::ResolveApproval {
                                                            request_id: rid_a.clone(),
                                                            decision: ApprovalDecision::Accept,
                                                        },
                                                    );
                                                    cx.notify();
                                                })),
                                            )
                                            .into_any_element(),
                                    )
                                } else {
                                    None
                                };
                                bodies.push(
                                    nv_approval_card(
                                        msg_crew,
                                        format!("Approve {tool_name}"),
                                        "Needs your confirmation",
                                        approval_status_label(status),
                                        tone,
                                        &fields,
                                        footer,
                                        &t,
                                    )
                                    .into_any_element(),
                                );
                            }
                            ContentBlock::AskUser {
                                request_id,
                                questions,
                                answered,
                            } => {
                                for q in questions {
                                    let qid = q.id.clone();
                                    let mut opts = div().flex().flex_wrap().gap(px(6.0));
                                    for (oi, opt) in q.options.into_iter().enumerate() {
                                        let rid = request_id.clone();
                                        let qid_in = qid.clone();
                                        let opt_val = opt.clone();
                                        opts = opts.child(
                                            nv_choice_chip(
                                                SharedString::from(format!("ask-{rid}-{qid}-{oi}")),
                                                opt,
                                                None,
                                                false,
                                                &t,
                                            )
                                            .when(!answered, |el| {
                                                el.on_click(cx.listener(move |this, _, _, cx| {
                                                    let mut answers = HashMap::new();
                                                    answers.insert(
                                                        qid_in.clone(),
                                                        vec![opt_val.clone()],
                                                    );
                                                    let _ = this.state.dispatch(
                                                        Command::AnswerPrompt {
                                                            request_id: rid.clone(),
                                                            answers,
                                                        },
                                                    );
                                                    cx.notify();
                                                }))
                                            }),
                                        );
                                    }
                                    bodies.push(
                                        nv_clarify_card(
                                            msg_crew,
                                            q.question,
                                            q.detail.map(SharedString::from),
                                            answered,
                                            opts.into_any_element(),
                                            &t,
                                        )
                                        .into_any_element(),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }

                    stream = stream.child(nv_crew_turn(
                        msg_crew,
                        msg.sender_name,
                        Some(msg_crew.role_hint()),
                        None,
                        bodies,
                        None,
                        &t,
                    ));
                }
            }
        }

        if !self.state.streaming_draft.is_empty() || !self.state.streaming_thinking.is_empty() {
            let mut bodies: Vec<AnyElement> = Vec::new();
            if !self.state.streaming_thinking.is_empty() {
                bodies.push(
                    div()
                        .text_size(px(TEXT_META))
                        .line_height(relative(1.45))
                        .text_color(t.text_3)
                        .child(self.state.streaming_thinking.clone())
                        .into_any_element(),
                );
            }
            if !self.state.streaming_draft.is_empty() {
                bodies.push(
                    TextView::markdown(
                        "md-stream-live",
                        self.state.streaming_draft.clone(),
                        window,
                        cx,
                    )
                    .selectable(true)
                    .into_any_element(),
                );
            }
            stream = stream.child(nv_crew_turn(
                active_crew,
                active_agent
                    .as_ref()
                    .map(|a| a.agent.name.clone())
                    .unwrap_or_else(|| "Nomi".into()),
                Some(active_crew.role_hint()),
                Some("Working…".into()),
                bodies,
                None,
                &t,
            ));
        }

        let queue_strip = if queue.is_empty() {
            None
        } else {
            Some(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(6.0))
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .text_size(px(TEXT_META))
                            .text_color(t.text_2)
                            .child(format!("{} queued message(s)", queue.len())),
                    )
                    .child(
                        nv_button(
                            "clear-q",
                            "Clear",
                            NvButtonVariant::Ghost,
                            NvButtonSize::Sm,
                            None,
                            None,
                            &t,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let _ = this.state.dispatch(Command::QueueControl {
                                agent_id: this.state.selected_agent_id.clone(),
                                item_id: None,
                                action: QueueAction::ClearAll,
                            });
                            cx.notify();
                        })),
                    )
                    .into_any_element(),
            )
        };

        let (tb_left, tb_right) = self.render_composer_toolbars("Send", cx);
        let composer = nv_prompt_composer(
            is_busy || !self.state.streaming_draft.is_empty(),
            queue_strip,
            Input::new(&self.composer).appearance(false).into_any_element(),
            tb_left,
            tb_right,
            false,
            &t,
        );

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .bg(t.bg)
            .flex()
            .flex_col()
            .child(nv_top_bar(header_leading, header_trailing, true, &t))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(stream),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(760.0))
                    .mx_auto()
                    .px(px(20.0))
                    .pt(px(6.0))
                    .pb(px(16.0))
                    .child(composer),
            )
    }
}
